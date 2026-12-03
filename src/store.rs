//! 本地存储：设置与设备缓存全部写在**程序所在目录**的一个配置文件里。
//!
//! - 不写 `%APPDATA%`、不写注册表（唯一例外是「开机自动启动」必须登记到
//!   `HKCU\...\Run`，这是 Windows 规定的机制，没有替代方案）。
//! - 文件格式是纯文本 `key=value`，字段之间用制表符分隔，便于人工查看与手工修复。
//! - 缓存里记录了见过哪些设备、属于哪个插件、上次读到多少电量，
//!   下次启动时即使设备还在休眠，也能先把上次的值显示出来。

use std::collections::BTreeMap;
use std::fs;
use std::io::Write;
use std::path::{Path, PathBuf};

use crate::plugin::{Form, Kind};

/// 配置文件名（与 exe 同目录）。
pub const FILE_NAME: &str = "WirelessMonitor.cfg";

/// 默认水平偏移：比贴着通知区域再往右挪一点点。
pub const DEFAULT_H_OFFSET: i32 = 8;

fn kind_code(k: Kind) -> u8 {
    match k {
        Kind::Mouse => 0,
        Kind::Keyboard => 1,
        Kind::Gamepad => 2,
        Kind::Headset => 3,
        Kind::Other => 4,
    }
}

fn code_kind(v: u8) -> Kind {
    match v {
        0 => Kind::Mouse,
        1 => Kind::Keyboard,
        2 => Kind::Gamepad,
        3 => Kind::Headset,
        _ => Kind::Other,
    }
}

fn escape(s: &str) -> String {
    s.replace('\\', "\\\\").replace('\t', "\\t").replace('\n', "\\n")
}

fn unescape(s: &str) -> String {
    let mut out = String::with_capacity(s.len());
    let mut chars = s.chars();
    while let Some(c) = chars.next() {
        if c != '\\' {
            out.push(c);
            continue;
        }
        match chars.next() {
            Some('t') => out.push('\t'),
            Some('n') => out.push('\n'),
            Some('\\') => out.push('\\'),
            Some(other) => out.push(other),
            None => out.push('\\'),
        }
    }
    out
}

/// 一台见过的设备。
#[derive(Clone, Debug)]
pub struct CachedDevice {
    /// 稳定标识：插件 id + 设备名。
    pub key: String,
    pub plugin_id: String,
    pub name: String,
    pub kind: Kind,
    /// 上次读到的电量（0..100）。
    pub percent: Option<u8>,
    pub charging: bool,
    /// 是否在任务栏上显示。
    pub shown: bool,
    /// 上次成功读取的时间（Unix 秒）。
    pub last_seen: u64,
    /// 用户手动指定的图标；`None` = 按设备名 / 类别自动判断。
    pub icon: Option<Form>,
    /// 上一次轮询时是否在线（真实读到）。菜单用它把刚接上的设备排到最前。
    pub online: bool,
}

impl CachedDevice {
    pub fn make_key(plugin_id: &str, name: &str) -> String {
        format!("{}::{}", plugin_id, name)
    }
}

/// 全部本地状态。
#[derive(Debug, Clone)]
pub struct Store {
    pub anchor: u32,
    pub h_offset: i32,
    pub v_offset: i32,
    pub interval: u32,
    /// 任务栏上最多同时显示几台设备。0 或超过 5 都按 5 处理。
    pub max_shown: u32,
    /// 电量视觉方案：0 = 文字条，1 = 圆环，2 = 点阵刻度。
    pub gauge: u32,
    pub devices: Vec<CachedDevice>,
    /// 插件 id → 是否启用（旧字段，保留兼容）。
    pub plugins: BTreeMap<String, bool>,
    path: PathBuf,
}

impl Default for Store {
    fn default() -> Self {
        Store {
            anchor: 0,
            h_offset: DEFAULT_H_OFFSET,
            v_offset: 0,
            interval: 15,
            max_shown: 5,
            gauge: 0,
            devices: Vec::new(),
            plugins: BTreeMap::new(),
            path: PathBuf::new(),
        }
    }
}

/// 程序目录写不进时的退路：`%LOCALAPPDATA%\WirelessMonitor\WirelessMonitor.cfg`。
///
/// 装到 `Program Files` 时 exe 同目录对普通用户只读，设置会静默丢失，
/// 这时改写到用户目录，下次启动优先读回退位置。
fn fallback_path() -> Option<PathBuf> {
    let base = std::env::var_os("LOCALAPPDATA")?;
    Some(PathBuf::from(base).join("WirelessMonitor").join(FILE_NAME))
}

fn write_cfg(path: &Path, text: &str) -> bool {
    if let Some(dir) = path.parent() {
        let _ = fs::create_dir_all(dir);
    }
    fs::File::create(path)
        .and_then(|mut file| file.write_all(text.as_bytes()))
        .is_ok()
}

impl Store {
    /// 配置文件路径：exe 同目录。
    pub fn path() -> PathBuf {
        match std::env::current_exe() {
            Ok(exe) => exe
                .parent()
                .map(|p| p.join(FILE_NAME))
                .unwrap_or_else(|| PathBuf::from(FILE_NAME)),
            Err(_) => PathBuf::from(FILE_NAME),
        }
    }

    pub fn load() -> Store {
        let path = Store::path();
        let mut store = Store {
            path: path.clone(),
            ..Store::default()
        };
        let text = match fs::read_to_string(&path) {
            Ok(t) => t,
            Err(_) => match fallback_path().and_then(|p| fs::read_to_string(&p).ok().map(|t| (p, t))) {
                Some((p, t)) => {
                    store.path = p;
                    t
                }
                None => return store,
            },
        };
        for line in text.lines() {
            let line = line.trim();
            if line.is_empty() || line.starts_with('#') {
                continue;
            }
            let Some((key, value)) = line.split_once('=') else {
                continue;
            };
            match key.trim() {
                "anchor" => store.anchor = value.trim().parse().unwrap_or(0),
                "h_offset" => store.h_offset = value.trim().parse().unwrap_or(DEFAULT_H_OFFSET),
                "v_offset" => store.v_offset = value.trim().parse().unwrap_or(0),
                "interval" => store.interval = value.trim().parse().unwrap_or(15),
            "max_shown" => store.max_shown = value.trim().parse().unwrap_or(5),
                "gauge" => store.gauge = value.trim().parse().unwrap_or(0),
                "plugin" => {
                    let mut parts = value.split('\t');
                    if let (Some(id), Some(on)) = (parts.next(), parts.next()) {
                        store
                            .plugins
                            .insert(unescape(id), on.trim() == "1");
                    }
                }
                "device" => {
                    if let Some(d) = parse_device(value) {
                        store.devices.push(d);
                    }
                }
                _ => {}
            }
        }
        store
    }

    pub fn save(&mut self) -> bool {
        if self.path.as_os_str().is_empty() {
            return false;
        }
        let mut out = String::new();
        out.push_str("# 无线设备电量 · 本地配置（与程序同目录，可直接编辑）\n");
        out.push_str("# 设备字段：插件id\\t名称\\t类别\\t电量\\t充电\\t显示\\t最后读取时间\\t图标（- = 自动）\\t在线\n");
        out.push_str(&format!("anchor={}\n", self.anchor));
        out.push_str(&format!("h_offset={}\n", self.h_offset));
        out.push_str(&format!("v_offset={}\n", self.v_offset));
        out.push_str(&format!("interval={}\n", self.interval));
        out.push_str(&format!("max_shown={}\n", self.max_shown));
        out.push_str(&format!("gauge={}\n", self.gauge.min(2)));
        for (id, on) in &self.plugins {
            out.push_str(&format!("plugin={}\t{}\n", escape(id), if *on { 1 } else { 0 }));
        }
        for d in &self.devices {
            out.push_str(&format!(
                "device={}\t{}\t{}\t{}\t{}\t{}\t{}\t{}\t{}\n",
                escape(&d.plugin_id),
                escape(&d.name),
                kind_code(d.kind),
                d.percent.map(|p| p.to_string()).unwrap_or_else(|| "-".into()),
                if d.charging { 1 } else { 0 },
                if d.shown { 1 } else { 0 },
                d.last_seen,
                d.icon.map(|f| f.code().to_string()).unwrap_or_else(|| "-".into()),
                if d.online { 1 } else { 0 }
            ));
        }
        if write_cfg(&self.path, &out) {
            return true;
        }
        // 程序目录不可写（装在 Program Files 下）：退到用户目录
        let Some(fallback) = fallback_path() else {
            return false;
        };
        if write_cfg(&fallback, &out) {
            self.path = fallback;
            true
        } else {
            false
        }
    }

    pub fn device(&self, key: &str) -> Option<&CachedDevice> {
        self.devices.iter().find(|d| d.key == key)
    }

    pub fn is_shown(&self, key: &str) -> bool {
        self.device(key).map(|d| d.shown).unwrap_or(true)
    }

    pub fn set_shown(&mut self, key: &str, shown: bool) {
        if let Some(d) = self.devices.iter_mut().find(|d| d.key == key) {
            d.shown = shown;
        }
    }

    /// 记住一次读取结果（新设备会追加进来）。
    ///
    /// `online` 表示这台设备此刻是否真的接入（读到电量且在位）。
    /// 菜单靠它把「刚接上的设备」顶到最上面。
    pub fn remember(
        &mut self,
        plugin_id: &str,
        name: &str,
        kind: Kind,
        percent: Option<u8>,
        charging: bool,
        online: bool,
    ) -> bool {
        let key = CachedDevice::make_key(plugin_id, name);
        let now = std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .map(|d| d.as_secs())
            .unwrap_or(0);
        match self.devices.iter_mut().find(|d| d.key == key) {
            Some(d) => {
                let retained_percent = percent.or(d.percent);
                let changed = d.percent != retained_percent
                    || d.charging != charging
                    || d.kind != kind
                    || d.online != online;
                d.percent = retained_percent;
                d.charging = charging;
                d.kind = kind;
                d.online = online;
                d.last_seen = now;
                changed
            }
            None => {
                self.devices.push(CachedDevice {
                    key,
                    plugin_id: plugin_id.to_string(),
                    name: name.to_string(),
                    kind,
                    percent,
                    charging,
                    online,
                    shown: true,
                    last_seen: now,
                    icon: None,
                });
                true
            }
        }
    }

    /// 有缓存的插件 id，最近用过的排在前面。
    ///
    /// 轮询时先查这些插件，让上次用过的设备优先出结果。
    pub fn priority_plugin_ids(&self) -> Vec<String> {
        let mut seen: Vec<(String, u64)> = Vec::new();
        for d in &self.devices {
            match seen.iter_mut().find(|(id, _)| *id == d.plugin_id) {
                Some(slot) => slot.1 = slot.1.max(d.last_seen),
                None => seen.push((d.plugin_id.clone(), d.last_seen)),
            }
        }
        // 按最近使用时间倒序（最近的排前面）
        seen.sort_by_key(|a| std::cmp::Reverse(a.1));
        seen.into_iter().map(|(id, _)| id).collect()
    }

    /// 缓存设备排序后的列表：**当前接入的排最前**，再按类别、最近使用。
    ///
    /// 菜单只有一份列表，靠这里的顺序把「现在的设备」顶到最上面：
    /// 插上一只手柄它立刻出现在最前，拔掉就沉到后面（不删条目，
    /// 保留电量与显示开关）。
    ///
    /// `online_hint` 是本次轮询真的读到的设备名：优先用它判断，
    /// 因为它比缓存里的 `online` 新（缓存可能还停在上一轮）。
    pub fn ordered_devices(&self) -> Vec<CachedDevice> {
        self.ordered_devices_with(&[])
    }

    /// 同上，但用本次轮询结果作为「当前是否接入」的依据。
    pub fn ordered_devices_with(&self, online_hint: &[&str]) -> Vec<CachedDevice> {
        let order = self.priority_plugin_ids();
        let mut list = self.devices.clone();
        list.sort_by_key(|d| {
            let rank = order
                .iter()
                .position(|id| *id == d.plugin_id)
                .unwrap_or(usize::MAX);
            // 本次读到了就算在线（排在前面）；否则看缓存里的标志
            let online = online_hint.iter().any(|n| *n == d.name) || d.online;
            // online 为 true 的排前面（false < true，所以取反）
            (!online, d.kind.order(), rank, d.name.clone())
        });
        list
    }
}

fn parse_device(value: &str) -> Option<CachedDevice> {
    let parts: Vec<&str> = value.split('\t').collect();
    if parts.len() < 7 {
        return None;
    }
    let plugin_id = unescape(parts[0]);
    let name = unescape(parts[1]);
    let kind = code_kind(parts[2].trim().parse().unwrap_or(4));
    let percent = parts[3].trim().parse::<u8>().ok();
    let charging = parts[4].trim() == "1";
    let shown = parts[5].trim() == "1";
    let last_seen = parts[6].trim().parse().unwrap_or(0);
    let icon = parts.get(7).and_then(|v| v.trim().parse::<u8>().ok()).and_then(Form::from_code);
    // 旧配置没有第 9 列（在线位）：当作离线，下次轮询会自己刷新
    let online = parts.get(8).map(|v| v.trim() == "1").unwrap_or(false);
    Some(CachedDevice {
        key: CachedDevice::make_key(&plugin_id, &name),
        plugin_id,
        name,
        kind,
        percent,
        charging,
        shown,
        last_seen,
        icon,
        online,
    })
}
