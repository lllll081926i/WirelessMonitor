//! 本地配置与设备缓存存储（完全兼容旧版 `WirelessMonitor.cfg`）。

use std::fs;
use std::io::Write;
use std::path::{Path, PathBuf};

use crate::{escape_field, unescape_field, Anchor, Form, GaugeStyle, Kind, Link, PerfProfile, ThemeMode};

pub const FILE_NAME: &str = "WirelessMonitor.cfg";
pub const DEFAULT_H_OFFSET: i32 = 8;
pub const MAX_SHOWN_LIMIT: u32 = 5;

pub const BT_ID: &str = "bt-battery";
pub const HID_ID: &str = "hid-battery";
pub const XBOX_ID: &str = "xbox";

pub fn is_fallback(id: &str) -> bool {
    id == BT_ID || id == HID_ID || id == XBOX_ID
}

/// 任务栏和设置预览使用相同的排序、缓存可见性和数量限制。
pub fn visible_devices(devices: &[DeviceRecord], max: u32) -> impl Iterator<Item = &DeviceRecord> {
    devices.iter().filter(|d| {
        d.shown && (d.online || (d.kind != Kind::Gamepad && !is_fallback(&d.plugin_id) && d.percent.is_some()))
    }).take(if max == 0 { usize::MAX } else { max as usize })
}

/// 一台逻辑设备的持久化记录（同时作为前后端统一状态记录的持久化载体）。
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct DeviceRecord {
    /// 稳定逻辑键：专用/单型号逻辑设备为 `plugin_id`（如 `dareu-a950`），
    /// 通用兜底设备为 `plugin_id::name`。
    pub key: String,
    pub plugin_id: String,
    pub name: String,
    pub kind: Kind,
    pub link: Link,
    pub percent: Option<u8>,
    pub charging: bool,
    pub shown: bool,
    pub last_seen: u64,
    pub icon: Option<Form>,
    pub online: bool,
    pub asleep: bool,
    pub note: String,
    /// 用户自定义设备别名（为空时使用驱动名称）。
    pub alias: String,
    /// 单设备独立低电量阈值：`None` = 跟随全局，`Some(0)` = 关闭提醒，`Some(5..=40)` = 自定义阈值。
    pub low_override: Option<u8>,
    /// 真无线耳机分仓明细（运行态，如 `"L 85% · R 80% · 仓 60%"`）。
    pub sub_cells: String,
}

impl DeviceRecord {
    pub fn fallback_key(plugin_id: &str, name: &str) -> String {
        format!("{plugin_id}::{name}")
    }

    pub fn display_name(&self) -> &str {
        if self.alias.trim().is_empty() {
            &self.name
        } else {
            self.alias.trim()
        }
    }

    pub fn effective_form(&self) -> Form {
        self.icon
            .unwrap_or_else(|| crate::form_of(self.kind, self.display_name(), self.link))
    }

    pub fn effective_low_threshold(&self, global: u8) -> Option<u8> {
        match self.low_override {
            None => Some(global),
            Some(0) => None,
            Some(v) => Some(v.clamp(5, 40)),
        }
    }

    pub fn is_low(&self, threshold: u8) -> bool {
        let eff = self.effective_low_threshold(threshold).unwrap_or(threshold);
        !self.charging && self.percent.map(|p| p <= eff).unwrap_or(false)
    }
}

/// 全部用户设置。
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Config {
    pub anchor: Anchor,
    pub h_offset: i32,
    pub v_offset: i32,
    /// 全量兜底轮询周期（分钟，0 = 仅事件驱动）。
    pub interval_minutes: u32,
    /// 任务栏最多显示设备数（0 = 全部，1..=5）。
    pub max_shown: u32,
    pub gauge: GaugeStyle,
    pub theme_mode: ThemeMode,
    pub perf_profile: PerfProfile,
    /// 笔记本使用电池供电时自动降到 Eco 档。
    pub auto_eco_battery: bool,
    /// 低电量标红阈值（默认 15%）。
    pub low_threshold: u8,
    /// 文字条模式下充电时是否同时显示百分比数字。
    pub show_percent_charging: bool,
    /// 低电量 Windows 系统通知开关。
    pub low_notify: bool,
    /// 充电达 100% 时弹出一次充满提醒。
    pub full_notify: bool,
    /// 未知外设安全公模协议族自动探测（默认关闭，严格匹配 HID 精确布局）。
    pub auto_detect: bool,
    /// 在全部副显示器任务栏同步显示挂件。
    pub multi_monitor: bool,
    /// 本地记录轻量电量历史曲线与续航估算。
    pub record_history: bool,
}

impl Default for Config {
    fn default() -> Self {
        Self {
            anchor: Anchor::Tray,
            h_offset: DEFAULT_H_OFFSET,
            v_offset: 0,
            interval_minutes: 15,
            max_shown: MAX_SHOWN_LIMIT,
            gauge: GaugeStyle::Apple,
            theme_mode: ThemeMode::Auto,
            perf_profile: PerfProfile::Balanced,
            auto_eco_battery: true,
            low_threshold: 15,
            show_percent_charging: true,
            low_notify: true,
            full_notify: true,
            auto_detect: false,
            multi_monitor: false,
            record_history: true,
        }
    }
}

/// 完整本地存储。
#[derive(Clone, Debug)]
pub struct Store {
    pub cfg: Config,
    pub devices: Vec<DeviceRecord>,
    path: PathBuf,
}

impl Default for Store {
    fn default() -> Self {
        Self {
            cfg: Config::default(),
            devices: Vec::new(),
            path: PathBuf::new(),
        }
    }
}

fn fallback_path() -> Option<PathBuf> {
    let base = std::env::var_os("LOCALAPPDATA")?;
    Some(PathBuf::from(base).join("WirelessMonitor").join(FILE_NAME))
}

fn write_atomic(path: &Path, text: &str) -> bool {
    if let Some(dir) = path.parent() {
        let _ = fs::create_dir_all(dir);
    }
    let tmp = path.with_extension("cfg.tmp");
    let ok = fs::File::create(&tmp)
        .and_then(|mut f| f.write_all(text.as_bytes()))
        .is_ok();
    if !ok {
        let _ = fs::remove_file(&tmp);
        return false;
    }
    if fs::rename(&tmp, path).is_ok() {
        return true;
    }
    // Windows 下若目标已存在，rename 某些环境下可能失败，回退直接覆盖写
    let _ = fs::remove_file(&tmp);
    fs::File::create(path)
        .and_then(|mut f| f.write_all(text.as_bytes()))
        .is_ok()
}

/// 旧版配置文件里的单型号设备键迁移到逻辑设备键（避免升级后出现重复条目）。
fn migrate_key(plugin_id: &str, name: &str) -> String {
    match plugin_id {
        "dareu-a950" | "vgn-weisheng" | "gamesir-nova" => plugin_id.to_string(),
        _ => DeviceRecord::fallback_key(plugin_id, name),
    }
}

impl Store {
    pub fn default_path() -> PathBuf {
        std::env::current_exe()
            .ok()
            .and_then(|p| p.parent().map(|d| d.join(FILE_NAME)))
            .unwrap_or_else(|| PathBuf::from(FILE_NAME))
    }

    pub fn load() -> Self {
        let path = Self::default_path();
        Self::load_from(path)
    }

    pub fn load_from(path: PathBuf) -> Self {
        let mut store = Self {
            path: path.clone(),
            ..Self::default()
        };
        let text = match fs::read_to_string(&path) {
            Ok(t) => t,
            Err(_) => match fallback_path()
                .and_then(|p| fs::read_to_string(&p).ok().map(|t| (p, t)))
            {
                Some((p, t)) => {
                    store.path = p;
                    t
                }
                None => return store,
            },
        };
        store.parse_text(&text);
        store
    }

    pub fn parse_text(&mut self, text: &str) {
        for line in text.lines() {
            let line = line.trim();
            if line.is_empty() || line.starts_with('#') {
                continue;
            }
            let Some((k, v)) = line.split_once('=') else {
                continue;
            };
            let v = v.trim();
            match k.trim() {
                "anchor" => self.cfg.anchor = Anchor::from_code(v.parse().unwrap_or(0)),
                "h_offset" => self.cfg.h_offset = v.parse::<i32>().unwrap_or(DEFAULT_H_OFFSET).clamp(-200, 200),
                "v_offset" => self.cfg.v_offset = v.parse::<i32>().unwrap_or(0).clamp(-32, 32),
                "interval" => self.cfg.interval_minutes = v.parse().unwrap_or(15),
                "max_shown" => {
                    let n: u32 = v.parse().unwrap_or(MAX_SHOWN_LIMIT);
                    self.cfg.max_shown = if n == 0 { 0 } else { n.min(MAX_SHOWN_LIMIT) };
                }
                "gauge" => self.cfg.gauge = GaugeStyle::from_code(v.parse().unwrap_or(1)),
                "theme" => self.cfg.theme_mode = ThemeMode::from_code(v.parse().unwrap_or(0)),
                "perf" => self.cfg.perf_profile = PerfProfile::from_code(v.parse().unwrap_or(1)),
                "auto_eco_battery" => self.cfg.auto_eco_battery = v != "0",
                "low_threshold" => self.cfg.low_threshold = v.parse::<u8>().unwrap_or(15).clamp(5, 40),
                "show_percent_charging" => self.cfg.show_percent_charging = v != "0",
                "low_notify" => self.cfg.low_notify = v != "0",
                "full_notify" => self.cfg.full_notify = v != "0",
                "auto_detect" => self.cfg.auto_detect = v == "1",
                "multi_monitor" => self.cfg.multi_monitor = v == "1",
                "record_history" => self.cfg.record_history = v != "0",
                "device" => {
                    if let Some(d) = parse_device(v) {
                        // 去重合并（兼容从旧 key 迁移）
                        if let Some(existing) = self.devices.iter_mut().find(|x| x.key == d.key) {
                            if d.last_seen >= existing.last_seen {
                                *existing = d;
                            }
                        } else {
                            self.devices.push(d);
                        }
                    }
                }
                _ => {}
            }
        }
    }

    pub fn serialize(&self) -> String {
        let mut out = String::with_capacity(512);
        out.push_str("# WirelessMonitor 本地配置（与程序同目录，可直接编辑）\n");
        out.push_str(&format!("anchor={}\n", self.cfg.anchor.code()));
        out.push_str(&format!("h_offset={}\n", self.cfg.h_offset));
        out.push_str(&format!("v_offset={}\n", self.cfg.v_offset));
        out.push_str(&format!("interval={}\n", self.cfg.interval_minutes));
        out.push_str(&format!("max_shown={}\n", self.cfg.max_shown));
        out.push_str(&format!("gauge={}\n", self.cfg.gauge.code()));
        out.push_str(&format!("theme={}\n", self.cfg.theme_mode.code()));
        out.push_str(&format!("perf={}\n", self.cfg.perf_profile.code()));
        out.push_str(&format!("auto_eco_battery={}\n", if self.cfg.auto_eco_battery { 1 } else { 0 }));
        out.push_str(&format!("low_threshold={}\n", self.cfg.low_threshold));
        out.push_str(&format!(
            "show_percent_charging={}\n",
            if self.cfg.show_percent_charging { 1 } else { 0 }
        ));
        out.push_str(&format!("low_notify={}\n", if self.cfg.low_notify { 1 } else { 0 }));
        out.push_str(&format!("full_notify={}\n", if self.cfg.full_notify { 1 } else { 0 }));
        out.push_str(&format!("auto_detect={}\n", if self.cfg.auto_detect { 1 } else { 0 }));
        out.push_str(&format!("multi_monitor={}\n", if self.cfg.multi_monitor { 1 } else { 0 }));
        out.push_str(&format!("record_history={}\n", if self.cfg.record_history { 1 } else { 0 }));
        for d in &self.devices {
            out.push_str(&format!(
                "device={}\t{}\t{}\t{}\t{}\t{}\t{}\t{}\t{}\t{}\t{}\t{}\t{}\n",
                escape_field(&d.plugin_id),
                escape_field(&d.name),
                d.kind.code(),
                d.percent.map(|p| p.to_string()).unwrap_or_else(|| "-".into()),
                if d.charging { 1 } else { 0 },
                if d.shown { 1 } else { 0 },
                d.last_seen,
                d.icon.map(|f| f.code().to_string()).unwrap_or_else(|| "-".into()),
                if d.online { 1 } else { 0 },
                escape_field(&d.key),
                d.link.code(),
                escape_field(&d.alias),
                d.low_override.map(|v| v.to_string()).unwrap_or_else(|| "-".into()),
            ));
        }
        out
    }

    pub fn save(&mut self) -> bool {
        if self.path.as_os_str().is_empty() {
            return false;
        }
        let text = self.serialize();
        if write_atomic(&self.path, &text) {
            return true;
        }
        let Some(fb) = fallback_path() else {
            return false;
        };
        if write_atomic(&fb, &text) {
            self.path = fb;
            true
        } else {
            false
        }
    }

    pub fn device(&self, key: &str) -> Option<&DeviceRecord> {
        self.devices.iter().find(|d| d.key == key)
    }

    pub fn device_mut(&mut self, key: &str) -> Option<&mut DeviceRecord> {
        self.devices.iter_mut().find(|d| d.key == key)
    }
}

fn parse_device(value: &str) -> Option<DeviceRecord> {
    let parts: Vec<&str> = value.split('\t').collect();
    if parts.len() < 7 {
        return None;
    }
    let plugin_id = unescape_field(parts[0]);
    let name = unescape_field(parts[1]);
    let kind = Kind::from_code(parts[2].trim().parse().unwrap_or(4));
    let percent = parts[3].trim().parse::<u8>().ok().map(|p| p.min(100));
    let charging = parts[4].trim() == "1";
    let shown = parts[5].trim() == "1";
    let last_seen = parts[6].trim().parse().unwrap_or(0);
    let icon = parts
        .get(7)
        .and_then(|v| v.trim().parse::<u8>().ok())
        .and_then(Form::from_code);
    let online = parts.get(8).map(|v| v.trim() == "1").unwrap_or(false);
    let key = parts
        .get(9)
        .map(|v| unescape_field(v))
        .filter(|s| !s.is_empty())
        .unwrap_or_else(|| migrate_key(&plugin_id, &name));
    let link = parts
        .get(10)
        .and_then(|v| v.trim().parse::<u8>().ok())
        .map(Link::from_code)
        .unwrap_or(Link::Receiver24G);
    let alias = parts.get(11).map(|v| unescape_field(v)).unwrap_or_default();
    let low_override = parts
        .get(12)
        .and_then(|v| v.trim().parse::<u8>().ok())
        .map(|v| if v == 0 { 0 } else { v.clamp(5, 40) });

    Some(DeviceRecord {
        key,
        plugin_id,
        name,
        kind,
        link,
        percent,
        charging,
        shown,
        last_seen,
        icon,
        online,
        asleep: false,
        note: String::new(),
        alias,
        low_override,
        sub_cells: String::new(),
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn loads_legacy_cfg_and_persists_all_fields() {
        let legacy = "\
anchor=2
h_offset=12
v_offset=-2
interval=30
max_shown=3
gauge=1
device=dareu-a950\t2.4G Wireless Receiver\t0\t85\t1\t1\t1796220186\t-\t1
";
        let mut s = Store::default();
        s.parse_text(legacy);
        assert_eq!(s.cfg.anchor, Anchor::Center);
        assert_eq!(s.cfg.max_shown, 3);
        assert_eq!(s.cfg.gauge, GaugeStyle::Apple);
        assert_eq!(GaugeStyle::from_code(2), GaugeStyle::Nothing);
        for st in GaugeStyle::ALL {
            assert_eq!(GaugeStyle::from_code(st.code()), st);
        }
        assert_eq!(s.devices.len(), 1);
        assert_eq!(s.devices[0].key, "dareu-a950");
        assert!(s.devices[0].charging);

        let serialized = s.serialize();
        let mut s2 = Store::default();
        s2.parse_text(&serialized);
        assert_eq!(s2.cfg, s.cfg);
        assert_eq!(s2.devices[0].key, "dareu-a950");
        assert_eq!(s2.devices[0].percent, Some(85));
    }

    #[test]
    fn taskbar_limits_apply_after_visibility_and_cache_filtering() {
        let device = |id, kind, online, shown| {
            parse_device(&format!("{id}\t设备\t{kind}\t80\t0\t{shown}\t100\t-\t{online}")).unwrap()
        };
        let devices = [
            device("hidden", 0, 1, 0),
            device(BT_ID, 3, 0, 1),
            device("controller", 2, 0, 1),
            device("cached", 1, 0, 1),
            device("mouse", 0, 1, 1),
        ];
        assert_eq!(visible_devices(&devices, 0).count(), 2);
        let limited: Vec<_> = visible_devices(&devices, 1).collect();
        assert_eq!(limited, [&devices[3]]);
    }
}
