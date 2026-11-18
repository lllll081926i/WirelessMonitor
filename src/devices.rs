//! 设备聚合：把枚举到的 HID 集合按 VID/PID 分组，交给插件认领并查询。

use std::collections::BTreeMap;

use crate::hid::{self, HidCollection};
use crate::plugin::{BatteryPlugin, DeviceState, PluginConfig, Probe};

/// 一台被插件认领的设备。
pub struct Claimed {
    pub plugin: usize,
    pub collections: Vec<HidCollection>,
    pub name: String,
}

/// 把集合按 VID/PID 分组（同一接收器的多个 collection 归到一组）。
pub fn group(collections: &[HidCollection]) -> BTreeMap<(u16, u16), Vec<HidCollection>> {
    let mut map: BTreeMap<(u16, u16), Vec<HidCollection>> = BTreeMap::new();
    for c in collections {
        if c.vid == 0 {
            continue;
        }
        map.entry((c.vid, c.pid)).or_default().push(c.clone());
    }
    map
}

/// 找出被插件认领的设备。一个 VID/PID 只认领一次，避免同组重复显示。
pub fn claim(plugins: &[Box<dyn BatteryPlugin>]) -> Vec<Claimed> {
    let collections = hid::enumerate();
    let groups = group(&collections);
    let mut out = Vec::new();
    for (_vidpid, members) in groups {
        let Some(idx) = plugins.iter().position(|p| p.matches(&members)) else {
            continue;
        };
        let name_from_device = members
            .iter()
            .map(hid::product_string)
            .find(|s| !s.is_empty())
            .unwrap_or_else(|| plugins[idx].display_name().to_string());
        out.push(Claimed {
            plugin: idx,
            collections: members,
            name: name_from_device,
        });
    }
    out
}

/// 查询一次全部被认领设备的电量。
///
/// `priority` 是插件 id 的优先顺序（本地缓存里最近用过的插件排前面），
/// 这样开机后先读到上次用过的设备，界面很快就填满。
pub fn poll_all(
    plugins: &[Box<dyn BatteryPlugin>],
    config: &PluginConfig,
    priority: &[String],
) -> Vec<DeviceState> {
    poll_filtered(plugins, config, priority, None)
}

/// 只查询指定插件（用于「用户刚动过这台设备，立即重读」）。
pub fn poll_plugin(
    plugins: &[Box<dyn BatteryPlugin>],
    config: &PluginConfig,
    plugin_id: &str,
) -> Vec<DeviceState> {
    poll_filtered(plugins, config, &[], Some(plugin_id))
}

fn poll_filtered(
    plugins: &[Box<dyn BatteryPlugin>],
    config: &PluginConfig,
    priority: &[String],
    only: Option<&str>,
) -> Vec<DeviceState> {
    let mut claimed = claim(plugins);
    claimed.sort_by_key(|c| {
        let id = plugins[c.plugin].id();
        priority
            .iter()
            .position(|p| p == id)
            .unwrap_or(usize::MAX)
    });
    if let Some(id) = only {
        claimed.retain(|c| plugins[c.plugin].id() == id);
    }

    let mut states = Vec::new();
    for c in claimed {
        let plugin = &plugins[c.plugin];
        let probe = Probe {
            collections: &c.collections,
            name: c.name.clone(),
            config,
        };
        let reading = plugin.poll(&probe);
        // 插件自己知道充电状态的，以插件为准（比如键盘靠有线/无线通道推断），
        // 否则用应答帧里的充电位。
        let reading = match (reading, plugin.charging(&c.collections)) {
            (Some(mut r), Some(charging)) => {
                r.charging = charging;
                Some(r)
            }
            (other, _) => other,
        };
        states.push(DeviceState {
            plugin_id: plugin.id().to_string(),
            name: c.name,
            kind: plugin.kind(),
            link: plugin.link(&c.collections),
            reading,
        });
    }
    states.sort_by(|a, b| {
        a.kind
            .order()
            .cmp(&b.kind.order())
            .then_with(|| a.name.cmp(&b.name))
    });
    states
}
