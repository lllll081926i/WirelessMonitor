//! 右键菜单：所有设置都在这里，没有单独的设置窗口。
//!
//! ```text
//! 鼠标 2.4G Wireless Receiver：85% · 2.4G 接收器    ← 当前接入的排最前
//! 键盘 VGN S99 2.4G Dongle：73% · 2.4G 接收器
//! 手柄 Xbox Wireless Controller：-- [未连接]        ← 已断开的沉到后面
//! ----------------------------------
//! 显示位置 ▸     右下角 / 最左端 / 居中
//! 刷新间隔 ▸     关闭 / 5 分钟 / … / 2 小时
//! 显示数量 ▸     1~5 台 / 全部
//! 电量样式 ▸     文字条 / 圆环 / 点阵刻度
//! 设备图标 ▸     每台设备：自动 / 鼠标 / 键盘 / 手柄 / 头戴耳机 / 入耳式 / 耳麦 / 音箱 / 蓝牙 / 其它
//! ----------------------------------
//! 立即刷新
//! 开机自动启动
//! ----------------------------------
//! 退出
//! ```
//!
//! 设备只有**一份**列表（不再上下重复），设备那一行本身就是勾选项：
//! 勾上=显示，取消=不显示。当前接入的排最前，已断开的沉到后面。

use windows_sys::Win32::Foundation::{HWND, POINT};
use windows_sys::Win32::UI::WindowsAndMessaging::{
    AppendMenuW, CreatePopupMenu, CreateWindowExW, DestroyMenu, DestroyWindow, GetCursorPos,
    PostMessageW, SetForegroundWindow,
    TrackPopupMenu, MF_CHECKED, MF_GRAYED, MF_POPUP, MF_SEPARATOR, MF_STRING, TPM_BOTTOMALIGN,
    TPM_NONOTIFY, TPM_RETURNCMD, TPM_RIGHTBUTTON, WM_NULL, WS_EX_TOOLWINDOW, WS_POPUP,
};

use crate::plugin::{DeviceState, Form};
use crate::settings;
use crate::store::{CachedDevice, Store};
use crate::widget::{Anchor, GaugeStyle};

// ---- 菜单命令号 -----------------------------------------------------------

const ID_REFRESH: usize = 100;
const ID_AUTOSTART: usize = 101;
const ID_EXIT: usize = 190;

const ID_ANCHOR_FIRST: usize = 200;
const ID_INTERVAL_FIRST: usize = 300;
const ID_DEVICE_FIRST: usize = 500;
/// 「显示数量」命令号。
const ID_SHOWN_FIRST: usize = 620;
/// 「电量样式」命令号。
const ID_GAUGE_FIRST: usize = 700;
/// 图标选择：每台设备占 16 个命令号（0 = 自动，1..=9 = Form::ALL）。
const ID_ICON_FIRST: usize = 1000;
const ICON_STRIDE: usize = 16;

/// 刷新间隔候选（分钟）。0 = 不轮询。
pub const INTERVALS: [(u32, &str); 7] = [
    (0, "关闭轮询（只在设备变化时刷新）"),
    (5, "每 5 分钟"),
    (10, "每 10 分钟"),
    (15, "每 15 分钟"),
    (30, "每 30 分钟"),
    (60, "每 1 小时"),
    (120, "每 2 小时"),
];

/// 最多同时显示几台设备。任务栏空间有限，超过 5 台会挤不下。
pub const MAX_SHOWN_LIMIT: u32 = 5;

/// 「显示数量」候选。
pub const SHOWN_COUNTS: [(u32, &str); 6] = [
    (1, "只显示 1 台"),
    (2, "最多 2 台"),
    (3, "最多 3 台"),
    (4, "最多 4 台"),
    (5, "最多 5 台（上限）"),
    (0, "全部显示"),
];

fn wide(s: &str) -> Vec<u16> {
    use std::os::windows::ffi::OsStrExt;
    std::ffi::OsStr::new(s)
        .encode_wide()
        .chain(std::iter::once(0))
        .collect()
}

/// 菜单需要的数据。
pub struct MenuModel<'a> {
    pub devices: &'a [DeviceState],
    pub cached: &'a [CachedDevice],
    pub anchor: Anchor,
    pub interval: u32,
    pub max_shown: u32,
    /// 当前电量视觉方案。
    pub gauge: GaugeStyle,
    pub autostart: bool,
}

/// 一次菜单选择的结果。
#[derive(Debug)]
pub enum Action {
    None,
    Refresh,
    ToggleAutostart,
    SetAnchor(Anchor),
    SetInterval(u32),
    /// 设置任务栏最多同时显示几台设备（0 = 全部）。
    SetMaxShown(u32),
    /// 切换电量视觉方案。
    SetGauge(GaugeStyle),
    ToggleDevice(usize),
    /// 给第 i 台设备指定图标；`None` = 恢复自动判断。
    SetIcon(usize, Option<Form>),
    Exit,
}

/// 一台设备在菜单里的单行文本（`图标 名字：电量`），轮询与自检共用。
pub fn status_line(d: &DeviceState, icon: Option<Form>) -> String {
    // 和任务栏用同一套形状判断：音箱、入耳式在菜单里也能看出来
    let form = icon.unwrap_or_else(|| crate::plugin::form_of(d.kind, &d.name, d.link));
    let mut text = format!("{} {}：", form.symbol(), d.name);
    match d.percent() {
        Some(p) => text.push_str(&format!("{}%", p)),
        None => text.push_str("未读取"),
    }
    if d.charging() {
        text.push_str("  充电中");
    }
    if d.offline() {
        text.push_str("  [休眠]");
    }
    text.push_str(&format!("  ·  {}", d.link.label()));
    text
}

/// 打开菜单。`anchor_rect` 是挂件在屏幕上的位置（只取上沿），菜单向上弹出。
///
/// 用户勾选/取消设备时**立即**改 `store` + 重画挂件（不等菜单关闭）。
/// 这里只动 `Store` 与全局挂件，不去拿 `App` 的引用，
/// 避免与调用方的 `&mut App` 形成别名（release + LTO 下会真的丢写入）。
pub fn show_menu(
    model: &MenuModel<'_>,
    anchor_rect: Option<(i32, i32)>,
    store: &mut Store,
) -> Action {
    let null = std::ptr::null_mut();
    let parent = unsafe {
        CreateWindowExW(WS_EX_TOOLWINDOW, wide("STATIC").as_ptr(), std::ptr::null(), WS_POPUP,
            0, 0, 0, 0, null, null, null, std::ptr::null())
    };
    if parent.is_null() {
        return Action::None;
    }
    let mut anchor = model.anchor;
    let mut interval = model.interval;

    let action = loop {
        let action = unsafe { show_once(parent, model, anchor, interval, store, anchor_rect) };
        match action {
            Action::SetAnchor(a) => {
                anchor = a;
                crate::widget::set_anchor(a);
                continue;
            }
            Action::SetInterval(m) => {
                interval = m;
                continue;
            }
            Action::SetIcon(i, icon) => {
                if let Some(d) = model.cached.get(i) {
                    let key = d.key.clone();
                    for entry in store.devices.iter_mut() {
                        if entry.key == key {
                            entry.icon = icon;
                        }
                    }
                    push_to_widget(model, store);
                }
                continue;
            }
            Action::ToggleDevice(i) => {
                if let Some(d) = model.cached.get(i) {
                    let key = d.key.clone();
                    let on = !store.device(&key).map(|x| x.shown).unwrap_or(true);
                    for entry in store.devices.iter_mut() {
                        if entry.key == key {
                            entry.shown = on;
                        }
                    }
                    push_to_widget(model, store);
                }
                continue;
            }
            other => break other,
        }
    };
    unsafe { DestroyWindow(parent) };
    action
}

/// 按 `store` 里的「显示」开关，把当前应该显示的设备推给任务栏挂件。
fn push_to_widget(model: &MenuModel<'_>, store: &Store) {
    let mut items: Vec<crate::widget::Item> = Vec::new();
    let mut tip = String::new();
    for d in model.cached.iter() {
        let shown = store.device(&d.key).map(|x| x.shown).unwrap_or(true);
        if !shown {
            continue;
        }
        // 本次读到就用实时值，否则用缓存里的上次读数
        let live = model.devices.iter().find(|s| s.name == d.name);
        let percent = live.and_then(|s| s.percent()).or(d.percent);
        let charging = live.map(|s| s.charging()).unwrap_or(d.charging);
        let offline = live.map(|s| s.offline()).unwrap_or(true);
        let link = live.map(|s| s.link).unwrap_or(crate::plugin::Link::Receiver24G);
        let icon = store.device(&d.key).and_then(|x| x.icon);
        items.push(crate::widget::Item {
            kind: d.kind,
            form: icon.unwrap_or_else(|| crate::plugin::form_of(d.kind, &d.name, link)),
            percent,
            charging,
            dim: false,
            low: !charging && percent.map(|p| p <= 15).unwrap_or(false),
        });
        if !tip.is_empty() {
            tip.push('\n');
        }
        tip.push_str(&d.name);
        tip.push('：');
        match percent {
            Some(p) => tip.push_str(&format!("{}%", p)),
            None => tip.push_str("未读到"),
        }
        if charging {
            tip.push_str("，充电中");
        }
        if offline {
            tip.push_str("，休眠或离线（显示上次读数）");
        }
    }
    if items.is_empty() {
        tip = "未选择要显示的设备".to_string();
    }
    crate::widget::set_items(items, tip);
}

unsafe fn show_once(
    parent: HWND,
    model: &MenuModel<'_>,
    anchor: Anchor,
    interval: u32,
    store: &Store,
    anchor_rect: Option<(i32, i32)>,
) -> Action {
    let root = CreatePopupMenu();
    if root.is_null() {
        return Action::None;
    }

    // ---- 设备列表：每一行本身就是「显示 / 隐藏」开关 ----
    //
    // 只有一份列表，不分顶部/底部：
    // * 当前接入的设备排在最前（插上就顶到前面，拔掉就沉到后面）；
    // * 已断开过的历史设备排在后面，带 `[未连接]` 标记。
    //
    // 顺序由 `Store::ordered_devices` 保证（先 online、再类别、再最近使用），
    // 下标的 i 与 `model.cached` 一一对应，勾选/换图标不会错位。
    let mut any = false;
    for (i, d) in model.cached.iter().enumerate() {
        // 本次读到的就用实时状态，否则用缓存里的上次读数
        let live = model.devices.iter().find(|s| s.name == d.name);
        let on = store.device(&d.key).map(|x| x.shown).unwrap_or(true);
        let icon = store.device(&d.key).and_then(|x| x.icon);
        let text = match live {
            Some(s) if !s.offline() => status_line(s, icon),
            // 在线但休眠/读不到：仍然显示，标记休眠
            Some(s) => format!("{}  [休眠]", status_line(s, icon)),
            None => {
                let pct = d
                    .percent
                    .map(|p| format!("{}%", p))
                    .unwrap_or_else(|| "--".into());
                let form = icon.unwrap_or_else(|| {
                    crate::plugin::form_of(d.kind, &d.name, crate::plugin::Link::Receiver24G)
                });
                format!("{} {}：{}  [未连接]", form.symbol(), d.name, pct)
            }
        };
        let line = wide(&text);
        let flags = MF_STRING | if on { MF_CHECKED } else { 0 };
        AppendMenuW(root, flags, ID_DEVICE_FIRST + i, line.as_ptr());
        any = true;
    }
    if !any {
        let s = wide("未找到设备（确认接收器已插好、设备已开机）");
        AppendMenuW(root, MF_STRING | MF_GRAYED, 0, s.as_ptr());
    }

    AppendMenuW(root, MF_SEPARATOR, 0, std::ptr::null());

    // ---- 设备图标：每台设备一个子菜单（自动 / 9 种形状）----
    let icons = CreatePopupMenu();
    if model.cached.is_empty() {
        let text = wide("未找到设备");
        AppendMenuW(icons, MF_STRING | MF_GRAYED, 0, text.as_ptr());
    }
    for (i, d) in model.cached.iter().enumerate() {
        let current = store.device(&d.key).and_then(|x| x.icon);
        let sub = CreatePopupMenu();
        let auto = wide("自动（按设备名判断）");
        let flags = MF_STRING | if current.is_none() { MF_CHECKED } else { 0 };
        AppendMenuW(sub, flags, ID_ICON_FIRST + i * ICON_STRIDE, auto.as_ptr());
        for (j, form) in Form::ALL.iter().enumerate() {
            let text = wide(form.label());
            let flags = MF_STRING | if current == Some(*form) { MF_CHECKED } else { 0 };
            AppendMenuW(
                sub,
                flags,
                ID_ICON_FIRST + i * ICON_STRIDE + j + 1,
                text.as_ptr(),
            );
        }
        let form = current.unwrap_or_else(|| {
            crate::plugin::form_of(d.kind, &d.name, crate::plugin::Link::Receiver24G)
        });
        let title = wide(&format!("{} {}", form.symbol(), shorten(&d.name, 22)));
        AppendMenuW(icons, MF_POPUP, sub as usize, title.as_ptr());
    }
    let text = wide("设备图标");
    AppendMenuW(root, MF_POPUP, icons as usize, text.as_ptr());

    // ---- 显示位置 ----
    let pos = CreatePopupMenu();
    for (i, a) in Anchor::ALL.iter().enumerate() {
        let text = wide(a.label());
        let flags = MF_STRING | if *a == anchor { MF_CHECKED } else { 0 };
        AppendMenuW(pos, flags, ID_ANCHOR_FIRST + i, text.as_ptr());
    }
    let text = wide("显示位置");
    AppendMenuW(root, MF_POPUP, pos as usize, text.as_ptr());

    // ---- 刷新间隔 ----
    let refresh = CreatePopupMenu();
    for (i, (minutes, label)) in INTERVALS.iter().enumerate() {
        let text = wide(label);
        let flags = MF_STRING | if *minutes == interval { MF_CHECKED } else { 0 };
        AppendMenuW(refresh, flags, ID_INTERVAL_FIRST + i, text.as_ptr());
    }
    let text = wide("刷新间隔");
    AppendMenuW(root, MF_POPUP, refresh as usize, text.as_ptr());

    // ---- 显示数量 ----
    let count = CreatePopupMenu();
    for (i, (n, label)) in SHOWN_COUNTS.iter().enumerate() {
        let text = wide(label);
        let flags = MF_STRING | if *n == model.max_shown { MF_CHECKED } else { 0 };
        AppendMenuW(count, flags, ID_SHOWN_FIRST + i, text.as_ptr());
    }
    let text = wide(&format!("显示数量（当前 {}）", shown_label(model.max_shown)));
    AppendMenuW(root, MF_POPUP, count as usize, text.as_ptr());

    // ---- 电量样式 ----
    let gauge = CreatePopupMenu();
    for (i, g) in GaugeStyle::ALL.iter().enumerate() {
        let text = wide(g.label());
        let flags = MF_STRING | if *g == model.gauge { MF_CHECKED } else { 0 };
        AppendMenuW(gauge, flags, ID_GAUGE_FIRST + i, text.as_ptr());
    }
    let text = wide("电量样式");
    AppendMenuW(root, MF_POPUP, gauge as usize, text.as_ptr());

    AppendMenuW(root, MF_SEPARATOR, 0, std::ptr::null());

    let text = wide("立即刷新");
    AppendMenuW(root, MF_STRING, ID_REFRESH, text.as_ptr());
    let text = wide("开机自动启动");
    let flags = MF_STRING | if model.autostart { MF_CHECKED } else { 0 };
    AppendMenuW(root, flags, ID_AUTOSTART, text.as_ptr());

    AppendMenuW(root, MF_SEPARATOR, 0, std::ptr::null());
    let text = wide("退出");
    AppendMenuW(root, MF_STRING, ID_EXIT, text.as_ptr());

    // ---- 弹出：从挂件上沿向上展开 ----
    let mut pt = POINT { x: 0, y: 0 };
    GetCursorPos(&mut pt);
    let mut flags = TPM_RETURNCMD | TPM_NONOTIFY | TPM_RIGHTBUTTON;
    if let Some((x, y)) = anchor_rect {
        pt.x = x;
        pt.y = y - 4;
        flags |= TPM_BOTTOMALIGN;
    }
    SetForegroundWindow(parent);
    let cmd = TrackPopupMenu(root, flags, pt.x, pt.y, 0, parent, std::ptr::null()) as usize;
    PostMessageW(parent, WM_NULL, 0, 0);

    DestroyMenu(root);

    match cmd {
        0 => Action::None,
        ID_REFRESH => Action::Refresh,
        ID_AUTOSTART => Action::ToggleAutostart,
        ID_EXIT => Action::Exit,
        c if (ID_ANCHOR_FIRST..ID_ANCHOR_FIRST + Anchor::ALL.len()).contains(&c) => {
            Action::SetAnchor(Anchor::ALL[c - ID_ANCHOR_FIRST])
        }
        c if (ID_INTERVAL_FIRST..ID_INTERVAL_FIRST + INTERVALS.len()).contains(&c) => {
            Action::SetInterval(INTERVALS[c - ID_INTERVAL_FIRST].0)
        }
        c if (ID_SHOWN_FIRST..ID_SHOWN_FIRST + SHOWN_COUNTS.len()).contains(&c) => {
            Action::SetMaxShown(SHOWN_COUNTS[c - ID_SHOWN_FIRST].0)
        }
        c if (ID_GAUGE_FIRST..ID_GAUGE_FIRST + GaugeStyle::ALL.len()).contains(&c) => {
            Action::SetGauge(GaugeStyle::ALL[c - ID_GAUGE_FIRST])
        }
        c if c >= ID_ICON_FIRST => {
            let idx = c - ID_ICON_FIRST;
            let slot = idx % ICON_STRIDE;
            let icon = if slot == 0 {
                None
            } else {
                Form::from_code((slot - 1) as u8)
            };
            Action::SetIcon(idx / ICON_STRIDE, icon)
        }
        c if (ID_DEVICE_FIRST..ID_ICON_FIRST).contains(&c) => {
            Action::ToggleDevice(c - ID_DEVICE_FIRST)
        }
        _ => Action::None,
    }
}

/// 菜单里设备名太长会把子菜单撑得很宽，截断到 n 个字符。
fn shorten(name: &str, n: usize) -> String {
    let mut chars = name.chars();
    let head: String = chars.by_ref().take(n).collect();
    if chars.next().is_some() {
        format!("{}…", head)
    } else {
        head
    }
}

// ---------------------------------------------------------------------------
// 仅「开机自动启动」必须写注册表
// ---------------------------------------------------------------------------

pub fn load_interval(store: &Store) -> u32 {
    if INTERVALS.iter().any(|(m, _)| *m == store.interval) {
        store.interval
    } else {
        15
    }
}

pub fn load_anchor(store: &Store) -> Anchor {
    Anchor::from_u32(store.anchor)
}

/// 把配置里的「电量样式」规范成有效值。
///
/// 超出 0..=2 的旧配置或手改值一律回到文字条，避免画出不存在的样式。
pub fn load_gauge(store: &Store) -> GaugeStyle {
    GaugeStyle::from_u32(store.gauge)
}

/// 把配置里的「显示数量」规范成有效值。
///
/// 0 = 全部显示；超过上限一律按上限算，避免旧配置或手改文件把任务栏撑爆。
pub fn load_max_shown(store: &Store) -> u32 {
    if store.max_shown == 0 {
        0
    } else {
        store.max_shown.min(MAX_SHOWN_LIMIT)
    }
}

/// 「显示数量」的简短中文描述（用于菜单项标题）。
pub fn shown_label(n: u32) -> &'static str {
    match n {
        1 => "1 台",
        2 => "2 台",
        3 => "3 台",
        4 => "4 台",
        5 => "5 台",
        _ => "全部",
    }
}

pub fn autostart_enabled() -> bool {
    settings::autostart_enabled()
}
