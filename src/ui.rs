//! 右键菜单：所有设置都在这里，没有单独的设置窗口。
//!
//! ```text
//! 🖱 鼠标：100%   · 2.4G 接收器      ← 点一下 = 显示 / 隐藏这台设备
//! ⌨ 键盘：70%
//! ────────────
//! 显示位置 ▸     右下角 / 最左端 / 居中
//! 刷新间隔 ▸     关闭 / 5 分钟 / … / 2 小时
//! ────────────
//! 立即刷新
//! 开机自动启动
//! ────────────
//! 退出
//! ```
//!
//! 设备那一行本身就是勾选项：勾上=显示，取消=不显示，不再单开一个子菜单。

use windows_sys::Win32::Foundation::{HWND, POINT};
use windows_sys::Win32::UI::WindowsAndMessaging::{
    AppendMenuW, CreatePopupMenu, CreateWindowExW, DestroyMenu, DestroyWindow, GetCursorPos,
    PostMessageW, SetForegroundWindow, TrackPopupMenu, MF_CHECKED, MF_GRAYED, MF_POPUP,
    MF_SEPARATOR, MF_STRING, TPM_BOTTOMALIGN, TPM_NONOTIFY, TPM_RETURNCMD, TPM_RIGHTBUTTON,
    WM_NULL, WS_EX_TOOLWINDOW, WS_POPUP,
};

use crate::plugin::DeviceState;
use crate::settings;
use crate::store::{CachedDevice, Store};
use crate::widget::Anchor;

// ---- 菜单命令号 -----------------------------------------------------------

const ID_REFRESH: usize = 100;
const ID_AUTOSTART: usize = 101;
const ID_EXIT: usize = 190;

const ID_ANCHOR_FIRST: usize = 200;
const ID_INTERVAL_FIRST: usize = 300;
const ID_DEVICE_FIRST: usize = 500;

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
    ToggleDevice(usize),
    Exit,
}

fn kind_glyph(d: &DeviceState) -> &'static str {
    match d.kind {
        crate::plugin::Kind::Mouse => "🖱",
        crate::plugin::Kind::Keyboard => "⌨",
        crate::plugin::Kind::Gamepad => "🎮",
        crate::plugin::Kind::Headset => "🎧",
        crate::plugin::Kind::Other => "•",
    }
}

fn status_line(d: &DeviceState) -> String {
    let mut text = format!("{} {}：", kind_glyph(d), d.name);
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
        CreateWindowExW(
            WS_EX_TOOLWINDOW,
            wide("STATIC").as_ptr(),
            std::ptr::null(),
            WS_POPUP,
            0,
            0,
            0,
            0,
            null,
            null,
            null,
            std::ptr::null(),
        )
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
        items.push(crate::widget::Item {
            kind: d.kind,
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
    let mut any = false;
    for (i, d) in model.cached.iter().enumerate() {
        // 找到本次读到的同款设备，拿它的实时状态做提示
        let live = model.devices.iter().find(|s| s.name == d.name);
        let on = store.device(&d.key).map(|x| x.shown).unwrap_or(true);
        let text = match live {
            Some(s) => status_line(s),
            None => {
                let pct = d
                    .percent
                    .map(|p| format!("{}%", p))
                    .unwrap_or_else(|| "--".into());
                format!("{} {}：{}  [未连接]", kind_of(d), d.name, pct)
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
        c if c >= ID_DEVICE_FIRST => Action::ToggleDevice(c - ID_DEVICE_FIRST),
        _ => Action::None,
    }
}

fn kind_of(d: &CachedDevice) -> &'static str {
    match d.kind {
        crate::plugin::Kind::Mouse => "🖱",
        crate::plugin::Kind::Keyboard => "⌨",
        crate::plugin::Kind::Gamepad => "🎮",
        crate::plugin::Kind::Headset => "🎧",
        crate::plugin::Kind::Other => "•",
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

pub fn autostart_enabled() -> bool {
    settings::autostart_enabled()
}
