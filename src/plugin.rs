//! 插件契约。
//!
//! # 怎么加一台设备
//!
//! 1. 在 `src/plugins/` 建一个文件，照 `_template.rs` 填空；
//! 2. 在 `src/plugins/mod.rs` 的 `all()` 里加一行。
//!
//! 没有注册表文件、没有配置、没有动态加载 —— 编译期注册，加一个插件就是加一个模块。
//!
//! # 硬性约束
//!
//! * **只读**。trait 不提供任何写设备的入口，`poll()` 只允许发查询命令。
//! * **无状态**。每次 `poll()` 都是独立的一次查询，插件不保存连接、不保存上次结果。
//! * **自己开自己关**。插件内部打开 HID 句柄，用完必须关闭（`HidDev` 的 `Drop` 会处理）。
//! * **不阻塞太久**。单次 `poll()` 应在 2 秒内返回，超时就当读不到。
//! * **`matches()` 要严格**。同一个接收器往往暴露 5~8 个 HID 集合，
//!   只比对 VID/PID 会把无关集合也认领进来，之后 `read()` 必然报错。
//!
//! # 三个必答题
//!
//! 写一个插件前先确认这三件事，`README` 里也要求写清楚：
//!
//! | 问题 | 对应实现 |
//! |---|---|
//! | 电量在哪个字节？ | `poll()` 返回的 `Reading::percent` |
//! | 充电状态怎么判定？ | 应答帧里有位就填 `Reading::charging`；没有就实现 `charging()` |
//! | 设备休眠时是什么表现？ | 超时 / 错误码 / 回缓存值，决定返回 `None` 还是带 `note` 的 `Reading` |

use crate::hid::HidCollection;

/// 设备类别，决定任务栏上显示的图标字形与排序。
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

    /// 中文名，用于菜单与命令行输出。
    pub fn label(self) -> &'static str {
        match self {
            Kind::Mouse => "鼠标",
            Kind::Keyboard => "键盘",
            Kind::Gamepad => "手柄",
            Kind::Headset => "耳机",
            Kind::Other => "设备",
        }
    }
}

/// 读取方式，仅用于界面提示，不影响逻辑。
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
///
/// 用 builder 构造，比一堆 `struct` 字面量好读：
///
/// ```ignore
/// Some(Reading::new(87).charging(true))
/// Some(Reading::unread("设备休眠，按一下鼠标键后自动重读"))
/// ```
#[derive(Clone, Debug, Default)]
pub struct Reading {
    /// 0..=100；`None` 表示这次没读到数值（界面显示 `?`）。
    pub percent: Option<u8>,
    pub charging: bool,
    /// 设备侧在线位。`Some(false)` = 休眠/离线，此时 `percent` 可能是接收器缓存值。
    pub online: Option<bool>,
    /// 附加说明，显示在悬停提示里。
    pub note: Option<String>,
}

impl Reading {
    /// 读到了有效电量。
    pub fn new(percent: u8) -> Self {
        Reading {
            percent: Some(percent.min(100)),
            charging: false,
            online: Some(true),
            note: None,
        }
    }

    /// 没读到电量，但想说明原因（休眠、超时、固件拒绝……）。
    pub fn unread(note: impl Into<String>) -> Self {
        Reading {
            percent: None,
            charging: false,
            online: Some(false),
            note: Some(note.into()),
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
    ///
    /// 插件自己挑要用的那几个（通常按 `usage_page` / `usage` 筛）。
    pub collections: &'a [HidCollection],
    /// 界面名字，来自设备的产品字符串。
    pub name: String,
    /// 用户为该插件保存的设置（目前尚未有插件使用）。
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
    /// 持久化用的键名。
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
///
/// 实现顺序：`id` / `kind` 决定身份，`matches` 决定认领，`poll` 干活。
pub trait BatteryPlugin: Sync {
    // ---- 身份（必须有） ----

    /// 插件短标识。要求全局唯一，只用小写字母、数字和连字符。
    ///
    /// 同时是本地配置里的持久化键，**改名会导致用户已有的显示开关失效**。
    fn id(&self) -> &'static str;

    /// 设备找不到时使用的兜底显示名。
    fn display_name(&self) -> &'static str;

    /// 设备类别，决定图标与排序。
    fn kind(&self) -> Kind;

    // ---- 认领（必须有） ----

    /// 该插件认领哪些集合。
    ///
    /// 参数只包含**同一 VID/PID 下**的集合（调用方已经按 VID/PID 分好组）。
    /// 必须同时校验 `usage_page` 与 `usage`：同一个接收器往往暴露 5~8 个集合，
    /// 只比对 VID/PID 会认领到无法收发厂商命令的那几个。
    fn matches(&self, collections: &[HidCollection]) -> bool;

    // ---- 查询（必须有） ----

    /// 只读查询一次电量。
    ///
    /// * 读到 → `Some(Reading::new(..))`
    /// * 没读到 → `Some(Reading::unread("原因"))` 或直接 `None`
    ///
    /// 返回 `None` 表示「这台设备这次完全没有响应」，界面会保留上一次的读数。
    fn poll(&self, probe: &Probe<'_>) -> Option<Reading>;

    // ---- 可选覆盖 ----

    /// 连接方式，仅用于提示文本。默认按 2.4G 接收器处理。
    fn link(&self, _collections: &[HidCollection]) -> Link {
        Link::Receiver24G
    }

    /// 充电状态的替代来源。
    ///
    /// 协议里**没有充电位**的设备（例如 weisheng 家族的键盘）在这里按连接方式推断。
    /// 返回值优先于 `Reading::charging`：`Some(x)` 就覆盖，`None` 表示不干预。
    fn charging(&self, _collections: &[HidCollection]) -> Option<bool> {
        None
    }

    /// 插件自己的设置项（留空表示没有设置）。
    fn options(&self) -> &'static [PluginOption] {
        &[]
    }

    /// 调试用：返回一次原始应答帧，供 `--raw` 命令打印。
    ///
    /// 不实现也不影响功能，但排错时非常有用 —— 建议所有插件都实现。
    fn debug_raw(&self, _probe: &Probe<'_>) -> Option<Vec<u8>> {
        None
    }
}

/// 一次轮询得到的一台设备状态（`devices::poll_all` 的产物）。
pub struct DeviceState {
    pub plugin_id: String,
    pub name: String,
    pub kind: Kind,
    pub link: Link,
    pub reading: Option<Reading>,
}

impl DeviceState {
    /// 界面显示用的百分比（本次读到的值）。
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
