//! 设备聚合：把枚举到的 HID 集合按 VID/PID 分组，交给插件认领并查询。

use std::collections::BTreeMap;

use crate::hid::{self, HidCollection};
use crate::plugin::{BatteryPlugin, DeviceState, Kind, PluginConfig, Probe};

/// 一台被插件认领的设备。
pub struct Claimed {
    pub plugin: usize,
    pub collections: Vec<HidCollection>,
    pub name: String,
}

/// 把集合按 VID/PID 分组（同一接收器的多个 collection 归到一组）。
pub fn group(collections: Vec<HidCollection>) -> BTreeMap<(u16, u16), Vec<HidCollection>> {
    let mut map: BTreeMap<(u16, u16), Vec<HidCollection>> = BTreeMap::new();
    for c in collections {
        if c.vid == 0 {
            continue;
        }
        map.entry((c.vid, c.pid)).or_default().push(c);
    }
    map
}

/// 找出被插件认领的设备。一个 VID/PID 只认领一次，避免同组重复显示。
pub fn claim(plugins: &[Box<dyn BatteryPlugin>]) -> Vec<Claimed> {
    claim_collections(plugins, hid::enumerate())
}

fn claim_collections(plugins: &[Box<dyn BatteryPlugin>], collections: Vec<HidCollection>) -> Vec<Claimed> {
    let groups = group(collections);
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

#[derive(Default)]
pub struct Inventory {
    paths: Option<Vec<u16>>,
    claimed: Vec<Claimed>,
}

impl Inventory {
    pub fn refresh(&mut self, plugins: &[Box<dyn BatteryPlugin>], force: bool) {
        let Some(paths) = hid::interface_paths() else { return };
        if !force && self.paths.as_ref() == Some(&paths) {
            return;
        }
        self.claimed = claim_collections(plugins, hid::enumerate_paths(&paths));
        self.paths = Some(paths);
        crate::log("HID 接口详情已更新");
    }

    pub fn poll_all(&self, plugins: &[Box<dyn BatteryPlugin>], config: &PluginConfig, priority: &[String]) -> Vec<DeviceState> {
        poll_claimed(plugins, config, priority, self.claimed.iter())
    }

    pub fn poll_plugins(&self, plugins: &[Box<dyn BatteryPlugin>], config: &PluginConfig, ids: &[String]) -> Vec<DeviceState> {
        poll_claimed(plugins, config, &[], self.claimed.iter().filter(|device| {
            ids.iter().any(|id| id == plugins[device.plugin].id())
        }))
    }

    pub fn poll_gamepads(&self, plugins: &[Box<dyn BatteryPlugin>], config: &PluginConfig) -> Vec<DeviceState> {
        poll_claimed(plugins, config, &[], self.claimed.iter().filter(|device| {
            plugins[device.plugin].kind() == Kind::Gamepad
        }))
    }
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
    poll_claimed(plugins, config, priority, claim(plugins).iter())
}

fn poll_claimed<'a>(
    plugins: &[Box<dyn BatteryPlugin>],
    config: &PluginConfig,
    priority: &[String],
    claimed: impl Iterator<Item = &'a Claimed>,
) -> Vec<DeviceState> {
    let mut claimed: Vec<&Claimed> = claimed.collect();
    claimed.sort_by_key(|c| {
        let id = plugins[c.plugin].id();
        priority
            .iter()
            .position(|p| p == id)
            .unwrap_or(usize::MAX)
    });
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
            name: c.name.clone(),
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

/// 跑一遍通用兜底来源，返回新增的设备。
///
/// `states` 是本轮厂商插件 / 缓存里已经有的设备：同名的不再重复上报
/// （同一副耳机常常既有 HID 集合、又有蓝牙电量属性）。
pub fn poll_fallbacks(
    fallbacks: &[Box<dyn crate::fallback::Fallback>],
    plugins: &[Box<dyn BatteryPlugin>],
    states: &[DeviceState],
) -> Vec<DeviceState> {
    let mut taken = crate::fallback::Taken::from_states(states);
    let mut out = Vec::new();
    for source in fallbacks {
        for device in source.poll(&taken, plugins) {
            if taken.has_name(&device.name) {
                continue;
            }
            taken.push(&device.name);
            out.push(device);
        }
    }
    out
}
