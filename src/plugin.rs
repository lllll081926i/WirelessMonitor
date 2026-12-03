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
    /// 走 HID 标准电量字段，具体是接收器还是蓝牙由系统决定，插件不去猜。
    Hid,
}

impl Link {
    pub fn label(self) -> &'static str {
        match self {
            Link::Receiver24G => "2.4G 接收器",
            Link::Wired => "USB 有线",
            Link::Bluetooth => "蓝牙",
            Link::Hid => "HID 标准报表",
        }
    }
}

/// 任务栏图标形状。
///
/// 比 `Kind` 更细：同为耳机，头戴式、入耳式、带麦克风的耳麦画法不一样。
/// 由设备名和连接方式推断（见 [`form_of`]），不额外占存储字段。
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Form {
    Mouse,
    Keyboard,
    Gamepad,
    /// 头戴式耳机（没有麦克风的画法）
    Headphone,
    /// 入耳式 / 真无线
    Earbuds,
    /// 带麦克风的耳麦
    HeadsetMic,
    /// 音箱
    Speaker,
    /// 蓝牙设备（类别未知）
    Bluetooth,
    /// 其它设备
    Device,
}

impl Form {
    /// 菜单里的排列顺序（也是配置文件里的编码顺序，不要随便调）。
    pub const ALL: [Form; 9] = [
        Form::Mouse,
        Form::Keyboard,
        Form::Gamepad,
        Form::Headphone,
        Form::Earbuds,
        Form::HeadsetMic,
        Form::Speaker,
        Form::Bluetooth,
        Form::Device,
    ];

    /// 菜单显示名。
    pub fn label(self) -> &'static str {
        match self {
            Form::Mouse => "鼠标",
            Form::Keyboard => "键盘",
            Form::Gamepad => "手柄",
            Form::Headphone => "头戴耳机",
            Form::Earbuds => "入耳式 / 真无线",
            Form::HeadsetMic => "耳麦（带麦克风）",
            Form::Speaker => "音箱",
            Form::Bluetooth => "蓝牙设备",
            Form::Device => "其它设备",
        }
    }

    pub fn code(self) -> u8 {
        match self {
            Form::Mouse => 0,
            Form::Keyboard => 1,
            Form::Gamepad => 2,
            Form::Headphone => 3,
            Form::Earbuds => 4,
            Form::HeadsetMic => 5,
            Form::Speaker => 6,
            Form::Bluetooth => 7,
            Form::Device => 8,
        }
    }

    pub fn from_code(v: u8) -> Option<Form> {
        Form::ALL.get(v as usize).copied()
    }

    /// 候选字形：先用第一个，字体里没有这个字形（旧版 Windows）就往后退。
    pub fn glyphs(self) -> &'static [char] {
        match self {
            Form::Mouse => &['\u{E962}'],
            Form::Keyboard => &['\u{E765}'],
            Form::Gamepad => &['\u{E7FC}'],
            Form::Headphone => &['\u{ED30}', '\u{E7F6}'],
            Form::Earbuds => &['\u{F27C}', '\u{E7F6}'],
            Form::HeadsetMic => &['\u{E95B}', '\u{ED30}', '\u{E7F6}'],
            Form::Speaker => &['\u{E7F5}', '\u{E8D6}'],
            Form::Bluetooth => &['\u{E702}', '\u{E772}'],
            Form::Device => &['\u{E772}'],
        }
    }

    /// 菜单等纯文本场合用的前缀。
    ///
    /// 不用 emoji：系统菜单对彩色字体的支持不稳定，
    /// 不同 Windows 版本会渲染成方框或彩色块，与菜单灰底也不协调。
    pub fn symbol(self) -> &'static str {
        match self {
            Form::Mouse => "鼠标",
            Form::Keyboard => "键盘",
            Form::Gamepad => "手柄",
            Form::Headphone => "耳机",
            Form::Earbuds => "入耳",
            Form::HeadsetMic => "耳麦",
            Form::Speaker => "音箱",
            Form::Bluetooth => "蓝牙",
            Form::Device => "设备",
        }
    }
}

/// 按名字、类别、连接方式推断图标形状。
///
/// 名字里的型号特征最准（`WH-1000XM5`、`FreeBuds Pro`、`JBL Flip`），
/// 见 [`crate::names`] 的品牌特征表；名字看不出来时再退回类别。
pub fn form_of(kind: Kind, name: &str, link: Link) -> Form {
    if let Some(form) = crate::names::form_from_name(name) {
        return form;
    }
    match kind {
        Kind::Mouse => Form::Mouse,
        Kind::Keyboard => Form::Keyboard,
        Kind::Gamepad => Form::Gamepad,
        Kind::Headset => Form::Headphone,
        Kind::Other => {
            if link == Link::Bluetooth {
                Form::Bluetooth
            } else {
                Form::Device
            }
        }
    }
}

/// 一次电量查询的结果。
#[derive(Clone, Debug, Default, PartialEq, Eq)]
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
