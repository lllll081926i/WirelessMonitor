//! 回退托盘图标 + 低电量系统通知（修复 HICON 误销毁 Bug）+ 极简 3 项右键菜单。

use windows_sys::Win32::Foundation::{HWND, POINT};
use windows_sys::Win32::Graphics::Gdi::{
    CreateBitmap, CreateCompatibleDC, CreateDIBSection, CreateFontW, DeleteDC, DeleteObject, PatBlt,
    SelectObject, TextOutW, BITMAPINFO, BITMAPINFOHEADER, BI_RGB, BLACKNESS, DIB_RGB_COLORS,
};
use windows_sys::Win32::System::LibraryLoader::GetModuleHandleW;
use windows_sys::Win32::UI::HiDpi::GetSystemMetricsForDpi;
use windows_sys::Win32::UI::Shell::{
    Shell_NotifyIconW, NIF_ICON, NIF_INFO, NIF_MESSAGE, NIF_SHOWTIP, NIF_TIP, NIIF_WARNING, NIM_ADD,
    NIM_DELETE, NIM_MODIFY, NIM_SETVERSION, NOTIFYICONDATAW, NOTIFYICON_VERSION_4,
};
use windows_sys::Win32::UI::WindowsAndMessaging::{
    AppendMenuW, CreateIconIndirect, CreatePopupMenu, CreateWindowExW, DestroyIcon, DestroyMenu,
    DestroyWindow, GetCursorPos, LoadIconW, PostMessageW, SetForegroundWindow, TrackPopupMenu,
    HICON, ICONINFO, MF_SEPARATOR, MF_STRING, SM_CXSMICON, TPM_BOTTOMALIGN, TPM_NONOTIFY,
    TPM_RETURNCMD, TPM_RIGHTBUTTON, WM_NULL, WS_EX_TOOLWINDOW, WS_POPUP,
};

use crate::render::{Palette, Rgb};
use crate::sys::wide;
use crate::widget;

/// 极简右键菜单动作（仅保留最核心 3 项）。
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum QuickAction {
    None,
    OpenSettings,
    Refresh,
    Exit,
}

const ID_OPEN_SETTINGS: usize = 10;
const ID_REFRESH: usize = 20;
const ID_EXIT: usize = 30;

/// 弹出极简右键快捷菜单：打开设置 / 立即刷新 / 退出。
pub fn show_quick_menu(anchor_rect: Option<(i32, i32)>) -> QuickAction {
    unsafe {
        let null = std::ptr::null_mut();
        let parent = CreateWindowExW(
            WS_EX_TOOLWINDOW,
            wide("STATIC").as_ptr(),
            std::ptr::null(),
            WS_POPUP,
            0, 0, 0, 0,
            null, null, null, std::ptr::null(),
        );
        if parent.is_null() {
            return QuickAction::None;
        }
        let menu = CreatePopupMenu();
        if menu.is_null() {
            DestroyWindow(parent);
            return QuickAction::None;
        }
        AppendMenuW(menu, MF_STRING, ID_OPEN_SETTINGS, wide("打开设置中心...").as_ptr());
        AppendMenuW(menu, MF_STRING, ID_REFRESH, wide("立即刷新").as_ptr());
        AppendMenuW(menu, MF_SEPARATOR, 0, std::ptr::null());
        AppendMenuW(menu, MF_STRING, ID_EXIT, wide("退出").as_ptr());

        let mut pt = POINT { x: 0, y: 0 };
        GetCursorPos(&mut pt);
        let mut flags = TPM_RETURNCMD | TPM_NONOTIFY | TPM_RIGHTBUTTON;
        if let Some((x, y)) = anchor_rect {
            pt.x = x;
            pt.y = y - 4;
            flags |= TPM_BOTTOMALIGN;
        }
        SetForegroundWindow(parent);
        let cmd = TrackPopupMenu(menu, flags, pt.x, pt.y, 0, parent, std::ptr::null()) as usize;
        PostMessageW(parent, WM_NULL, 0, 0);
        DestroyMenu(menu);
        DestroyWindow(parent);

        match cmd {
            ID_OPEN_SETTINGS => QuickAction::OpenSettings,
            ID_REFRESH => QuickAction::Refresh,
            ID_EXIT => QuickAction::Exit,
            _ => QuickAction::None,
        }
    }
}

fn copy_wide(dst: &mut [u16], s: &str) {
    dst.fill(0);
    let cap = dst.len().saturating_sub(1);
    for (slot, ch) in dst.iter_mut().take(cap).zip(s.encode_utf16()) {
        *slot = ch;
    }
}

#[allow(clippy::manual_dangling_ptr)]
fn app_icon() -> HICON {
    unsafe {
        let hinst = GetModuleHandleW(std::ptr::null());
        let icon = LoadIconW(hinst, 1u16 as *const u16);
        if !icon.is_null() {
            icon
        } else {
            LoadIconW(std::ptr::null_mut(), 32512u16 as *const u16)
        }
    }
}

fn render_tray_icon(text: &str, pct: i32, text_c: Rgb, bar_c: Rgb, dim: bool, light: bool) -> HICON {
    unsafe {
        let s = GetSystemMetricsForDpi(SM_CXSMICON, widget::taskbar_dpi()).max(16);
        let bar_h = (s / 8).max(2);
        let text_h = s - bar_h - 1;
        let dc = CreateCompatibleDC(std::ptr::null_mut());
        let mut bi: BITMAPINFO = std::mem::zeroed();
        bi.bmiHeader = BITMAPINFOHEADER {
            biSize: std::mem::size_of::<BITMAPINFOHEADER>() as u32,
            biPlanes: 1,
            biBitCount: 32,
            biCompression: BI_RGB,
            ..std::mem::zeroed()
        };
        let (w, h) = (s * 3, s * 2);
        bi.bmiHeader.biWidth = w;
        bi.bmiHeader.biHeight = -h;
        let mut bits: *mut core::ffi::c_void = std::ptr::null_mut();
        let scratch = CreateDIBSection(dc, &bi, DIB_RGB_COLORS, &mut bits, std::ptr::null_mut(), 0);
        let old_b = SelectObject(dc, scratch);
        let tw: Vec<u16> = text.encode_utf16().collect();
        let face = wide("Segoe UI");
        let (mut bx0, mut by0, mut bx1, mut by1) = (0, 0, -1, -1);
        let mut fh = text_h + 4;
        while fh >= 6 {
            let f = CreateFontW(-fh, 0, 0, 0, 700, 0, 0, 0, 1, 0, 0, 5, 0, face.as_ptr());
            let old_f = SelectObject(dc, f);
            std::ptr::write_bytes(bits as *mut u8, 0, (w * h * 4) as usize);
            TextOutW(dc, 2, 0, tw.as_ptr(), tw.len() as i32);
            SelectObject(dc, old_f);
            DeleteObject(f);
            let px = std::slice::from_raw_parts(bits as *const u32, (w * h) as usize);
            bx0 = w; by0 = h; bx1 = -1; by1 = -1;
            for y in 0..h {
                for x in 0..w {
                    if px[(y * w + x) as usize] & 0xFF != 0 {
                        bx0 = bx0.min(x); bx1 = bx1.max(x);
                        by0 = by0.min(y); by1 = by1.max(y);
                    }
                }
            }
            if bx1 < 0 || (bx1 - bx0 < s && by1 - by0 < text_h) {
                break;
            }
            fh -= 1;
        }

        bi.bmiHeader.biWidth = s;
        bi.bmiHeader.biHeight = -s;
        let mut ibits: *mut core::ffi::c_void = std::ptr::null_mut();
        let color = CreateDIBSection(dc, &bi, DIB_RGB_COLORS, &mut ibits, std::ptr::null_mut(), 0);
        let ip = ibits as *mut u32;
        std::ptr::write_bytes(ip as *mut u8, 0, (s * s * 4) as usize);
        let ascale = if dim { 150 } else { 255 };
        let put = |x: i32, y: i32, c: Rgb, a: i32| {
            if x >= 0 && y >= 0 && x < s && y < s && a > 0 {
                let a = (a * ascale / 255).min(255) as u32;
                *ip.offset((y * s + x) as isize) =
                    (a << 24) | ((c.0 as u32) << 16) | ((c.1 as u32) << 8) | c.2 as u32;
            }
        };
        if bx1 >= 0 {
            let sp = std::slice::from_raw_parts(bits as *const u32, (w * h) as usize);
            let (gw, gh) = (bx1 - bx0 + 1, by1 - by0 + 1);
            let (ox, oy) = ((s - gw) / 2, (text_h - gh) / 2);
            for y in 0..gh {
                for x in 0..gw {
                    put(ox + x, oy + y, text_c, (sp[((by0 + y) * w + bx0 + x) as usize] & 0xFF) as i32);
                }
            }
        }
        let fill = if pct < 0 { 0 } else { ((pct * s + 50) / 100).max(i32::from(pct > 0)) };
        let track = if light { Rgb(0, 0, 0) } else { Rgb(255, 255, 255) };
        for y in (s - bar_h)..s {
            for x in 0..s {
                if x < fill { put(x, y, bar_c, 255); } else { put(x, y, track, 65); }
            }
        }
        SelectObject(dc, old_b);
        DeleteObject(scratch);
        DeleteDC(dc);

        let mask = CreateBitmap(s, s, 1, 1, std::ptr::null());
        let mdc = CreateCompatibleDC(std::ptr::null_mut());
        let om = SelectObject(mdc, mask);
        PatBlt(mdc, 0, 0, s, s, BLACKNESS);
        SelectObject(mdc, om);
        DeleteDC(mdc);
        let ii = ICONINFO { fIcon: 1, xHotspot: 0, yHotspot: 0, hbmMask: mask, hbmColor: color };
        let icon = CreateIconIndirect(&ii);
        DeleteObject(mask);
        DeleteObject(color);
        icon
    }
}

struct Slot {
    uid: u32,
    icon: HICON,
    sig: String,
}

pub struct Tray {
    hwnd: HWND,
    cb_msg: u32,
    light: bool,
    slots: Vec<Slot>,
}

impl Tray {
    pub fn new(hwnd: HWND, cb_msg: u32, light: bool) -> Self {
        Self { hwnd, cb_msg, light, slots: Vec::new() }
    }

    pub fn set_theme(&mut self, light: bool) {
        self.light = light;
        for s in &mut self.slots {
            s.sig.clear();
        }
    }

    fn call(&self, msg: u32, uid: u32, icon: HICON, tip: &str) {
        unsafe {
            let mut nid: NOTIFYICONDATAW = std::mem::zeroed();
            nid.cbSize = std::mem::size_of::<NOTIFYICONDATAW>() as u32;
            nid.hWnd = self.hwnd;
            nid.uID = uid;
            nid.uFlags = NIF_MESSAGE | NIF_ICON | NIF_TIP | NIF_SHOWTIP;
            nid.uCallbackMessage = self.cb_msg;
            nid.hIcon = icon;
            copy_wide(&mut nid.szTip, tip);
            Shell_NotifyIconW(msg, &nid);
            if msg == NIM_ADD {
                nid.Anonymous.uVersion = NOTIFYICON_VERSION_4;
                Shell_NotifyIconW(NIM_SETVERSION, &nid);
            }
        }
    }

    /// 弹一条低电量通知（使用共享资源图标 `LoadIconW`，绝不对共享句柄调用 `DestroyIcon`）。
    pub fn notify(&self, title: &str, body: &str) {
        unsafe {
            const BUBBLE_ID: u32 = 0xFFFF_0001;
            let mut nid: NOTIFYICONDATAW = std::mem::zeroed();
            nid.cbSize = std::mem::size_of::<NOTIFYICONDATAW>() as u32;
            nid.hWnd = self.hwnd;
            nid.uID = BUBBLE_ID;
            nid.uFlags = NIF_ICON | NIF_MESSAGE | NIF_TIP;
            nid.uCallbackMessage = self.cb_msg;
            nid.hIcon = app_icon();
            Shell_NotifyIconW(NIM_ADD, &nid);
            nid.Anonymous.uVersion = NOTIFYICON_VERSION_4;
            Shell_NotifyIconW(NIM_SETVERSION, &nid);

            nid.uFlags = NIF_INFO;
            nid.dwInfoFlags = NIIF_WARNING;
            copy_wide(&mut nid.szInfoTitle, title);
            copy_wide(&mut nid.szInfo, body);
            Shell_NotifyIconW(NIM_MODIFY, &nid);
            Shell_NotifyIconW(NIM_DELETE, &nid);
        }
    }

    #[allow(clippy::type_complexity)]
    pub fn update(&mut self, entries: &[(u32, String, Option<u8>, bool, bool, bool)]) {
        let pal = Palette::for_theme(self.light);
        for (uid, tip, percent, charging, low, dim) in entries {
            let pct = percent.map(|p| p as i32).unwrap_or(-1);
            let sig = format!("{pct}:{charging}:{low}:{dim}:{}", self.light);
            let bar_c = pal.state_color(*charging, *low);
            let text_c = if *charging {
                pal.charge
            } else if *low {
                pal.low
            } else {
                pal.fg
            };
            let label = if pct < 0 { "?".to_string() } else { pct.to_string() };

            if let Some(slot) = self.slots.iter_mut().find(|s| s.uid == *uid) {
                if slot.sig != sig || slot.icon.is_null() {
                    if !slot.icon.is_null() {
                        unsafe { DestroyIcon(slot.icon) };
                    }
                    slot.icon = render_tray_icon(&label, pct, text_c, bar_c, *dim, self.light);
                    slot.sig = sig;
                    let icon = slot.icon;
                    self.call(NIM_MODIFY, *uid, icon, tip);
                }
            } else {
                let icon = render_tray_icon(&label, pct, text_c, bar_c, *dim, self.light);
                self.call(NIM_ADD, *uid, icon, tip);
                self.slots.push(Slot { uid: *uid, icon, sig });
            }
        }
        let keep: Vec<u32> = entries.iter().map(|e| e.0).collect();
        let mut i = 0;
        while i < self.slots.len() {
            if !keep.contains(&self.slots[i].uid) {
                let slot = self.slots.remove(i);
                unsafe {
                    let mut nid: NOTIFYICONDATAW = std::mem::zeroed();
                    nid.cbSize = std::mem::size_of::<NOTIFYICONDATAW>() as u32;
                    nid.hWnd = self.hwnd;
                    nid.uID = slot.uid;
                    Shell_NotifyIconW(NIM_DELETE, &nid);
                    if !slot.icon.is_null() {
                        DestroyIcon(slot.icon);
                    }
                }
            } else {
                i += 1;
            }
        }
    }

    pub fn clear(&mut self) {
        for slot in self.slots.drain(..) {
            unsafe {
                let mut nid: NOTIFYICONDATAW = std::mem::zeroed();
                nid.cbSize = std::mem::size_of::<NOTIFYICONDATAW>() as u32;
                nid.hWnd = self.hwnd;
                nid.uID = slot.uid;
                Shell_NotifyIconW(NIM_DELETE, &nid);
                if !slot.icon.is_null() {
                    DestroyIcon(slot.icon);
                }
            }
        }
    }
}

impl Drop for Tray {
    fn drop(&mut self) {
        self.clear();
    }
}
