//! 插件契约：一个设备型号 = 一个 `BatteryPlugin` 实现，在 `registry.rs` 里登记一行。
//!
//! 插件只允许**只读查询**。接口刻意不提供任何写入口，避免误改设备持久配置。

use crate::hid::HidCollection;

/// 设备类别，决定任务栏上显示的图标字形。
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Kind {
    Mouse,
    Keyboard,
    Headset,
    Gamepad,
    Other,
}

impl Kind {
    /// 任务栏排序权重：鼠标 → 键盘 → 手柄 → 耳机 → 其它。
    pub fn order(self) -> u8 {
        match self {
            Kind::Mouse => 0,
            Kind::Keyboard => 1,
            Kind::Gamepad => 2,
            Kind::Headset => 3,
            Kind::Other => 4,
        }
    }
}

/// 读取方式，仅用于界面提示。
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Link {
    Receiver24G,
    Wired,
    Bluetooth,
}

impl Link {
    pub fn label(self) -> &'static str {
        match self {
            Link::Receiver24G => "2.4G 接收器",
            Link::Wired => "USB 有线",
            Link::Bluetooth => "蓝牙",
        }
    }
}

/// 一次电量查询的结果。
#[derive(Clone, Debug, Default)]
pub struct Reading {
    /// 0..=100；`None` 表示这次没读到数值。
    pub percent: Option<u8>,
    pub charging: bool,
    /// 设备侧在线位。`Some(false)` = 休眠/离线，此时 `percent` 可能是接收器缓存值。
    pub online: Option<bool>,
    /// 附加说明，例如「缓存值」「休眠中」。
    pub note: Option<String>,
}

impl Reading {
    pub fn new(percent: u8) -> Self {
        Reading {
            percent: Some(percent.min(100)),
            charging: false,
            online: Some(true),
            note: None,
        }
    }

    pub fn charging(mut self, charging: bool) -> Self {
        self.charging = charging;
        self
    }

    pub fn online(mut self, online: Option<bool>) -> Self {
        self.online = online;
        self
    }

    pub fn note(mut self, note: impl Into<String>) -> Self {
        self.note = Some(note.into());
        self
    }
}

/// 传给插件的一次查询上下文。
pub struct Probe<'a> {
    /// 本次枚举到的、属于同一 VID/PID 的全部 HID 集合。
    pub collections: &'a [HidCollection],
    /// 界面名字（通常来自产品字符串）。
    pub name: String,
    /// 用户为该插件保存的设置。
    pub config: &'a PluginConfig,
}

/// 插件设置的类型。v1 只有开关。
#[derive(Clone, Copy, Debug)]
pub enum OptionKind {
    Bool(bool),
}

impl OptionKind {
    pub fn default_bool(self) -> bool {
        match self {
            OptionKind::Bool(v) => v,
        }
    }
}

/// 插件声明的一项设置，界面会自动生成勾选项。
pub struct PluginOption {
    /// 持久化用的键名（注册表值名）。
    pub key: &'static str,
    /// 中文显示名。
    pub label: &'static str,
    pub kind: OptionKind,
}

impl PluginOption {
    pub const fn checkbox(key: &'static str, label: &'static str, default: bool) -> Self {
        PluginOption {
            key,
            label,
            kind: OptionKind::Bool(default),
        }
    }
}

/// 一个插件的设置集合（键 → 开关值）。
#[derive(Clone, Debug, Default)]
pub struct PluginConfig {
    values: Vec<(String, bool)>,
}

impl PluginConfig {
    pub fn set(&mut self, key: &str, value: bool) {
        if let Some(slot) = self.values.iter_mut().find(|(k, _)| k == key) {
            slot.1 = value;
        } else {
            self.values.push((key.to_string(), value));
        }
    }

    /// 取开关值；没有保存过时用插件声明的默认值。
    pub fn get_bool(&self, option: &PluginOption) -> bool {
        self.values
            .iter()
            .find(|(k, _)| k == option.key)
            .map(|(_, v)| *v)
            .unwrap_or_else(|| option.kind.default_bool())
    }

    /// 按键名取开关值，缺省按 `fallback` 处理。
    pub fn bool_or(&self, key: &str, fallback: bool) -> bool {
        self.values
            .iter()
            .find(|(k, _)| k == key)
            .map(|(_, v)| *v)
            .unwrap_or(fallback)
    }
}

/// 一个设备插件。
pub trait BatteryPlugin: Sync {
    /// 插件短标识，同时作为设置存储里的键。
    fn id(&self) -> &'static str;

    /// 设备找不到时使用的兜底显示名。
    fn display_name(&self) -> &'static str;

    fn kind(&self) -> Kind;

    /// 该插件认领哪些集合（`collections` 只含同一 VID/PID 下的集合）。
    fn matches(&self, collections: &[HidCollection]) -> bool;

    /// 只读查询一次电量。
    fn poll(&self, probe: &Probe<'_>) -> Option<Reading>;

    /// 连接方式，仅用于提示文本。
    fn link(&self, _collections: &[HidCollection]) -> Link {
        Link::Receiver24G
    }

    /// 充电状态。
    ///
    /// 协议里没给充电位的设备（比如 weisheng 键盘）就靠连接方式推断，
    /// 由插件自己覆盖实现；不知道就返回 `None`。
    fn charging(&self, _collections: &[HidCollection]) -> Option<bool> {
        None
    }

    /// 插件自己的设置项（留空表示没有设置）。
    fn options(&self) -> &'static [PluginOption] {
        &[]
    }

    /// 调试用：返回一次原始应答帧（`--raw` 命令使用）。
    fn debug_raw(&self, _probe: &Probe<'_>) -> Option<Vec<u8>> {
        None
    }
}

/// 一次轮询得到的一台设备状态。
pub struct DeviceState {
    pub plugin_id: String,
    pub name: String,
    pub kind: Kind,
    pub link: Link,
    pub reading: Option<Reading>,
}

impl DeviceState {
    /// 界面显示用的百分比（可能是上一次成功读到的值）。
    pub fn percent(&self) -> Option<u8> {
        self.reading.as_ref().and_then(|r| r.percent)
    }

    pub fn charging(&self) -> bool {
        self.reading.as_ref().map(|r| r.charging).unwrap_or(false)
    }

    /// 设备休眠/离线（在线位为假）。
    pub fn offline(&self) -> bool {
        matches!(self.reading.as_ref().and_then(|r| r.online), Some(false))
    }
}
