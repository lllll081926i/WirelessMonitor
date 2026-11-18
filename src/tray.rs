//! 托盘图标：任务栏纵向或挂件创建失败时的回退显示。
//!
//! 沿用原 C++ 项目的做法：每个设备一个图标，图标里用大号数字画百分比，
//! 底下一小条电量条；低电量数字变红，充电时电量条变蓝。

use windows_sys::Win32::Foundation::{HWND, POINT};
use windows_sys::Win32::Graphics::Gdi::{
    CreateBitmap, CreateCompatibleDC, CreateDIBSection, CreateFontW, DeleteDC, DeleteObject,
    PatBlt, SelectObject, TextOutW, BITMAPINFO, BITMAPINFOHEADER, BI_RGB, BLACKNESS,
    DIB_RGB_COLORS, HGDIOBJ,
};
use windows_sys::Win32::UI::HiDpi::{GetDpiForWindow, GetSystemMetricsForDpi};
use windows_sys::Win32::UI::Shell::{
    Shell_NotifyIconW, NIF_ICON, NIF_INFO, NIF_MESSAGE, NIF_SHOWTIP, NIF_TIP, NIIF_WARNING,
    NIM_ADD, NIM_DELETE, NIM_MODIFY, NIM_SETVERSION, NIN_SELECT, NOTIFYICONDATAW,
    NOTIFYICON_VERSION_4,
};
use windows_sys::Win32::UI::WindowsAndMessaging::{
    CreateIconIndirect, DestroyIcon, FindWindowW, HICON, ICONINFO, SM_CXSMICON,
};

use crate::plugin::Kind;

const LOW_BATTERY: i32 = 15;

fn wide(s: &str) -> Vec<u16> {
    use std::os::windows::ffi::OsStrExt;
    std::ffi::OsStr::new(s)
        .encode_wide()
        .chain(std::iter::once(0))
        .collect()
}

fn copy_wide(dst: &mut [u16], s: &str) {
    let mut v: Vec<u16> = s.encode_utf16().take(dst.len().saturating_sub(1)).collect();
    v.resize(dst.len(), 0);
    dst.copy_from_slice(&v);
}

#[derive(Clone, Copy)]
struct Rgb(u8, u8, u8);

fn taskbar_dpi() -> u32 {
    unsafe {
        let tb = FindWindowW(wide("Shell_TrayWnd").as_ptr(), std::ptr::null());
        if !tb.is_null() {
            let d = GetDpiForWindow(tb);
            if d != 0 {
                return d;
            }
        }
        96
    }
}

/// 画一个图标：中间大号数字 + 底部电量条。
fn render_icon(
    text: &str,
    bar_pct: i32,
    text_color: Rgb,
    bar_color: Rgb,
    dim: bool,
    light: bool,
) -> HICON {
    unsafe {
        let dpi = taskbar_dpi();
        let s = GetSystemMetricsForDpi(SM_CXSMICON, dpi);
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

        // 先在大画布上排版文字，再缩到图标尺寸
        let w = s * 3;
        let h = s * 2;
        bi.bmiHeader.biWidth = w;
        bi.bmiHeader.biHeight = -h;
        let mut bits: *mut core::ffi::c_void = std::ptr::null_mut();
        let scratch = CreateDIBSection(dc, &bi, DIB_RGB_COLORS, &mut bits, std::ptr::null_mut(), 0);
        let old_bmp = SelectObject(dc, scratch);
        let text_w: Vec<u16> = text.encode_utf16().collect();
        let (mut bx0, mut by0, mut bx1, mut by1) = (0i32, 0i32, -1i32, -1i32);
        let mut fh = text_h * 2;
        while fh >= 6 {
            let face: Vec<u16> = "Segoe UI"
                .encode_utf16()
                .chain(std::iter::once(0))
                .collect();
            let f = CreateFontW(-fh, 0, 0, 0, 700, 0, 0, 0, 1, 0, 0, 5, 0, face.as_ptr());
            let old_font = SelectObject(dc, f);
            std::ptr::write_bytes(bits as *mut u8, 0, (w * h * 4) as usize);
            TextOutW(dc, 2, 0, text_w.as_ptr(), text_w.len() as i32);
            SelectObject(dc, old_font);
            DeleteObject(f);

            let px = std::slice::from_raw_parts(bits as *const u32, (w * h) as usize);
            bx0 = w;
            by0 = h;
            bx1 = -1;
            by1 = -1;
            for y in 0..h {
                for x in 0..w {
                    if px[(y * w + x) as usize] & 0xFF != 0 {
                        bx0 = bx0.min(x);
                        bx1 = bx1.max(x);
                        by0 = by0.min(y);
                        by1 = by1.max(y);
                    }
                }
            }
            if bx1 < 0 {
                break;
            }
            if bx1 - bx0 < s && by1 - by0 < text_h {
                break;
            }
            fh -= 1;
        }

        // 正式图标位图
        bi.bmiHeader.biWidth = s;
        bi.bmiHeader.biHeight = -s;
        let mut ibits: *mut core::ffi::c_void = std::ptr::null_mut();
        let color = CreateDIBSection(dc, &bi, DIB_RGB_COLORS, &mut ibits, std::ptr::null_mut(), 0);
        let ip = ibits as *mut u32;
        std::ptr::write_bytes(ip as *mut u8, 0, (s * s * 4) as usize);
        let alpha_scale = if dim { 140 } else { 255 };

        let put = |x: i32, y: i32, c: Rgb, a: i32| {
            if x < 0 || y < 0 || x >= s || y >= s || a <= 0 {
                return;
            }
            let a = (a * alpha_scale / 255).min(255) as u32;
            *ip.offset((y * s + x) as isize) =
                (a << 24) | ((c.0 as u32) << 16) | ((c.1 as u32) << 8) | c.2 as u32;
        };

        if bx1 >= 0 {
            let sp = std::slice::from_raw_parts(bits as *const u32, (w * h) as usize);
            let gw = bx1 - bx0 + 1;
            let gh = by1 - by0 + 1;
            let ox = (s - gw) / 2;
            let oy = (text_h - gh) / 2;
            for y in 0..gh {
                for x in 0..gw {
                    let a = (sp[((by0 + y) * w + bx0 + x) as usize] & 0xFF) as i32;
                    put(ox + x, oy + y, text_color, a);
                }
            }
        }

        let fill = if bar_pct < 0 {
            0
        } else {
            ((bar_pct * s + 50) / 100).max(if bar_pct > 0 { 1 } else { 0 })
        };
        let track = if light {
            Rgb(0, 0, 0)
        } else {
            Rgb(255, 255, 255)
        };
        for y in (s - bar_h)..s {
            for x in 0..s {
                if x < fill {
                    put(x, y, bar_color, 255);
                } else {
                    put(x, y, track, 70);
                }
            }
        }

        SelectObject(dc, old_bmp);
        DeleteObject(scratch);
        DeleteDC(dc);

        let mask = CreateBitmap(s, s, 1, 1, std::ptr::null());
        let mdc = CreateCompatibleDC(std::ptr::null_mut());
        let om = SelectObject(mdc, mask);
        PatBlt(mdc, 0, 0, s, s, BLACKNESS);
        SelectObject(mdc, om);
        DeleteDC(mdc);

        let ii = ICONINFO {
            fIcon: 1,
            xHotspot: 0,
            yHotspot: 0,
            hbmMask: mask,
            hbmColor: color,
        };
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
    added: bool,
}

pub struct Tray {
    hwnd: HWND,
    cb_msg: u32,
    light: bool,
    slots: Vec<Slot>,
}

impl Tray {
    pub fn new(hwnd: HWND, cb_msg: u32, light: bool) -> Self {
        Tray {
            hwnd,
            cb_msg,
            light,
            slots: Vec::new(),
        }
    }

    pub fn set_theme(&mut self, light: bool) {
        self.light = light;
        for slot in self.slots.iter_mut() {
            slot.sig.clear();
        }
    }

    fn call(&mut self, msg: u32, uid: u32, icon: HICON, tip: &str) {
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

    /// 弹一条 Windows 原生通知（气泡）。
    ///
    /// 需要先有一个托盘图标才能弹 —— 所以挂件模式下先偷偷加一个不可见占位图标，
    /// 弹完立刻删。
    pub fn notify(&mut self, title: &str, body: &str) {
        unsafe {
            const BUBBLE_ID: u32 = 0xFFFF_0001;

            let mut nid: NOTIFYICONDATAW = std::mem::zeroed();
            nid.cbSize = std::mem::size_of::<NOTIFYICONDATAW>() as u32;
            nid.hWnd = self.hwnd;
            nid.uID = BUBBLE_ID;
            nid.uFlags = NIF_ICON | NIF_MESSAGE | NIF_TIP;
            nid.uCallbackMessage = self.cb_msg;
            nid.hIcon = crate::tray::fallback_icon();
            nid.szTip[0] = '\u{0}' as u16;
            Shell_NotifyIconW(NIM_ADD, &nid);
            nid.Anonymous.uVersion = NOTIFYICON_VERSION_4;
            Shell_NotifyIconW(NIM_SETVERSION, &nid);

            nid.uFlags = NIF_INFO;
            nid.dwInfoFlags = NIIF_WARNING;
            copy_wide(&mut nid.szInfoTitle, title);
            copy_wide(&mut nid.szInfo, body);
            Shell_NotifyIconW(NIM_MODIFY, &nid);

            // 气泡已进入系统队列，占位图标可以立即删掉
            Shell_NotifyIconW(NIM_DELETE, &nid);
        }
    }

    fn delete(&mut self, uid: u32) {
        unsafe {
            let mut nid: NOTIFYICONDATAW = std::mem::zeroed();
            nid.cbSize = std::mem::size_of::<NOTIFYICONDATAW>() as u32;
            nid.hWnd = self.hwnd;
            nid.uID = uid;
            Shell_NotifyIconW(NIM_DELETE, &nid);
        }
    }

    /// 用一次查询结果刷新托盘图标。
    pub fn update(&mut self, entries: &[(u32, String, Option<u8>, bool, bool)]) {
        for (uid, tip, percent, charging, dim) in entries {
            let pct = percent.map(|p| p as i32).unwrap_or(-1);
            let sig = format!(
                "{}{}{}",
                pct,
                if *charging { "c" } else { "" },
                if *dim { "d" } else { "" }
            );
            let bar = if *charging {
                Rgb(0, 170, 255)
            } else if pct <= LOW_BATTERY {
                Rgb(232, 32, 48)
            } else if pct <= 30 {
                Rgb(255, 150, 0)
            } else {
                Rgb(30, 190, 90)
            };
            let fg = if self.light {
                Rgb(0, 0, 0)
            } else {
                Rgb(255, 255, 255)
            };
            let text_color = if !*charging && (0..=LOW_BATTERY).contains(&pct) {
                Rgb(240, 50, 60)
            } else {
                fg
            };
            let label = if pct < 0 {
                "?".to_string()
            } else {
                pct.to_string()
            };

            let existing = self.slots.iter_mut().find(|s| s.uid == *uid);
            match existing {
                Some(slot) if slot.sig != sig || slot.icon.is_null() => {
                    if !slot.icon.is_null() {
                        unsafe {
                            DestroyIcon(slot.icon);
                        }
                    }
                    slot.icon = render_icon(&label, pct, text_color, bar, *dim, self.light);
                    slot.sig = sig;
                    let msg = if slot.added { NIM_MODIFY } else { NIM_ADD };
                    let icon = slot.icon;
                    let added = slot.added;
                    self.call(msg, *uid, icon, tip);
                    if let Some(s) = self.slots.iter_mut().find(|s| s.uid == *uid) {
                        let _ = added;
                        s.added = true;
                    }
                }
                Some(_) => {}
                None => {
                    let icon = render_icon(&label, pct, text_color, bar, *dim, self.light);
                    self.call(NIM_ADD, *uid, icon, tip);
                    self.slots.push(Slot {
                        uid: *uid,
                        icon,
                        sig,
                        added: true,
                    });
                }
            }
        }
        let keep: Vec<u32> = entries.iter().map(|e| e.0).collect();
        let stale: Vec<u32> = self
            .slots
            .iter()
            .filter(|s| !keep.contains(&s.uid))
            .map(|s| s.uid)
            .collect();
        for uid in stale {
            self.delete(uid);
            if let Some(pos) = self.slots.iter().position(|s| s.uid == uid) {
                let slot = self.slots.remove(pos);
                if !slot.icon.is_null() {
                    unsafe {
                        DestroyIcon(slot.icon);
                    }
                }
            }
        }
    }

    pub fn clear(&mut self) {
        let uids: Vec<u32> = self.slots.iter().map(|s| s.uid).collect();
        for uid in uids {
            self.delete(uid);
        }
        for slot in self.slots.drain(..) {
            if !slot.icon.is_null() {
                unsafe {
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

/// 气泡通知/占位用的图标：优先用 exe 自带图标，取不到就画一个。
///
/// 用 `LoadIconW` 拿资源图标，比每次都重新画省事也省内存。
pub fn fallback_icon() -> HICON {
    unsafe {
        use windows_sys::Win32::UI::WindowsAndMessaging::LoadIconW;
        static mut CACHED: HICON = std::ptr::null_mut();
        let cached = *std::ptr::addr_of!(CACHED);
        if !cached.is_null() {
            return cached;
        }
        let hinst = windows_sys::Win32::System::LibraryLoader::GetModuleHandleW(std::ptr::null());
        let mut icon = LoadIconW(hinst, 1u16 as *const u16); // MAKEINTRESOURCE(1)
        if icon.is_null() {
            icon = LoadIconW(std::ptr::null_mut(), 32512u16 as *const u16); // IDI_APPLICATION
        }
        if !icon.is_null() {
            *std::ptr::addr_of_mut!(CACHED) = icon;
        }
        icon
    }
}

/// `NIN_SELECT` 事件码，供窗口过程判断「图标被点击」。
pub fn select_event() -> u32 {
    NIN_SELECT
}

/// 根据设备名猜类别（原项目的 `GuessKind`，用于没有插件的蓝牙等设备）。
pub fn guess_kind(name: &str) -> Kind {
    let n = name.to_lowercase();
    let has = |s: &str| n.contains(s);
    if has("mouse") || has("mice") || has("trackball") {
        return Kind::Mouse;
    }
    if has("keyboard") || has("keys") {
        return Kind::Keyboard;
    }
    if has("controller") || has("gamepad") || has("xbox") || has("dualsense") || has("dualshock") {
        return Kind::Gamepad;
    }
    if has("head") || has("buds") || has("pods") || has("ear") || has("audio") {
        return Kind::Headset;
    }
    Kind::Other
}

#[allow(dead_code)]
fn _unused(_: POINT, _: HGDIOBJ) {}
