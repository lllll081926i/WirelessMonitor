//! 任务栏挂件：分层子窗口 + WinEventHook 事件驱动瞬时跟随 + 原子定位绘制 + 左右键分离。
//!
//! 关键升级：
//! 1. **事件驱动跟随**：挂钩 `Shell_TrayWnd` 所属进程的 `EVENT_OBJECT_LOCATIONCHANGE / REORDER`，
//!    托盘展开/收起、时钟变宽、Win11 XAML 重排时 < 16ms 自动修正位置与 Z-order，静止时 0 CPU；
//! 2. **原子化绘制+定位**：先算目标坐标再一次性 `UpdateLayeredWindow` + `SetWindowPos`，消除 1 帧闪跳；
//! 3. **左右键分离**：左键直开原生 GPUI 设置中心，右键弹出极简 3 项快捷菜单。

use std::cell::RefCell;

use windows_sys::Win32::Foundation::{GetLastError, HWND, POINT, RECT, SIZE};
use windows_sys::Win32::Graphics::Gdi::{
    CreateCompatibleDC, CreateDIBSection, CreateFontW, DeleteDC, DeleteObject, GetDC,
    GetTextExtentPoint32W, ReleaseDC, ScreenToClient, SelectObject, SetBkMode, SetTextColor,
    TextOutW, BITMAPINFO, BITMAPINFOHEADER, BI_RGB, BLENDFUNCTION, DIB_RGB_COLORS, HBITMAP, HDC,
    RGBQUAD,
};
use windows_sys::Win32::System::LibraryLoader::GetModuleHandleW;
use windows_sys::Win32::UI::Accessibility::{SetWinEventHook, UnhookWinEvent, HWINEVENTHOOK};
use windows_sys::Win32::UI::Controls::{
    TOOLTIPS_CLASSW, TTM_ADDTOOLW, TTM_SETMAXTIPWIDTH, TTM_UPDATETIPTEXTW, TTF_IDISHWND,
    TTF_SUBCLASS, TTS_ALWAYSTIP, TTS_NOPREFIX, TTTOOLINFOW, WM_MOUSELEAVE,
};
use windows_sys::Win32::UI::HiDpi::{GetDpiForSystem, GetDpiForWindow};
use windows_sys::Win32::UI::Input::KeyboardAndMouse::{
    TrackMouseEvent, TME_LEAVE, TRACKMOUSEEVENT,
};
use windows_sys::Win32::UI::WindowsAndMessaging::{
    CreateWindowExW, DefWindowProcW, DestroyWindow, FindWindowExW, FindWindowW, GetAncestor,
    GetWindow, GetWindowLongPtrW, GetWindowRect, GetWindowThreadProcessId, IsWindowVisible,
    LoadCursorW, PostMessageW, RegisterClassExW, SendMessageW, SetParent, SetWindowLongPtrW,
    SetWindowPos, ShowWindow, UpdateLayeredWindow, CS_HREDRAW, CS_VREDRAW,
    EVENT_OBJECT_LOCATIONCHANGE, EVENT_OBJECT_REORDER, GA_PARENT, GWL_STYLE, GW_HWNDPREV,
    HWND_TOP, SWP_FRAMECHANGED, SWP_NOACTIVATE, SWP_NOMOVE, SWP_NOSIZE, SWP_SHOWWINDOW, ULW_ALPHA,
    WINEVENT_OUTOFCONTEXT, WINEVENT_SKIPOWNPROCESS, WM_CLOSE, WM_LBUTTONUP, WM_MOUSEMOVE,
    WM_RBUTTONUP, WM_SETFONT, WNDCLASSEXW, WS_CHILD, WS_EX_LAYERED, WS_EX_NOACTIVATE,
    WS_EX_TOOLWINDOW, WS_EX_TOPMOST, WS_POPUP,
};

use wmon_core::{Anchor, Form, GaugeStyle};

use crate::render::{self, Canvas, GaugeSprite, Mask, Palette, Rgb};
use crate::sys::wide;

const CLASS_NAME: &str = "WirelessMonitorWidget";
const SHELL_TRAY_WND: &[u16] = &[
    b'S' as u16, b'h' as u16, b'e' as u16, b'l' as u16, b'l' as u16, b'_' as u16, b'T' as u16,
    b'r' as u16, b'a' as u16, b'y' as u16, b'W' as u16, b'n' as u16, b'd' as u16, 0,
];
const TRAY_NOTIFY_WND: &[u16] = &[
    b'T' as u16, b'r' as u16, b'a' as u16, b'y' as u16, b'N' as u16, b'o' as u16, b't' as u16,
    b'i' as u16, b'f' as u16, b'y' as u16, b'W' as u16, b'n' as u16, b'd' as u16, 0,
];
const SECONDARY_TRAY_WND: &[u16] = &[
    b'S' as u16, b'h' as u16, b'e' as u16, b'l' as u16, b'l' as u16, b'_' as u16, b'S' as u16,
    b'e' as u16, b'c' as u16, b'o' as u16, b'n' as u16, b'd' as u16, b'a' as u16, b'r' as u16,
    b'y' as u16, b'T' as u16, b'r' as u16, b'a' as u16, b'y' as u16, b'W' as u16, b'n' as u16,
    b'd' as u16, 0,
];

struct Mirror {
    wnd: HWND,
    taskbar: HWND,
    tip: HWND,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct WidgetItem {
    pub form: Form,
    pub percent: Option<u8>,
    pub charging: bool,
    pub asleep: bool,
    pub low: bool,
}

#[derive(Clone, Copy, PartialEq, Eq)]
pub struct TaskbarInfo {
    pub hwnd: HWND,
    pub dpi: u32,
    pub bounds: (i32, i32, i32, i32),
}

struct FontObj(*mut core::ffi::c_void);
impl Drop for FontObj {
    fn drop(&mut self) {
        if !self.0.is_null() {
            unsafe { DeleteObject(self.0) };
        }
    }
}

struct State {
    wnd: HWND,
    taskbar: HWND,
    tip: HWND,
    notify: HWND,
    left_click_msg: u32,
    right_click_msg: u32,
    shell_event_msg: u32,
    hook_loc: HWINEVENTHOOK,
    hook_reorder: HWINEVENTHOOK,
    light: bool,
    hover: bool,
    items: Vec<WidgetItem>,
    tip_text: String,
    anchor: Anchor,
    h_offset: i32,
    v_offset: i32,
    gauge: GaugeStyle,
    show_percent_charging: bool,
    multi_monitor: bool,
    mirrors: Vec<Mirror>,
    size: SIZE,
    last_pos: (i32, i32, i32, i32),
    last_tray_rect: (i32, i32, i32, i32),
    last_ulw: (bool, u32),
    dpi: u32,
    font_text: FontObj,
    surface: (i32, i32, HDC, HBITMAP, *mut core::ffi::c_void),
    canvas: Canvas,
}

impl State {
    fn ensure_surface(&mut self, w: i32, h: i32) -> (HDC, HBITMAP, *mut core::ffi::c_void) {
        let (cw, ch, dc, bmp, bits) = self.surface;
        if cw == w && ch == h && !dc.is_null() && !bmp.is_null() {
            return (dc, bmp, bits);
        }
        self.drop_surface();
        unsafe {
            let screen = GetDC(std::ptr::null_mut());
            let mem = CreateCompatibleDC(screen);
            ReleaseDC(std::ptr::null_mut(), screen);
            if mem.is_null() {
                return (std::ptr::null_mut(), std::ptr::null_mut(), std::ptr::null_mut());
            }
            let mut bi: BITMAPINFO = std::mem::zeroed();
            bi.bmiHeader = BITMAPINFOHEADER {
                biSize: std::mem::size_of::<BITMAPINFOHEADER>() as u32,
                biWidth: w,
                biHeight: -h,
                biPlanes: 1,
                biBitCount: 32,
                biCompression: BI_RGB,
                ..std::mem::zeroed()
            };
            bi.bmiColors = [RGBQUAD::default()];
            let mut bits: *mut core::ffi::c_void = std::ptr::null_mut();
            let bmp = CreateDIBSection(mem, &bi, DIB_RGB_COLORS, &mut bits, std::ptr::null_mut(), 0);
            if bmp.is_null() {
                DeleteDC(mem);
                return (std::ptr::null_mut(), std::ptr::null_mut(), std::ptr::null_mut());
            }
            SelectObject(mem, bmp);
            self.surface = (w, h, mem, bmp, bits);
            (mem, bmp, bits)
        }
    }

    fn drop_surface(&mut self) {
        let (_, _, dc, bmp, _) = self.surface;
        unsafe {
            if !bmp.is_null() { DeleteObject(bmp); }
            if !dc.is_null() { DeleteDC(dc); }
        }
        self.surface = (0, 0, std::ptr::null_mut(), std::ptr::null_mut(), std::ptr::null_mut());
    }

    fn rebuild_font(&mut self, dpi: u32) {
        if dpi == self.dpi && !self.font_text.0.is_null() {
            return;
        }
        self.dpi = dpi;
        self.font_text = make_font(px(13, dpi), 500, &["Segoe UI Variable Text", "Segoe UI"]);
        CACHES.with(|c| c.borrow_mut().text.clear());
    }
}

type SpriteKey = (GaugeStyle, Form, i32, Option<u8>, bool, bool, bool);

#[derive(Default)]
struct RenderCaches {
    text: Vec<(String, Mask)>,
    icons: Vec<(Form, i32, Mask)>,
    sprites: Vec<(SpriteKey, GaugeSprite)>,
}

thread_local! {
    static CACHES: RefCell<RenderCaches> = RefCell::new(RenderCaches::default());
}

static mut STATE: Option<State> = None;

fn state() -> Option<&'static mut State> {
    unsafe { (*std::ptr::addr_of_mut!(STATE)).as_mut() }
}

pub fn taskbar_info() -> TaskbarInfo {
    unsafe {
        let hwnd = FindWindowW(SHELL_TRAY_WND.as_ptr(), std::ptr::null());
        let mut r: RECT = std::mem::zeroed();
        let dpi = if hwnd.is_null() {
            0
        } else {
            GetWindowRect(hwnd, &mut r);
            GetDpiForWindow(hwnd)
        };
        TaskbarInfo {
            hwnd,
            dpi,
            bounds: (r.left, r.top, r.right, r.bottom),
        }
    }
}

pub fn taskbar_dpi() -> u32 {
    unsafe {
        let tb = FindWindowW(SHELL_TRAY_WND.as_ptr(), std::ptr::null());
        if !tb.is_null() {
            let d = GetDpiForWindow(tb);
            if d != 0 {
                return d;
            }
        }
        let d = GetDpiForSystem();
        if d == 0 { 96 } else { d }
    }
}

fn px(dp: i32, dpi: u32) -> i32 {
    (dp * dpi as i32 + 48) / 96
}

fn make_font(size_px: i32, weight: i32, faces: &[&str]) -> FontObj {
    for face in faces {
        let name = wide(face);
        let f = unsafe {
            CreateFontW(-size_px, 0, 0, 0, weight, 0, 0, 0, 1, 0, 0, 5, 0, name.as_ptr())
        };
        if !f.is_null() {
            return FontObj(f);
        }
    }
    FontObj(std::ptr::null_mut())
}

fn text_mask(text: &str, font: &FontObj) -> Mask {
    CACHES.with(|c| {
        let mut c = c.borrow_mut();
        if let Some((_, m)) = c.text.iter().find(|(k, _)| k == text) {
            return m.clone();
        }
        if c.text.len() >= 64 {
            c.text.clear();
        }
        let m = render_text_mask(text, font);
        c.text.push((text.to_string(), m.clone()));
        m
    })
}

fn icon_mask(form: Form, side: i32) -> Mask {
    CACHES.with(|c| {
        let mut c = c.borrow_mut();
        if let Some((_, _, m)) = c.icons.iter().find(|(f, s, _)| *f == form && *s == side) {
            return m.clone();
        }
        if c.icons.len() >= 48 {
            c.icons.clear();
        }
        let m = render::rasterize_shapes(render::icon_shapes(form), render::ICON_STROKE, side);
        c.icons.push((form, side, m.clone()));
        m
    })
}

fn gauge_sprite(
    style: GaugeStyle,
    form: Form,
    side: i32,
    pct: Option<u8>,
    charging: bool,
    low: bool,
    light: bool,
) -> GaugeSprite {
    let key: SpriteKey = (style, form, side, pct, charging, low, light);
    CACHES.with(|c| {
        let mut c = c.borrow_mut();
        if let Some((_, sp)) = c.sprites.iter().find(|(k, _)| *k == key) {
            return sp.clone();
        }
        if c.sprites.len() >= 96 {
            c.sprites.clear();
        }
        let sp = render::render_gauge_sprite(style, form, side, pct, charging, low, light);
        c.sprites.push((key, sp.clone()));
        sp
    })
}

fn render_text_mask(text: &str, font: &FontObj) -> Mask {
    if font.0.is_null() {
        return Mask::default();
    }
    unsafe {
        let dc = CreateCompatibleDC(std::ptr::null_mut());
        let old_f = SelectObject(dc, font.0);
        let tw: Vec<u16> = text.encode_utf16().collect();
        let mut sz = SIZE { cx: 0, cy: 0 };
        GetTextExtentPoint32W(dc, tw.as_ptr(), tw.len() as i32, &mut sz);
        let (w, h) = ((sz.cx + 8).max(1), (sz.cy + 8).max(1));
        let mut bi: BITMAPINFO = std::mem::zeroed();
        bi.bmiHeader = BITMAPINFOHEADER {
            biSize: std::mem::size_of::<BITMAPINFOHEADER>() as u32,
            biWidth: w,
            biHeight: -h,
            biPlanes: 1,
            biBitCount: 32,
            biCompression: BI_RGB,
            ..std::mem::zeroed()
        };
        bi.bmiColors = [RGBQUAD::default()];
        let mut bits: *mut core::ffi::c_void = std::ptr::null_mut();
        let bmp = CreateDIBSection(dc, &bi, DIB_RGB_COLORS, &mut bits, std::ptr::null_mut(), 0);
        if bmp.is_null() || bits.is_null() {
            SelectObject(dc, old_f);
            DeleteDC(dc);
            return Mask::default();
        }
        let old_b = SelectObject(dc, bmp);
        std::ptr::write_bytes(bits as *mut u8, 0, (w * h * 4) as usize);
        SetBkMode(dc, 1);
        SetTextColor(dc, 0x00FF_FFFF);
        TextOutW(dc, 4, 4, tw.as_ptr(), tw.len() as i32);

        let data = std::slice::from_raw_parts(bits as *const u32, (w * h) as usize);
        let (mut x0, mut y0, mut x1, mut y1) = (w, h, -1i32, -1i32);
        for y in 0..h {
            for x in 0..w {
                if data[(y * w + x) as usize] & 0xFF != 0 {
                    x0 = x0.min(x);
                    x1 = x1.max(x);
                    y0 = y0.min(y);
                    y1 = y1.max(y);
                }
            }
        }
        let mut mask = Mask::default();
        if x1 >= 0 {
            mask.w = x1 - x0 + 1;
            mask.h = y1 - y0 + 1;
            mask.alpha = vec![0u8; (mask.w * mask.h) as usize];
            for y in 0..mask.h {
                for x in 0..mask.w {
                    mask.alpha[(y * mask.w + x) as usize] =
                        (data[((y0 + y) * w + x0 + x) as usize] & 0xFF) as u8;
                }
            }
        }
        SelectObject(dc, old_b);
        SelectObject(dc, old_f);
        DeleteObject(bmp);
        DeleteDC(dc);
        mask
    }
}

// ---------------------------------------------------------------------------
// 布局与绘制（零重复分配，原子定位提交）
// ---------------------------------------------------------------------------

enum DrawOp {
    Icon(Form, i32, Rgb),
    Bolt(i32, i32, Rgb),
    Text(Mask, Rgb),
    Gauge(GaugeStyle, Form, Option<u8>, bool, bool, i32),
}

struct Piece {
    op: DrawOp,
    w: i32,
    h: i32,
    gap: i32,
}

fn build_pieces(st: &State, pal: &Palette) -> (Vec<Piece>, i32) {
    let dpi = st.dpi;
    let mut out = Vec::new();
    for (idx, it) in st.items.iter().enumerate() {
        let last = idx + 1 == st.items.len();
        let accent = pal.state_color(it.charging, it.low);

        if st.gauge == GaugeStyle::Text {
            let side = px(15, dpi);
            out.push(Piece {
                op: DrawOp::Icon(it.form, side, pal.fg),
                w: side,
                h: side,
                gap: px(4, dpi),
            });
            if it.charging {
                let bh = px(11, dpi);
                let bw = (bh as f32 * 0.62).round() as i32;
                out.push(Piece {
                    op: DrawOp::Bolt(bw, bh, pal.charge),
                    w: bw,
                    h: bh,
                    gap: if st.show_percent_charging && it.percent.is_some() {
                        px(2, dpi)
                    } else {
                        0
                    },
                });
                if st.show_percent_charging {
                    if let Some(p) = it.percent {
                        let m = text_mask(&format!("{p}%"), &st.font_text);
                        let (w, h) = (m.w, m.h);
                        out.push(Piece { op: DrawOp::Text(m, pal.charge), w, h, gap: 0 });
                    }
                }
            } else {
                let label = it.percent.map(|p| format!("{p}%")).unwrap_or_else(|| "?".into());
                let m = text_mask(&label, &st.font_text);
                let (w, h) = (m.w, m.h);
                out.push(Piece { op: DrawOp::Text(m, accent), w, h, gap: 0 });
            }
        } else {
            let side = px(render::GAUGE_DP, dpi);
            out.push(Piece {
                op: DrawOp::Gauge(st.gauge, it.form, it.percent, it.charging, it.low, side),
                w: side,
                h: side,
                gap: 0,
            });
            if it.percent.is_none() && !it.charging {
                let m = text_mask("?", &st.font_text);
                let (w, h) = (m.w, m.h);
                out.push(Piece { op: DrawOp::Text(m, pal.fg), w, h, gap: 0 });
            }
        }
        if let Some(p) = out.last_mut() {
            p.gap = if last { 0 } else { px(9, dpi) };
        }
    }
    let mut width = px(8, dpi) * 2;
    for p in &out {
        width += p.w + p.gap;
    }
    (out, width)
}

type ClientPlacement = (i32, i32, (i32, i32, i32, i32));

fn compute_client_pos(st: &State, width: i32, height: i32) -> Option<ClientPlacement> {
    unsafe {
        let tb = FindWindowW(SHELL_TRAY_WND.as_ptr(), std::ptr::null());
        if tb.is_null() {
            return None;
        }
        let mut bar: RECT = std::mem::zeroed();
        if GetWindowRect(tb, &mut bar) == 0 {
            return None;
        }
        let tray = FindWindowExW(tb, std::ptr::null_mut(), TRAY_NOTIFY_WND.as_ptr(), std::ptr::null());
        let mut tr: RECT = std::mem::zeroed();
        if tray.is_null() || GetWindowRect(tray, &mut tr) == 0 {
            tr = RECT { left: bar.right, top: bar.top, right: bar.right, bottom: bar.bottom };
        }
        let dpi = st.dpi;
        let base_left = match st.anchor {
            Anchor::Tray => tr.left - width - px(2, dpi),
            Anchor::Left => bar.left + px(4, dpi),
            Anchor::Center => bar.left + (bar.right - bar.left - width) / 2,
        };
        let left = base_left + px(st.h_offset, dpi);
        let bar_h = bar.bottom - bar.top;
        let top = (bar.top + (bar_h - height) / 2 + px(st.v_offset, dpi))
            .clamp(bar.top, (bar.bottom - height).max(bar.top));
        let mut origin = POINT { x: bar.left, y: bar.top };
        ScreenToClient(tb, &mut origin);
        Some((
            left - bar.left + origin.x,
            top - bar.top + origin.y,
            (tr.left, tr.top, tr.right, tr.bottom),
        ))
    }
}

fn paint_and_place(force_pos: bool) {
    let Some(st) = state() else { return };
    if st.wnd.is_null() || st.items.is_empty() {
        return;
    }
    unsafe {
        let mut bar: RECT = std::mem::zeroed();
        let tb = FindWindowW(SHELL_TRAY_WND.as_ptr(), std::ptr::null());
        let height = if tb.is_null() || GetWindowRect(tb, &mut bar) == 0 {
            px(48, st.dpi)
        } else {
            (bar.bottom - bar.top).max(1)
        };

        let pal = Palette::for_theme(st.light);
        let (pieces, width) = build_pieces(st, &pal);
        if width <= 0 || height <= 0 {
            return;
        }

        // 复用画布内存，避免每次 hover/重绘反复分配堆数组
        let need = (width * height) as usize;
        st.canvas.w = width;
        st.canvas.h = height;
        if st.canvas.px.len() != need {
            st.canvas.px.resize(need, 0);
        }
        st.canvas.fill_hit_floor();
        if st.hover {
            st.canvas.draw_hover_pill(px(4, st.dpi), px(5, st.dpi), &pal);
        }

        let mut x = px(8, st.dpi);
        for p in &pieces {
            let top = (height - p.h) / 2;
            match &p.op {
                DrawOp::Icon(form, side, c) => {
                    let m = icon_mask(*form, *side);
                    st.canvas.draw_mask(&m, x, top, *c, 255);
                }
                DrawOp::Bolt(bw, bh, c) => {
                    render::draw_bolt(&mut st.canvas, x, top, *bw, *bh, *c, 255);
                }
                DrawOp::Text(m, c) => {
                    st.canvas.draw_mask(m, x, (height - m.h) / 2, *c, 255);
                }
                DrawOp::Gauge(style, form, pct, charging, low, side) => {
                    let sp = gauge_sprite(*style, *form, *side, *pct, *charging, *low, st.light);
                    st.canvas.draw_sprite(&sp, x, top);
                }
            }
            x += p.w + p.gap;
        }

        let (mem, bmp, bits) = st.ensure_surface(width, height);
        if mem.is_null() || bmp.is_null() || bits.is_null() {
            return;
        }
        std::ptr::copy_nonoverlapping(st.canvas.px.as_ptr() as *const u8, bits as *mut u8, need * 4);
        st.size = SIZE { cx: width, cy: height };

        // 严格顺序：对 WS_CHILD | WS_EX_LAYERED 必须先 UpdateLayeredWindow 提交位图表面，
        // 再 SetWindowPos(HWND_TOP, cx, cy, w, h, SWP_SHOWWINDOW) 定位与置顶，最后 ShowWindow(SW_SHOWNOACTIVATE)。
        let screen = GetDC(std::ptr::null_mut());
        let src = POINT { x: 0, y: 0 };
        let blend = BLENDFUNCTION {
            BlendOp: 0,
            BlendFlags: 0,
            SourceConstantAlpha: 255,
            AlphaFormat: 1,
        };
        let ulw_ok = UpdateLayeredWindow(
            st.wnd,
            screen,
            std::ptr::null(),
            &st.size,
            mem,
            &src,
            0,
            &blend,
            ULW_ALPHA,
        );
        let ulw_err = if ulw_ok == 0 { GetLastError() } else { 0 };
        ReleaseDC(std::ptr::null_mut(), screen);
        st.last_ulw = (ulw_ok != 0, ulw_err);

        if let Some((cx, cy, tr)) = compute_client_pos(st, width, height) {
            st.last_tray_rect = tr;
            let pos = (cx, cy, width, height);
            if force_pos || pos != st.last_pos || IsWindowVisible(st.wnd) == 0 {
                st.last_pos = pos;
                SetWindowPos(st.wnd, HWND_TOP, cx, cy, width, height, SWP_NOACTIVATE | SWP_SHOWWINDOW);
            }
        }
        ShowWindow(st.wnd, 4); // SW_SHOWNOACTIVATE

        sync_mirrors(st, mem, width, height, &blend);
    }
}

unsafe fn destroy_mirrors(st: &mut State) {
    for m in st.mirrors.drain(..) {
        if !m.tip.is_null() {
            DestroyWindow(m.tip);
        }
        if !m.wnd.is_null() {
            DestroyWindow(m.wnd);
        }
    }
}

unsafe fn sync_mirrors(st: &mut State, mem: HDC, width: i32, height: i32, blend: &BLENDFUNCTION) {
    if !st.multi_monitor {
        destroy_mirrors(st);
        return;
    }
    let mut bars: Vec<HWND> = Vec::new();
    let mut prev: HWND = std::ptr::null_mut();
    loop {
        let tb = FindWindowExW(
            std::ptr::null_mut(),
            prev,
            SECONDARY_TRAY_WND.as_ptr(),
            std::ptr::null(),
        );
        if tb.is_null() {
            break;
        }
        prev = tb;
        let mut r: RECT = std::mem::zeroed();
        if IsWindowVisible(tb) != 0 && GetWindowRect(tb, &mut r) != 0 && (r.right - r.left) > (r.bottom - r.top) {
            bars.push(tb);
        }
    }
    st.mirrors.retain(|m| {
        let keep = bars.contains(&m.taskbar) && GetAncestor(m.wnd, GA_PARENT) == m.taskbar;
        if !keep {
            if !m.tip.is_null() { DestroyWindow(m.tip); }
            if !m.wnd.is_null() { DestroyWindow(m.wnd); }
        }
        keep
    });
    let class = wide(CLASS_NAME);
    let hinst = GetModuleHandleW(std::ptr::null());
    for tb in bars {
        if st.mirrors.iter().any(|m| m.taskbar == tb) {
            continue;
        }
        let wnd = CreateWindowExW(
            WS_EX_LAYERED | WS_EX_NOACTIVATE | WS_EX_TOOLWINDOW,
            class.as_ptr(),
            wide("").as_ptr(),
            WS_POPUP,
            0, 0, 1, 1,
            std::ptr::null_mut(),
            std::ptr::null_mut(),
            hinst,
            std::ptr::null(),
        );
        if wnd.is_null() {
            continue;
        }
        SetParent(wnd, tb);
        if GetAncestor(wnd, GA_PARENT) != tb {
            DestroyWindow(wnd);
            continue;
        }
        let style = GetWindowLongPtrW(wnd, GWL_STYLE) as u32;
        SetWindowLongPtrW(wnd, GWL_STYLE, ((style & !WS_POPUP) | WS_CHILD) as isize);
        SetWindowPos(wnd, std::ptr::null_mut(), 0, 0, 0, 0, SWP_NOACTIVATE | SWP_NOMOVE | SWP_NOSIZE | SWP_FRAMECHANGED);
        let tip = create_tooltip(st.notify, wnd);
        if !tip.is_null() && !st.tip_text.is_empty() {
            let mut buf = wide(&st.tip_text);
            let mut ti: TTTOOLINFOW = std::mem::zeroed();
            ti.cbSize = std::mem::size_of::<TTTOOLINFOW>() as u32;
            ti.uFlags = TTF_IDISHWND | TTF_SUBCLASS;
            ti.hwnd = st.notify;
            ti.uId = wnd as usize;
            ti.lpszText = buf.as_mut_ptr();
            SendMessageW(tip, TTM_UPDATETIPTEXTW, 0, (&ti as *const TTTOOLINFOW) as isize);
        }
        st.mirrors.push(Mirror { wnd, taskbar: tb, tip });
    }

    let screen = GetDC(std::ptr::null_mut());
    let src = POINT { x: 0, y: 0 };
    let sz = SIZE { cx: width, cy: height };
    for m in &st.mirrors {
        UpdateLayeredWindow(m.wnd, screen, std::ptr::null(), &sz, mem, &src, 0, blend, ULW_ALPHA);
        let mut bar: RECT = std::mem::zeroed();
        if GetWindowRect(m.taskbar, &mut bar) != 0 {
            let dpi = GetDpiForWindow(m.taskbar);
            let dpi = if dpi == 0 { st.dpi } else { dpi };
            let bar_w = bar.right - bar.left;
            let bar_h = bar.bottom - bar.top;
            let base_x = match st.anchor {
                Anchor::Tray => (bar_w - width - px(84, dpi)).max(px(4, dpi)),
                Anchor::Left => px(4, dpi),
                Anchor::Center => (bar_w - width) / 2,
            };
            let cx = (base_x + px(st.h_offset, dpi)).clamp(0, (bar_w - width).max(0));
            let cy = ((bar_h - height) / 2 + px(st.v_offset, dpi)).clamp(0, (bar_h - height).max(0));
            SetWindowPos(m.wnd, HWND_TOP, cx, cy, width, height, SWP_NOACTIVATE | SWP_SHOWWINDOW);
            ShowWindow(m.wnd, 4);
        }
    }
    ReleaseDC(std::ptr::null_mut(), screen);
}

// ---------------------------------------------------------------------------
// WinEventHook & 窗口过程
// ---------------------------------------------------------------------------

unsafe extern "system" fn win_event_cb(
    _hook: HWINEVENTHOOK,
    _event: u32,
    hwnd: HWND,
    _id_obj: i32,
    _id_child: i32,
    _thread: u32,
    _time: u32,
) {
    let Some(st) = state() else { return };
    if hwnd.is_null() || st.notify.is_null() {
        return;
    }
    // 仅当事件来自任务栏或其子控件时才通知主线程做 16ms 合并同步
    if hwnd == st.taskbar || GetAncestor(hwnd, GA_PARENT) == st.taskbar {
        PostMessageW(st.notify, st.shell_event_msg, 0, 0);
    }
}

unsafe extern "system" fn widget_proc(h: HWND, msg: u32, wp: usize, lp: isize) -> isize {
    match msg {
        WM_MOUSEMOVE => {
            if let Some(st) = state() {
                if !st.hover {
                    st.hover = true;
                    let mut t = TRACKMOUSEEVENT {
                        cbSize: std::mem::size_of::<TRACKMOUSEEVENT>() as u32,
                        dwFlags: TME_LEAVE,
                        hwndTrack: h,
                        dwHoverTime: 0,
                    };
                    TrackMouseEvent(&mut t);
                    paint_and_place(false);
                }
            }
            0
        }
        WM_MOUSELEAVE => {
            if let Some(st) = state() {
                st.hover = false;
                paint_and_place(false);
            }
            0
        }
        WM_LBUTTONUP => {
            if let Some(st) = state() {
                if !st.notify.is_null() {
                    PostMessageW(st.notify, st.left_click_msg, 0, 0);
                }
            }
            0
        }
        WM_RBUTTONUP => {
            if let Some(st) = state() {
                if !st.notify.is_null() {
                    PostMessageW(st.notify, st.right_click_msg, 0, 0);
                }
            }
            0
        }
        0x0021 => 3, // WM_MOUSEACTIVATE -> MA_NOACTIVATE
        WM_CLOSE => {
            DestroyWindow(h);
            0
        }
        _ => DefWindowProcW(h, msg, wp, lp),
    }
}

// ---------------------------------------------------------------------------
// 对外接口
// ---------------------------------------------------------------------------

pub struct CreateParams {
    pub notify: HWND,
    pub left_click_msg: u32,
    pub right_click_msg: u32,
    pub shell_event_msg: u32,
    pub light: bool,
    pub anchor: Anchor,
    pub h_offset: i32,
    pub v_offset: i32,
    pub gauge: GaugeStyle,
    pub show_percent_charging: bool,
    pub multi_monitor: bool,
}

pub fn create(p: CreateParams) -> bool {
    destroy();
    unsafe {
        let info = taskbar_info();
        let (l, t, r, b) = info.bounds;
        if info.hwnd.is_null() || r <= l || b <= t || IsWindowVisible(info.hwnd) == 0 {
            return false;
        }
        if b - t > r - l {
            return false; // 竖排任务栏回退托盘模式
        }

        let class = wide(CLASS_NAME);
        let hinst = GetModuleHandleW(std::ptr::null());
        let mut wc: WNDCLASSEXW = std::mem::zeroed();
        wc.cbSize = std::mem::size_of::<WNDCLASSEXW>() as u32;
        wc.style = CS_HREDRAW | CS_VREDRAW;
        wc.lpfnWndProc = Some(widget_proc);
        wc.hInstance = hinst;
        wc.hCursor = LoadCursorW(std::ptr::null_mut(), 32512u16 as *const u16);
        wc.lpszClassName = class.as_ptr();
        if RegisterClassExW(&wc) == 0 && GetLastError() != 1410 {
            return false;
        }

        let wnd = CreateWindowExW(
            WS_EX_LAYERED | WS_EX_NOACTIVATE | WS_EX_TOOLWINDOW,
            class.as_ptr(),
            wide("").as_ptr(),
            WS_POPUP,
            0, 0, 1, 1,
            std::ptr::null_mut(),
            std::ptr::null_mut(),
            hinst,
            std::ptr::null(),
        );
        if wnd.is_null() {
            return false;
        }

        SetParent(wnd, info.hwnd);
        if GetAncestor(wnd, GA_PARENT) != info.hwnd {
            DestroyWindow(wnd);
            return false;
        }
        let style = GetWindowLongPtrW(wnd, GWL_STYLE) as u32;
        SetWindowLongPtrW(wnd, GWL_STYLE, ((style & !WS_POPUP) | WS_CHILD) as isize);
        SetWindowPos(wnd, std::ptr::null_mut(), 0, 0, 0, 0, SWP_NOACTIVATE | SWP_NOMOVE | SWP_NOSIZE | SWP_FRAMECHANGED);

        // 仅为 Explorer 任务栏进程挂 WinEventHook（零全局干扰、静止 0 CPU）
        let mut pid = 0u32;
        let tid = GetWindowThreadProcessId(info.hwnd, &mut pid);
        let hook_loc = SetWinEventHook(
            EVENT_OBJECT_LOCATIONCHANGE,
            EVENT_OBJECT_LOCATIONCHANGE,
            std::ptr::null_mut(),
            Some(win_event_cb),
            pid,
            tid,
            WINEVENT_OUTOFCONTEXT | WINEVENT_SKIPOWNPROCESS,
        );
        let hook_reorder = SetWinEventHook(
            EVENT_OBJECT_REORDER,
            EVENT_OBJECT_REORDER,
            std::ptr::null_mut(),
            Some(win_event_cb),
            pid,
            tid,
            WINEVENT_OUTOFCONTEXT | WINEVENT_SKIPOWNPROCESS,
        );

        let dpi = if info.dpi == 0 { taskbar_dpi() } else { info.dpi };
        let tip = create_tooltip(p.notify, wnd);
        *std::ptr::addr_of_mut!(STATE) = Some(State {
            wnd,
            taskbar: info.hwnd,
            tip,
            notify: p.notify,
            left_click_msg: p.left_click_msg,
            right_click_msg: p.right_click_msg,
            shell_event_msg: p.shell_event_msg,
            hook_loc,
            hook_reorder,
            light: p.light,
            hover: false,
            items: Vec::new(),
            tip_text: String::new(),
            anchor: p.anchor,
            h_offset: p.h_offset,
            v_offset: p.v_offset,
            gauge: p.gauge,
            show_percent_charging: p.show_percent_charging,
            multi_monitor: p.multi_monitor,
            mirrors: Vec::new(),
            size: SIZE { cx: 1, cy: 1 },
            last_pos: (i32::MIN, i32::MIN, 0, 0),
            last_tray_rect: (0, 0, 0, 0),
            last_ulw: (false, 0),
            dpi,
            font_text: make_font(px(13, dpi), 500, &["Segoe UI Variable Text", "Segoe UI"]),
            surface: (0, 0, std::ptr::null_mut(), std::ptr::null_mut(), std::ptr::null_mut()),
            canvas: Canvas::new(1, 1),
        });
        true
    }
}

unsafe fn create_tooltip(notify: HWND, wnd: HWND) -> HWND {
    let tip = CreateWindowExW(
        WS_EX_TOPMOST,
        TOOLTIPS_CLASSW,
        std::ptr::null(),
        WS_POPUP | TTS_ALWAYSTIP | TTS_NOPREFIX,
        0, 0, 0, 0,
        notify,
        std::ptr::null_mut(),
        GetModuleHandleW(std::ptr::null()),
        std::ptr::null(),
    );
    if tip.is_null() {
        return std::ptr::null_mut();
    }
    let mut title = wide("WirelessMonitor");
    let mut ti: TTTOOLINFOW = std::mem::zeroed();
    ti.cbSize = std::mem::size_of::<TTTOOLINFOW>() as u32;
    ti.uFlags = TTF_IDISHWND | TTF_SUBCLASS;
    ti.hwnd = notify;
    ti.uId = wnd as usize;
    ti.lpszText = title.as_mut_ptr();
    SendMessageW(tip, TTM_ADDTOOLW, 0, (&ti as *const TTTOOLINFOW) as isize);
    SendMessageW(tip, TTM_SETMAXTIPWIDTH, 0, 600);
    tip
}

pub fn destroy() {
    unsafe {
        if let Some(mut st) = (*std::ptr::addr_of_mut!(STATE)).take() {
            destroy_mirrors(&mut st);
            if !st.hook_loc.is_null() { UnhookWinEvent(st.hook_loc); }
            if !st.hook_reorder.is_null() { UnhookWinEvent(st.hook_reorder); }
            if !st.tip.is_null() { DestroyWindow(st.tip); }
            if !st.wnd.is_null() { DestroyWindow(st.wnd); }
            st.drop_surface();
        }
    }
}

pub fn alive() -> bool {
    state().is_some_and(|st| unsafe { !st.wnd.is_null() && GetAncestor(st.wnd, GA_PARENT) == st.taskbar })
}

pub fn set_items(items: Vec<WidgetItem>, tooltip: String) {
    let Some(st) = state() else { return };
    if st.tip_text != tooltip {
        st.tip_text = tooltip;
        unsafe { update_tip(st) };
    }
    if st.items == items {
        return;
    }
    st.items = items;
    if st.items.is_empty() {
        unsafe {
            ShowWindow(st.wnd, 0);
            for m in &st.mirrors {
                ShowWindow(m.wnd, 0);
            }
        }
        return;
    }
    paint_and_place(false);
}

pub fn apply_style(
    light: bool,
    anchor: Anchor,
    h_offset: i32,
    v_offset: i32,
    gauge: GaugeStyle,
    show_percent_charging: bool,
    multi_monitor: bool,
) {
    let Some(st) = state() else { return };
    let need_paint = st.light != light
        || st.gauge != gauge
        || st.show_percent_charging != show_percent_charging
        || st.multi_monitor != multi_monitor;
    let need_pos = st.anchor != anchor || st.h_offset != h_offset || st.v_offset != v_offset;
    st.light = light;
    st.anchor = anchor;
    st.h_offset = h_offset;
    st.v_offset = v_offset;
    st.gauge = gauge;
    st.show_percent_charging = show_percent_charging;
    st.multi_monitor = multi_monitor;
    if need_paint {
        paint_and_place(true);
    } else if need_pos {
        sync_position_and_zorder(true);
    }
}

/// 瞬时同步位置、DPI 与 Z-order（由 WinEventHook 或布局变更触发）。
pub fn sync_position_and_zorder(force: bool) {
    let Some(st) = state() else { return };
    if st.wnd.is_null() || st.items.is_empty() {
        return;
    }
    let dpi = taskbar_dpi();
    if dpi != st.dpi {
        st.rebuild_font(dpi);
        paint_and_place(true);
        return;
    }
    unsafe {
        if let Some((cx, cy, tr)) = compute_client_pos(st, st.size.cx, st.size.cy) {
            let pos = (cx, cy, st.size.cx, st.size.cy);
            let z_buried = !GetWindow(st.wnd, GW_HWNDPREV).is_null();
            if force || tr != st.last_tray_rect || pos != st.last_pos || z_buried {
                st.last_tray_rect = tr;
                st.last_pos = pos;
                SetWindowPos(
                    st.wnd,
                    HWND_TOP,
                    cx,
                    cy,
                    st.size.cx,
                    st.size.cy,
                    SWP_NOACTIVATE | SWP_SHOWWINDOW,
                );
            }
        }
    }
}

pub fn screen_rect() -> Option<(i32, i32, i32, i32)> {
    let st = state()?;
    if st.wnd.is_null() {
        return None;
    }
    unsafe {
        let mut r: RECT = std::mem::zeroed();
        (GetWindowRect(st.wnd, &mut r) != 0).then_some((r.left, r.top, r.right, r.bottom))
    }
}

#[allow(dead_code)]
pub fn diag_summary() -> String {
    let info = taskbar_info();
    match state() {
        Some(st) => {
            let vis = unsafe { IsWindowVisible(st.wnd) != 0 };
            let attached = alive();
            let rect = screen_rect();
            format!(
                "alive={attached} vis={vis} items={} dpi={} light={} ulw={} err={} pos={:?} rect={:?} tray={:?} tb={:?}",
                st.items.len(),
                st.dpi,
                st.light,
                st.last_ulw.0,
                st.last_ulw.1,
                st.last_pos,
                rect,
                st.last_tray_rect,
                info.bounds,
            )
        }
        None => format!("alive=false tb_hwnd={:?} tb_bounds={:?}", info.hwnd, info.bounds),
    }
}

unsafe fn update_tip(st: &State) {
    let mut buf = wide(&st.tip_text);
    let mut send = |tip: HWND, wnd: HWND| {
        if tip.is_null() {
            return;
        }
        let mut ti: TTTOOLINFOW = std::mem::zeroed();
        ti.cbSize = std::mem::size_of::<TTTOOLINFOW>() as u32;
        ti.hwnd = st.notify;
        ti.uId = wnd as usize;
        ti.lpszText = buf.as_mut_ptr();
        SendMessageW(tip, TTM_UPDATETIPTEXTW, 0, (&ti as *const TTTOOLINFOW) as isize);
        SendMessageW(tip, WM_SETFONT, 0, 0);
    };
    send(st.tip, st.wnd);
    for m in &st.mirrors {
        send(m.tip, m.wnd);
    }
}
