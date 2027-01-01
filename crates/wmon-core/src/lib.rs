//! 共享核心数据模型、配置存储、设备形态推断与前后端 IPC 协议。
//!
//! 刻意保持**零外部依赖**，让常驻后台守护进程（`wmon-daemon`）维持极致精简的体积与内存。

pub mod config;
pub mod history;
pub mod ipc;
pub mod names;

/// 设备大类。
#[derive(Clone, Copy, PartialEq, Eq, Debug, Default)]
pub enum Kind {
    Mouse,
    Keyboard,
    Gamepad,
    Headset,
    #[default]
    Other,
}

impl Kind {
    pub fn order(self) -> u8 {
        match self {
            Kind::Mouse => 0,
            Kind::Keyboard => 1,
            Kind::Gamepad => 2,
            Kind::Headset => 3,
            Kind::Other => 4,
        }
    }

    pub fn code(self) -> u8 {
        match self {
            Kind::Mouse => 0,
            Kind::Keyboard => 1,
            Kind::Gamepad => 2,
            Kind::Headset => 3,
            Kind::Other => 4,
        }
    }

    pub fn from_code(v: u8) -> Self {
        match v {
            0 => Kind::Mouse,
            1 => Kind::Keyboard,
            2 => Kind::Gamepad,
            3 => Kind::Headset,
            _ => Kind::Other,
        }
    }

    pub fn label(self) -> &'static str {
        match self {
            Kind::Mouse => "鼠标",
            Kind::Keyboard => "键盘",
            Kind::Gamepad => "手柄",
            Kind::Headset => "音频设备",
            Kind::Other => "设备",
        }
    }
}

/// 连接通道。
#[derive(Clone, Copy, PartialEq, Eq, Debug, Default)]
pub enum Link {
    #[default]
    Receiver24G,
    Wired,
    Bluetooth,
    Hid,
}

impl Link {
    pub fn code(self) -> u8 {
        match self {
            Link::Receiver24G => 0,
            Link::Wired => 1,
            Link::Bluetooth => 2,
            Link::Hid => 3,
        }
    }

    pub fn from_code(v: u8) -> Self {
        match v {
            1 => Link::Wired,
            2 => Link::Bluetooth,
            3 => Link::Hid,
            _ => Link::Receiver24G,
        }
    }

    pub fn label(self) -> &'static str {
        match self {
            Link::Receiver24G => "2.4G",
            Link::Wired => "USB 有线",
            Link::Bluetooth => "蓝牙",
            Link::Hid => "HID 标准",
        }
    }
}

/// 图标形态（比 `Kind` 更细，覆盖 9 种外设矢量图形）。
#[derive(Clone, Copy, PartialEq, Eq, Debug, Default)]
pub enum Form {
    Mouse,
    Keyboard,
    Gamepad,
    Headphone,
    Earbuds,
    HeadsetMic,
    Speaker,
    Bluetooth,
    #[default]
    Device,
}

impl Form {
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

    pub fn from_code(v: u8) -> Option<Self> {
        Self::ALL.get(v as usize).copied()
    }

    pub fn label(self) -> &'static str {
        match self {
            Form::Mouse => "鼠标",
            Form::Keyboard => "键盘",
            Form::Gamepad => "手柄",
            Form::Headphone => "头戴耳机",
            Form::Earbuds => "入耳耳机",
            Form::HeadsetMic => "游戏耳麦",
            Form::Speaker => "音箱",
            Form::Bluetooth => "蓝牙设备",
            Form::Device => "其它设备",
        }
    }
}

/// 根据设备名、类别、连接方式自动推断图标形态。
pub fn form_of(kind: Kind, name: &str, link: Link) -> Form {
    if let Some(f) = names::form_from_name(name) {
        return f;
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

/// 任务栏水平锚点。
#[derive(Clone, Copy, PartialEq, Eq, Debug, Default)]
pub enum Anchor {
    #[default]
    Tray,
    Left,
    Center,
}

impl Anchor {
    pub const ALL: [Anchor; 3] = [Anchor::Tray, Anchor::Left, Anchor::Center];

    pub fn code(self) -> u32 {
        match self {
            Anchor::Tray => 0,
            Anchor::Left => 1,
            Anchor::Center => 2,
        }
    }

    pub fn from_code(v: u32) -> Self {
        match v {
            1 => Anchor::Left,
            2 => Anchor::Center,
            _ => Anchor::Tray,
        }
    }

    pub fn label(self) -> &'static str {
        match self {
            Anchor::Tray => "右下角",
            Anchor::Left => "最左端",
            Anchor::Center => "居中",
        }
    }
}

/// 电量视觉方案（1 款文字条 + 6 款独立设计语言圆环，移除旧版普通圆环，点阵直接升级为 Nothing 矩阵）。
#[derive(Clone, Copy, PartialEq, Eq, Debug, Default, Hash)]
pub enum GaugeStyle {
    /// 纯文字条（图标 + 百分比）。
    Text,
    /// Apple · Liquid Glass 液态玻璃（兼容旧版 `gauge=1`）。
    #[default]
    Apple,
    /// Nothing · Glyph Matrix 点阵矩阵（兼容旧版 `gauge=2`）。
    Nothing,
    /// Optical Glass · 棱镜折射环。
    Optical,
    /// Google · Material 3 Expressive 动态波浪。
    Google,
    /// Microsoft · Fluent 2 Acrylic 云母流光。
    Fluent,
    /// Linear · 精密矢量轨道。
    Linear,
}

impl GaugeStyle {
    pub const RINGS: [GaugeStyle; 6] = [
        GaugeStyle::Optical,
        GaugeStyle::Apple,
        GaugeStyle::Google,
        GaugeStyle::Nothing,
        GaugeStyle::Fluent,
        GaugeStyle::Linear,
    ];

    pub const ALL: [GaugeStyle; 7] = [
        GaugeStyle::Text,
        GaugeStyle::Optical,
        GaugeStyle::Apple,
        GaugeStyle::Google,
        GaugeStyle::Nothing,
        GaugeStyle::Fluent,
        GaugeStyle::Linear,
    ];

    pub fn code(self) -> u32 {
        match self {
            GaugeStyle::Text => 0,
            GaugeStyle::Apple => 1,
            GaugeStyle::Nothing => 2,
            GaugeStyle::Optical => 3,
            GaugeStyle::Google => 4,
            GaugeStyle::Fluent => 5,
            GaugeStyle::Linear => 6,
        }
    }

    pub fn from_code(v: u32) -> Self {
        match v {
            0 => GaugeStyle::Text,
            1 => GaugeStyle::Apple,
            2 => GaugeStyle::Nothing,
            3 => GaugeStyle::Optical,
            4 => GaugeStyle::Google,
            5 => GaugeStyle::Fluent,
            6 => GaugeStyle::Linear,
            _ => GaugeStyle::Apple,
        }
    }

    pub fn label(self) -> &'static str {
        match self {
            GaugeStyle::Text => "文字条",
            GaugeStyle::Optical => "棱镜折射",
            GaugeStyle::Apple => "液态玻璃",
            GaugeStyle::Google => "表现波浪",
            GaugeStyle::Nothing => "点阵矩阵",
            GaugeStyle::Fluent => "云母流光",
            GaugeStyle::Linear => "精密轨道",
        }
    }

    pub fn brand(self) -> &'static str {
        match self {
            GaugeStyle::Text => "Text",
            GaugeStyle::Optical => "Optical Glass",
            GaugeStyle::Apple => "Apple",
            GaugeStyle::Google => "Google M3",
            GaugeStyle::Nothing => "Nothing",
            GaugeStyle::Fluent => "Fluent 2",
            GaugeStyle::Linear => "Linear",
        }
    }
}

/// 任务栏深浅色主题策略。
#[derive(Clone, Copy, PartialEq, Eq, Debug, Default)]
pub enum ThemeMode {
    /// 自动跟随系统任务栏（`SystemUsesLightTheme`）。
    #[default]
    Auto,
    Light,
    Dark,
}

impl ThemeMode {
    pub const ALL: [ThemeMode; 3] = [ThemeMode::Auto, ThemeMode::Light, ThemeMode::Dark];

    pub fn code(self) -> u32 {
        match self {
            ThemeMode::Auto => 0,
            ThemeMode::Light => 1,
            ThemeMode::Dark => 2,
        }
    }

    pub fn from_code(v: u32) -> Self {
        match v {
            1 => ThemeMode::Light,
            2 => ThemeMode::Dark,
            _ => ThemeMode::Auto,
        }
    }

    pub fn label(self) -> &'static str {
        match self {
            ThemeMode::Auto => "跟随系统",
            ThemeMode::Light => "浅色",
            ThemeMode::Dark => "深色",
        }
    }
}

/// 性能分级预设。
#[derive(Clone, Copy, PartialEq, Eq, Debug, Default)]
pub enum PerfProfile {
    /// 极省电：纯事件驱动 + 低频兜底，接近零唤醒。
    Eco,
    /// 平衡（默认）：活跃外设 60s / 充电态 20s / 蓝牙 10s / 手柄按需 15s。
    #[default]
    Balanced,
    /// 实时：活跃外设 15s / 充电态 10s / 蓝牙 5s / 手柄按需 8s。
    Pro,
}

impl PerfProfile {
    pub const ALL: [PerfProfile; 3] = [PerfProfile::Eco, PerfProfile::Balanced, PerfProfile::Pro];

    pub fn code(self) -> u32 {
        match self {
            PerfProfile::Eco => 0,
            PerfProfile::Balanced => 1,
            PerfProfile::Pro => 2,
        }
    }

    pub fn from_code(v: u32) -> Self {
        match v {
            0 => PerfProfile::Eco,
            2 => PerfProfile::Pro,
            _ => PerfProfile::Balanced,
        }
    }

    pub fn label(self) -> &'static str {
        match self {
            PerfProfile::Eco => "极省电",
            PerfProfile::Balanced => "智能平衡",
            PerfProfile::Pro => "实时电竞",
        }
    }

    pub fn subtitle(self) -> &'static str {
        match self {
            PerfProfile::Eco => "纯事件驱动，接近 0% 唤醒",
            PerfProfile::Balanced => "充电秒感 · 兼顾流畅与省电",
            PerfProfile::Pro => "10~15s 实时同步电量与充电",
        }
    }

    /// 活跃外设轻量轮询间隔（秒）。
    pub fn active_poll_secs(self) -> u64 {
        match self {
            PerfProfile::Eco => 900,
            PerfProfile::Balanced => 60,
            PerfProfile::Pro => 15,
        }
    }

    /// 充电中设备的快速确认间隔（秒）。
    pub fn charging_poll_secs(self) -> u64 {
        match self {
            PerfProfile::Eco => 120,
            PerfProfile::Balanced => 20,
            PerfProfile::Pro => 10,
        }
    }

    /// 蓝牙设备探测间隔（秒）。
    pub fn bt_poll_secs(self) -> u64 {
        match self {
            PerfProfile::Eco => 30,
            PerfProfile::Balanced => 10,
            PerfProfile::Pro => 5,
        }
    }

    /// 手柄（仅检测到接收器时）探测间隔（秒）。
    pub fn gamepad_poll_secs(self) -> u64 {
        match self {
            PerfProfile::Eco => 30,
            PerfProfile::Balanced => 15,
            PerfProfile::Pro => 8,
        }
    }
}

/// 一次电量读数。
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Reading {
    pub percent: Option<u8>,
    pub charging: bool,
    pub online: Option<bool>,
    pub note: Option<String>,
    /// 真无线耳机分仓明细（如 `"L 85% · R 80% · 仓 60%"`）。
    pub sub_cells: Option<String>,
}

impl Reading {
    pub fn new(percent: u8) -> Self {
        Self {
            percent: Some(percent.min(100)),
            charging: false,
            online: Some(true),
            note: None,
            sub_cells: None,
        }
    }

    pub fn charging(mut self, c: bool) -> Self {
        self.charging = c;
        self
    }

    pub fn online(mut self, o: Option<bool>) -> Self {
        self.online = o;
        self
    }

    pub fn note(mut self, s: impl Into<String>) -> Self {
        self.note = Some(s.into());
        self
    }

    pub fn sub_cells(mut self, s: impl Into<String>) -> Self {
        self.sub_cells = Some(s.into());
        self
    }
}

/// 转义单行 TSV 字段。
pub fn escape_field(s: &str) -> String {
    let mut out = String::with_capacity(s.len());
    for c in s.chars() {
        match c {
            '\\' => out.push_str("\\\\"),
            '\t' => out.push_str("\\t"),
            '\n' => out.push_str("\\n"),
            '\r' => out.push_str("\\r"),
            other => out.push(other),
        }
    }
    out
}

/// 反转义单行 TSV 字段。
pub fn unescape_field(s: &str) -> String {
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
            Some('r') => out.push('\r'),
            Some('\\') => out.push('\\'),
            Some(other) => out.push(other),
            None => out.push('\\'),
        }
    }
    out
}
