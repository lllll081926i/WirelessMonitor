//! 任务栏挂件：挂在任务栏上的一个分层子窗口。
//!
//! 完全照搬原 C++ 项目 `src/widget.cpp` 的结构：先用 `WS_POPUP` 建分层窗口，
//! 再用 `SetParent` 挂到 `Shell_TrayWnd` 下 —— 这样它永远待在任务栏内部，
//! 不会与 Win11 的隐藏图标面板（`TopLevelWindowForOverflowXamlIsland`）
//! 这些置顶窗去抢 z-order，展开/收起隐藏图标时也就不会错位或被盖住。

use windows_sys::Win32::Foundation::{GetLastError, HWND, POINT, RECT, SIZE};use windows_sys::Win32::Graphics::Gdi::{
    CreateCompatibleDC, CreateDIBSection, CreateFontW, DeleteDC, DeleteObject, GetDC,
    GetTextExtentPoint32W, ReleaseDC, ScreenToClient, SelectObject, SetBkMode, SetTextColor, TextOutW,
    BITMAPINFO, BITMAPINFOHEADER, BI_RGB, BLENDFUNCTION, DIB_RGB_COLORS, RGBQUAD,
};
use windows_sys::Win32::UI::Controls::{
    TTM_ADDTOOLW, TTM_SETMAXTIPWIDTH, TTM_UPDATETIPTEXTW, TTTOOLINFOW, TTF_IDISHWND, TTF_SUBCLASS,
    TTS_ALWAYSTIP, TTS_NOPREFIX, WM_MOUSELEAVE,
};
use windows_sys::Win32::UI::HiDpi::{GetDpiForSystem, GetDpiForWindow};
use windows_sys::Win32::UI::Input::KeyboardAndMouse::{
    TrackMouseEvent, TME_LEAVE, TRACKMOUSEEVENT,
};
use windows_sys::Win32::UI::WindowsAndMessaging::{
    CreateWindowExW, DefWindowProcW, DestroyWindow, FindWindowExW, FindWindowW, GetWindow,
    GetWindowLongPtrW, GetWindowRect, IsWindow, IsWindowVisible, LoadCursorW, PostMessageW,
    RegisterClassExW, SendMessageW, SetParent, SetWindowLongPtrW, SetWindowPos, ShowWindow,
    UpdateLayeredWindow, CS_HREDRAW, CS_VREDRAW, GW_HWNDPREV, GWL_STYLE, HWND_TOP, SWP_FRAMECHANGED, SWP_NOACTIVATE, SWP_NOMOVE, SWP_NOSIZE, SWP_SHOWWINDOW, ULW_ALPHA, WM_CLOSE,
    WM_LBUTTONUP, WM_MOUSEMOVE, WM_RBUTTONUP, WM_SETFONT, WNDCLASSEXW, WS_CHILD, WS_EX_LAYERED,
    WS_EX_NOACTIVATE, WS_EX_TOOLWINDOW, WS_EX_TOPMOST, WS_POPUP,
};

use crate::plugin::{Form, Kind};

const CLASS_NAME: &str = "WirelessMonitorWidget";

/// 任务栏上的一个条目。
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Item {
    pub kind: Kind,
    /// 图标形状（耳机还分头戴 / 入耳 / 耳麦）。
    pub form: Form,
    /// 要显示的百分比；`None` 时显示 `?`。
    pub percent: Option<u8>,
    pub charging: bool,
    /// 从来没读到过电量：整体变淡。
    pub dim: bool,
    /// 低电量：数字变红。
    pub low: bool,
}

/// 挂件的水平锚定方式。
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Anchor {
    /// 贴着通知区域左侧（默认，即右下角）。
    Tray,
    /// 贴着任务栏最左端。
    Left,
    /// 任务栏水平居中。
    Center,
}

impl Anchor {
    pub const ALL: [Anchor; 3] = [Anchor::Tray, Anchor::Left, Anchor::Center];

    pub fn from_u32(v: u32) -> Self {
        match v {
            1 => Anchor::Left,
            2 => Anchor::Center,
            _ => Anchor::Tray,
        }
    }

    pub fn to_u32(self) -> u32 {
        match self {
            Anchor::Tray => 0,
            Anchor::Left => 1,
            Anchor::Center => 2,
        }
    }

    pub fn label(self) -> &'static str {
        match self {
            Anchor::Tray => "右下角（通知区域左侧）",
            Anchor::Left => "任务栏最左端",
            Anchor::Center => "任务栏水平居中",
        }
    }
}

struct FontObj(*mut core::ffi::c_void);

impl Drop for FontObj {
    fn drop(&mut self) {
        if !self.0.is_null() {
            unsafe {
                DeleteObject(self.0);
            }
        }
    }
}

struct State {
    wnd: HWND,
    taskbar: HWND,
    tip: HWND,
    notify: HWND,
    click_msg: u32,
    light: bool,
    hover: bool,
    items: Vec<Item>,
    tip_text: String,
    anchor: Anchor,
    h_offset: i32,
    v_offset: i32,
    size: SIZE,
    /// 上一次摆好的屏幕位置与尺寸，没有变化就不动窗口（避免闪烁）。
    last_pos: (i32, i32, i32, i32),
    /// 最后一次绘制的宽度，用来判断是否需要重算位置。
    last_width: i32,
    /// 通知区域当前宽度（含「展开隐藏图标」按钮），变化时重算位置。
    tray_width: i32,
    font_icon: FontObj,
    font_text: FontObj,
    dpi: u32,
}

impl State {
    fn rebuild_fonts(&mut self) {
        let dpi = taskbar_dpi();
        if dpi == self.dpi && !self.font_icon.0.is_null() {
            return;
        }
        self.dpi = dpi;
        self.font_icon = make_font(
            px(16, dpi),
            400,
            &["Segoe Fluent Icons", "Segoe MDL2 Assets"],
        );
        self.font_text = make_font(
            px(13, dpi),
            400,
            &["Segoe UI Variable Text", "Segoe UI"],
        );
    }
}

static mut S: Option<State> = None;

fn s() -> Option<&'static mut State> {
    unsafe { (*std::ptr::addr_of_mut!(S)).as_mut() }
}

fn wide(text: &str) -> Vec<u16> {
    use std::os::windows::ffi::OsStrExt;
    std::ffi::OsStr::new(text)
        .encode_wide()
        .chain(std::iter::once(0))
        .collect()
}

#[derive(Clone, Copy, PartialEq, Eq)]
pub struct TaskbarState {
    pub hwnd: HWND,
    dpi: u32,
    bounds: (i32, i32, i32, i32),
}

pub fn taskbar_state() -> TaskbarState {
    unsafe {
        let hwnd = FindWindowW(wide("Shell_TrayWnd").as_ptr(), std::ptr::null());
        let mut bounds: RECT = std::mem::zeroed();
        let dpi = if hwnd.is_null() { 0 } else {
            GetWindowRect(hwnd, &mut bounds);
            GetDpiForWindow(hwnd)
        };
        TaskbarState { hwnd, dpi, bounds: (bounds.left, bounds.top, bounds.right, bounds.bottom) }
    }
}

fn taskbar_dpi() -> u32 {
    unsafe {
        let tb = FindWindowW(wide("Shell_TrayWnd").as_ptr(), std::ptr::null());
        if !tb.is_null() {
            let d = GetDpiForWindow(tb);
            if d != 0 {
                return d;
            }
        }
        let d = GetDpiForSystem();
        if d == 0 {
            96
        } else {
            d
        }
    }
}

fn px(v: i32, dpi: u32) -> i32 {
    (v * dpi as i32 + 48) / 96
}

#[derive(Clone, Copy)]
struct Rgb(u8, u8, u8);

fn foreground(st: &State) -> Rgb {
    if st.light {
        Rgb(0x1a, 0x1a, 0x1a)
    } else {
        Rgb(0xff, 0xff, 0xff)
    }
}

fn accent_low(st: &State) -> Rgb {
    if st.light {
        Rgb(0xc4, 0x1e, 0x28)
    } else {
        Rgb(0xff, 0x5a, 0x5a)
    }
}

fn accent_charge(st: &State) -> Rgb {
    if st.light {
        Rgb(0x00, 0x78, 0xd4)
    } else {
        Rgb(0x60, 0xcd, 0xff)
    }
}

/// 取该形状在字体里实际存在的字形。
///
/// 入耳式（`F27C`）等码位只有 Windows 11 的 Segoe Fluent Icons 才有，
/// 旧系统上会渲染成空掩膜，这里逐个候选退回到头戴 / 通用图标。
fn icon_index(st: &State, form: Form) -> usize {
    for ch in form.glyphs() {
        let idx = cache_get(&ch.to_string(), &st.font_icon);
        if cache_at(idx).w > 0 {
            return idx;
        }
    }
    cache_get("\u{E772}", &st.font_icon)
}

const BOLT: char = '\u{E945}';
const UNKNOWN: char = '\u{E996}';

// ---------------------------------------------------------------------------
// GDI
// ---------------------------------------------------------------------------

fn make_font(size_px: i32, weight: i32, faces: &[&str]) -> FontObj {
    for face in faces {
        let name = wide(face);
        let f = unsafe {
            CreateFontW(
                -size_px, 0, 0, 0, weight, 0, 0, 0,
                1, // DEFAULT_CHARSET
                0, 0,
                5, // ANTIALIASED_QUALITY
                0, name.as_ptr(),
            )
        };
        if !f.is_null() {
            return FontObj(f);
        }
    }
    FontObj(std::ptr::null_mut())
}

/// 一张灰度覆盖掩膜（已裁到墨迹边界）。
struct Mask {
    w: i32,
    h: i32,
    alpha: Vec<u8>,
}

fn render_mask(text: &str, font: &FontObj) -> Mask {
    unsafe {
        let empty = Mask {
            w: 0,
            h: 0,
            alpha: Vec::new(),
        };
        if font.0.is_null() {
            return empty;
        }
        let dc = CreateCompatibleDC(std::ptr::null_mut());
        let old_font = SelectObject(dc, font.0);

        let text_w: Vec<u16> = text.encode_utf16().collect();
        let mut size = SIZE { cx: 0, cy: 0 };
        GetTextExtentPoint32W(dc, text_w.as_ptr(), text_w.len() as i32, &mut size);
        let w = (size.cx + 8).max(1);
        let h = (size.cy + 8).max(1);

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
            SelectObject(dc, old_font);
            DeleteDC(dc);
            return empty;
        }
        let old_bmp = SelectObject(dc, bmp);
        std::ptr::write_bytes(bits as *mut u8, 0, (w * h * 4) as usize);
        SetBkMode(dc, 1); // TRANSPARENT
        SetTextColor(dc, 0x00FF_FFFF);
        TextOutW(dc, 4, 4, text_w.as_ptr(), text_w.len() as i32);

        let px_data = std::slice::from_raw_parts(bits as *const u32, (w * h) as usize);
        let (mut x0, mut y0, mut x1, mut y1) = (w, h, -1i32, -1i32);
        for y in 0..h {
            for x in 0..w {
                if px_data[(y * w + x) as usize] & 0xFF != 0 {
                    x0 = x0.min(x);
                    x1 = x1.max(x);
                    y0 = y0.min(y);
                    y1 = y1.max(y);
                }
            }
        }

        let mut mask = Mask {
            w: 0,
            h: 0,
            alpha: Vec::new(),
        };
        if x1 >= 0 {
            mask.w = x1 - x0 + 1;
            mask.h = y1 - y0 + 1;
            mask.alpha = vec![0u8; (mask.w * mask.h) as usize];
            for y in 0..mask.h {
                for x in 0..mask.w {
                    mask.alpha[(y * mask.w + x) as usize] =
                        (px_data[((y0 + y) * w + x0 + x) as usize] & 0xFF) as u8;
                }
            }
        }

        SelectObject(dc, old_bmp);
        SelectObject(dc, old_font);
        DeleteObject(bmp);
        DeleteDC(dc);
        mask
    }
}

/// 预乘 BGRA 画布。
struct Canvas {
    w: i32,
    h: i32,
    px: Vec<u32>,
}

impl Canvas {
    fn new(w: i32, h: i32) -> Self {
        Canvas {
            w,
            h,
            px: vec![0u32; (w * h).max(0) as usize],
        }
    }

    fn blend(&mut self, x: i32, y: i32, c: Rgb, a: i32) {
        if x < 0 || y < 0 || x >= self.w || y >= self.h || a <= 0 {
            return;
        }
        let a = a.min(255);
        let d = self.px[(y * self.w + x) as usize];
        let inv = 255 - a;
        let da = ((d >> 24) & 255) as i32;
        let dr = ((d >> 16) & 255) as i32;
        let dg = ((d >> 8) & 255) as i32;
        let db = (d & 255) as i32;
        let oa = a + da * inv / 255;
        let orr = c.0 as i32 * a / 255 + dr * inv / 255;
        let og = c.1 as i32 * a / 255 + dg * inv / 255;
        let ob = c.2 as i32 * a / 255 + db * inv / 255;
        self.px[(y * self.w + x) as usize] =
            ((oa as u32) << 24) | ((orr as u32) << 16) | ((og as u32) << 8) | ob as u32;
    }

    fn draw(&mut self, m: &Mask, x: i32, y: i32, c: Rgb, alpha: i32) {
        for j in 0..m.h {
            for i in 0..m.w {
                let a = m.alpha[(j * m.w + i) as usize] as i32 * alpha / 255;
                self.blend(x + i, y + j, c, a);
            }
        }
    }
}

/// 不走字体掩膜、直接矢量绘制的图形。
#[derive(Clone, Copy, PartialEq, Eq)]
enum Vector {
    /// 用字体字形掩膜。
    None,
    /// 图标库里的线性图标（鼠标/键盘/手柄/耳机…）。
    Library,
    /// 充电中的实心闪电。
    Bolt,
}

/// 布局里的一块字形。
struct Piece {
    mask_idx: usize,
    color: Rgb,
    alpha: i32,
    gap_after: i32,
    /// 这一块怎么画：字体掩膜，还是矢量绘制。
    vector: Vector,
    /// 这一块的宽度（矢量绘制用）。
    width: i32,
    /// 这一块的高度（矢量绘制用）。
    height: i32,
    /// 图标形状（`Vector::Library` 时有效）。
    form: Form,
}

/// 图标边长（dp）。
///
/// 图标库是 24×24 正方形网格，等比缩放到这个边长后居中。
const ICON_DP: i32 = 15;

/// 充电时代替百分比的实心闪电高度。
///
/// 刻意做得比设备图标（16dp）小不少，避免喧宾夺主。
const BOLT_HEIGHT_DP: i32 = 11;
/// 闪电的宽高比。
const BOLT_ASPECT: f32 = 0.62;

/// 字形掩膜缓存：同一串文字（`100%`、鼠标图标…）只渲染一次。
///
/// 每次重绘都要 5~6 张掩膜，不缓存的话每轮都要建/删 DC 与 DIB。
#[derive(Default)]
struct MaskCache {
    entries: Vec<(String, Mask)>,
}

impl MaskCache {
    fn get(&mut self, text: &str, font: &FontObj) -> usize {
        if let Some(i) = self.entries.iter().position(|(k, _)| k == text) {
            return i;
        }
        let mask = render_mask(text, font);
        self.entries.push((text.to_string(), mask));
        self.entries.len() - 1
    }

    fn at(&self, idx: usize) -> &Mask {
        &self.entries[idx].1
    }

    fn clear(&mut self) {
        self.entries.clear();
    }
}

thread_local! {
    static MASKS: std::cell::RefCell<MaskCache> = std::cell::RefCell::new(MaskCache::default());
    /// 图标掩膜缓存。图标是纯几何图形，只跟「形状 + 边长」有关，
    /// 与颜色、主题无关，所以一次光栅化可以反复用。
    static ICON_MASKS: std::cell::RefCell<Vec<(Form, i32, Mask)>> =
        std::cell::RefCell::new(Vec::new());
}

/// 取一个图标的灰度掩膜（带缓存）。
///
/// SDF 光栅化的开销跟像素数成正比，15dp@150% 只有 23×23，
/// 但徽标每次重绘都算一遗没必要 —— 缓存后重绘只做 alpha 混合。
fn icon_mask(form: Form, size: i32) -> Mask {
    ICON_MASKS.with(|c| {
        let mut c = c.borrow_mut();
        if let Some((_, _, m)) = c.iter().find(|(f, s, _)| *f == form && *s == size) {
            return Mask {
                w: m.w,
                h: m.h,
                alpha: m.alpha.clone(),
            };
        }
        let mut alpha = vec![0u8; (size * size).max(0) as usize];
        let icon = crate::icons::icon_for(form);
        crate::icons::rasterize(icon, size, size, |x, y, cover| {
            alpha[(y * size + x) as usize] = (cover * 255.0) as u8;
        });
        let mask = Mask {
            w: size,
            h: size,
            alpha,
        };
        let out = Mask {
            w: mask.w,
            h: mask.h,
            alpha: mask.alpha.clone(),
        };
        c.push((form, size, mask));
        out
    })
}

/// 取一张字形掩膜（带缓存）。
fn cache_get(text: &str, font: &FontObj) -> usize {
    MASKS.with(|c| c.borrow_mut().get(text, font))
}

fn cache_at(idx: usize) -> Mask {
    // 掩膜很小（几十字节），拷一份避免借用冲实
    MASKS.with(|c| {
        let c = c.borrow();
        let m = c.at(idx);
        Mask {
            w: m.w,
            h: m.h,
            alpha: m.alpha.clone(),
        }
    })
}

fn layout(st: &State, width: &mut i32) -> Vec<Piece> {
    let dpi = st.dpi;
    let fg = foreground(st);
    let low_color = accent_low(st);

    let mut out: Vec<Piece> = Vec::new();
    // 条目由调用方决定：一台设备都没找到时列表为空，窗口整体隐藏
    // （见 main.rs 的 redraw，此时改用托盘图标兜底）
    for (i, it) in st.items.iter().enumerate() {
        let a = if it.dim { 120 } else { 255 };
        let color = if it.low { low_color } else { fg };
        // 设备图标统一走内置图标库：比字体字形更现代，尺寸/线宽可控
        let side = px(ICON_DP, dpi);
        out.push(Piece {
            mask_idx: usize::MAX,
            color: fg,
            alpha: a,
            gap_after: px(4, dpi),
            vector: Vector::Library,
            width: side,
            height: side,
            form: it.form,
        });

        if it.charging {
            // 充电中：实心闪电直接代替百分比数字
            out.push(Piece {
                mask_idx: usize::MAX,
                color: fg,
                alpha: a,
                gap_after: 0,
                vector: Vector::Bolt,
                width: (px(BOLT_HEIGHT_DP, dpi) as f32 * BOLT_ASPECT) as i32,
                height: px(BOLT_HEIGHT_DP, dpi),
                form: it.form,
            });
        } else {
            let label = match it.percent {
                Some(p) => format!("{}%", p),
                None => "?".to_string(),
            };
            let idx = cache_get(&label, &st.font_text);
            let m = cache_at(idx);
            out.push(Piece {
                mask_idx: idx,
                color,
                alpha: a,
                gap_after: 0,
                vector: Vector::None,
                width: m.w,
                height: m.h,
                form: it.form,
            });
        }
        if let Some(last) = out.last_mut() {
            last.gap_after = if i + 1 < st.items.len() {
                px(9, dpi)
            } else {
                0
            };
        }
    }

    *width = px(8, dpi) * 2;
    for p in &out {
        *width += p.width + p.gap_after;
    }
    out
}

/// 画一个实心闪电：纯多边形，不依赖字体，能保证「实心、可黑可白」。
///
/// 形状是经典的 Z 形闪电：右上 → 左中 → 中点 → 右下 → 右中 → 左上。
fn draw_bolt(cv: &mut Canvas, x: i32, y: i32, w: i32, h: i32, color: Rgb, alpha: i32) {
    if w <= 0 || h <= 0 {
        return;
    }
    // 归一化坐标（0..1），再乘以宽高
    let pts: [(f32, f32); 6] = [
        (0.56, 0.00),
        (0.00, 0.60),
        (0.40, 0.60),
        (0.26, 1.00),
        (1.00, 0.34),
        (0.52, 0.34),
    ];
    // 扫描线多边形填充（奇偶规则）
    for row in 0..h {
        let fy = (row as f32 + 0.5) / h as f32;
        let mut xs: Vec<f32> = Vec::with_capacity(4);
        for i in 0..pts.len() {
            let (x0, y0) = pts[i];
            let (x1, y1) = pts[(i + 1) % pts.len()];
            if (y0 <= fy) != (y1 <= fy) {
                let t = (fy - y0) / (y1 - y0);
                xs.push(x0 + t * (x1 - x0));
            }
        }
        xs.sort_by(|a, b| a.partial_cmp(b).unwrap_or(std::cmp::Ordering::Equal));
        let mut i = 0;
        while i + 1 < xs.len() {
            let xa = (xs[i] * w as f32).round() as i32;
            let xb = (xs[i + 1] * w as f32).round() as i32;
            for px_x in xa..xb.max(xa + 1) {
                cv.blend(x + px_x, y + row, color, alpha);
            }
            i += 2;
        }
    }
}

fn paint() {
    let Some(st) = s() else { return };
    if st.wnd.is_null() {
        return;
    }
    unsafe {
        let bar_h = {
            let mut rc: RECT = std::mem::zeroed();
            let tb = FindWindowW(wide("Shell_TrayWnd").as_ptr(), std::ptr::null());
            if tb.is_null() || GetWindowRect(tb, &mut rc) == 0 {
                px(48, st.dpi)
            } else {
                rc.bottom - rc.top
            }
        };
        let height = bar_h;

        let mut width = 0;
        let pieces = layout(st, &mut width);
        crate::log(&format!(
            "paint: dpi={} items={} width={} height={} light={}",
            st.dpi,
            st.items.len(),
            width,
            height,
            st.light
        ));
        if width <= 0 || height <= 0 {
            return;
        }

        let mut cv = Canvas::new(width, height);
        // 底层铺 alpha=1 的底色：分层窗口默认对完全透明像素做点击穿透，
        // 不铺底的话鼠标点不中挂件，右键菜单也弹不出来。
        for p in cv.px.iter_mut() {
            *p = 0x0100_0000;
        }
        if st.hover {
            let inset = px(4, st.dpi);
            let r = px(4, st.dpi);
            let hc = if st.light { Rgb(0, 0, 0) } else { Rgb(255, 255, 255) };
            let ha = if st.light { 20 } else { 26 };
            for y in inset..(height - inset) {
                for x in 0..width {
                    let dx = if x < r {
                        r - x
                    } else if x >= width - r {
                        x - (width - r - 1)
                    } else {
                        0
                    };
                    let dy = if y < inset + r {
                        inset + r - y
                    } else if y >= height - inset - r {
                        y - (height - inset - r - 1)
                    } else {
                        0
                    };
                    if dx * dx + dy * dy <= r * r {
                        cv.blend(x, y, hc, ha);
                    }
                }
            }
        }

        let mut x = px(8, st.dpi);
        for p in &pieces {
            let top = (height - p.height) / 2;
            match p.vector {
                Vector::Bolt => draw_bolt(&mut cv, x, top, p.width, p.height, p.color, p.alpha),
                Vector::Library => {
                    let mask = icon_mask(p.form, p.width);
                    cv.draw(&mask, x, top, p.color, p.alpha);
                }
                Vector::None => {
                    let mask = cache_at(p.mask_idx);
                    cv.draw(&mask, x, (height - mask.h) / 2, p.color, p.alpha);
                }
            }
            x += p.width + p.gap_after;
        }

        let screen = GetDC(std::ptr::null_mut());
        let mem = CreateCompatibleDC(screen);
        let mut bi: BITMAPINFO = std::mem::zeroed();
        bi.bmiHeader = BITMAPINFOHEADER {
            biSize: std::mem::size_of::<BITMAPINFOHEADER>() as u32,
            biWidth: width,
            biHeight: -height,
            biPlanes: 1,
            biBitCount: 32,
            biCompression: BI_RGB,
            ..std::mem::zeroed()
        };
        bi.bmiColors = [RGBQUAD::default()];
        let mut bits: *mut core::ffi::c_void = std::ptr::null_mut();
        let bmp = CreateDIBSection(mem, &bi, DIB_RGB_COLORS, &mut bits, std::ptr::null_mut(), 0);
        if !bmp.is_null() && !bits.is_null() {
            std::ptr::copy_nonoverlapping(
                cv.px.as_ptr() as *const u8,
                bits as *mut u8,
                (width * height * 4) as usize,
            );
            let old = SelectObject(mem, bmp);
            st.size = SIZE {
                cx: width,
                cy: height,
            };
            let size = SIZE {
                cx: width,
                cy: height,
            };
            let src = POINT { x: 0, y: 0 };
            let blend = BLENDFUNCTION {
                BlendOp: 0, // AC_SRC_OVER
                BlendFlags: 0,
                SourceConstantAlpha: 255,
                AlphaFormat: 1, // AC_SRC_ALPHA
            };
            let ok = UpdateLayeredWindow(
                st.wnd,
                screen,
                std::ptr::null(),
                &size,
                mem,
                &src,
                0,
                &blend,
                ULW_ALPHA,
            );
            if ok == 0 {
                crate::log(&format!(
                    "paint: UpdateLayeredWindow 失败 err={}",
                    GetLastError()
                ));
            }
            SelectObject(mem, old);
            DeleteObject(bmp);
        }
        DeleteDC(mem);
        ReleaseDC(std::ptr::null_mut(), screen);
    }
}

// ---------------------------------------------------------------------------
// 窗口过程
// ---------------------------------------------------------------------------

unsafe extern "system" fn widget_proc(h: HWND, msg: u32, wp: usize, lp: isize) -> isize {
    match msg {
        WM_MOUSEMOVE => {
            if let Some(st) = s() {
                if !st.hover {
                    st.hover = true;
                    let mut t = TRACKMOUSEEVENT {
                        cbSize: std::mem::size_of::<TRACKMOUSEEVENT>() as u32,
                        dwFlags: TME_LEAVE,
                        hwndTrack: h,
                        dwHoverTime: 0,
                    };
                    TrackMouseEvent(&mut t);
                    paint();
                }
            }
            0
        }
        WM_MOUSELEAVE => {
            if let Some(st) = s() {
                st.hover = false;
                paint();
            }
            0
        }
        WM_LBUTTONUP | WM_RBUTTONUP => {
            if let Some(st) = s() {
                if !st.notify.is_null() {
                    PostMessageW(st.notify, st.click_msg, 0, 0);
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

pub fn create(
    notify: HWND,
    click_msg: u32,
    light: bool,
    anchor: Anchor,
    h_offset: i32,
    v_offset: i32,
) -> bool {
    destroy();

    let dpi = taskbar_dpi();
    crate::log(&format!("widget: create dpi={} light={}", dpi, light));
    let class = wide(CLASS_NAME);
    let hinst =
        unsafe { windows_sys::Win32::System::LibraryLoader::GetModuleHandleW(std::ptr::null()) };

    unsafe {
        let taskbar = ready_taskbar();
        if taskbar.is_null() {
            return false;
        }
        // 竖排任务栏（左右停靠）没有横向空间，挂件退回托盘图标模式
        if !horizontal_taskbar() {
            crate::log("widget: 任务栏竖排，改用托盘图标");
            return false;
        }

        let mut wc: WNDCLASSEXW = std::mem::zeroed();
        wc.cbSize = std::mem::size_of::<WNDCLASSEXW>() as u32;
        wc.style = CS_HREDRAW | CS_VREDRAW;
        wc.lpfnWndProc = Some(widget_proc);
        wc.hInstance = hinst;
        wc.hCursor = LoadCursorW(std::ptr::null_mut(), 32512u16 as *const u16);
        wc.lpszClassName = class.as_ptr();
        if RegisterClassExW(&wc) == 0 && GetLastError() != 1410 {
            crate::log(&format!(
                "widget: RegisterClassExW 失败 err={}",
                GetLastError()
            ));
            return false;
        }

        let wnd = CreateWindowExW(
            WS_EX_LAYERED | WS_EX_NOACTIVATE | WS_EX_TOOLWINDOW,
            class.as_ptr(),
            wide("").as_ptr(),
            WS_POPUP,
            0,
            0,
            1,
            1,
            std::ptr::null_mut(),
            std::ptr::null_mut(),
            hinst,
            std::ptr::null(),
        );
        if wnd.is_null() {
            crate::log(&format!(
                "widget: CreateWindowExW 失败 err={}",
                GetLastError()
            ));
            return false;
        }

        // 挂到任务栏下面：这样它的 z-order 完全由任务栏决定，
        // 不会和 Win11 的隐藏图标面板这些顶层窗抢层级。
        // 先 SetParent 再改成 CHILD 样式，避免分层子窗口的兼容问题。
        if !attach_to_taskbar(wnd, taskbar) {
            DestroyWindow(wnd);
            return false;
        }
        let style = GetWindowLongPtrW(wnd, GWL_STYLE) as u32;
        SetWindowLongPtrW(
            wnd,
            GWL_STYLE,
            ((style & !(WS_POPUP as u32)) | WS_CHILD as u32) as isize,
        );
        SetWindowPos(
            wnd,
            std::ptr::null_mut(),
            0,
            0,
            0,
            0,
            SWP_NOACTIVATE | SWP_NOMOVE | SWP_NOSIZE | SWP_FRAMECHANGED,
        );

        let state = State {
            wnd,
            taskbar,
            tip: std::ptr::null_mut(),
            notify,
            click_msg,
            light,
            hover: false,
            items: Vec::new(),
            tip_text: String::new(),
            anchor,
            h_offset,
            v_offset,
            size: SIZE { cx: 1, cy: 1 },
            last_pos: (i32::MIN, i32::MIN, 0, 0),
            last_width: -1,
            tray_width: -1,
            font_icon: make_font(
                px(16, dpi),
                400,
                &["Segoe Fluent Icons", "Segoe MDL2 Assets"],
            ),
            font_text: make_font(
                px(13, dpi),
                400,
                &["Segoe UI Variable Text", "Segoe UI"],
            ),
            dpi,
        };
        let tip = create_tooltip(notify, wnd);
        *std::ptr::addr_of_mut!(S) = Some(state);
        if let Some(st) = s() {
            st.tip = tip;
        }

        paint();
        reposition();
        ShowWindow(wnd, 4); // SW_SHOWNOACTIVATE
        true
    }
}

unsafe fn create_tooltip(notify: HWND, wnd: HWND) -> HWND {
    use windows_sys::Win32::UI::Controls::TOOLTIPS_CLASSW;
    let tip = CreateWindowExW(
        WS_EX_TOPMOST,
        TOOLTIPS_CLASSW,
        std::ptr::null(),
        WS_POPUP | TTS_ALWAYSTIP | TTS_NOPREFIX,
        0,
        0,
        0,
        0,
        notify,
        std::ptr::null_mut(),
        windows_sys::Win32::System::LibraryLoader::GetModuleHandleW(std::ptr::null()),
        std::ptr::null(),
    );
    if tip.is_null() {
        return std::ptr::null_mut();
    }
    let mut title = wide("无线设备电量");
    let mut ti: TTTOOLINFOW = std::mem::zeroed();
    ti.cbSize = std::mem::size_of::<TTTOOLINFOW>() as u32;
    ti.uFlags = TTF_IDISHWND | TTF_SUBCLASS;
    ti.hwnd = notify;
    ti.uId = wnd as usize;
    ti.lpszText = title.as_mut_ptr();
    SendMessageW(tip, TTM_ADDTOOLW, 0, &ti as *const TTTOOLINFOW as isize);
    SendMessageW(tip, TTM_SETMAXTIPWIDTH, 0, 600);
    tip
}

pub fn destroy() {
    unsafe {
        let taken = (*std::ptr::addr_of_mut!(S)).take();
        if let Some(state) = taken {
            if !state.tip.is_null() {
                DestroyWindow(state.tip);
            }
            if !state.wnd.is_null() {
                DestroyWindow(state.wnd);
            }
        }
    }
}

unsafe fn ready_taskbar() -> HWND {
    let taskbar = taskbar_state();
    let (left, top, right, bottom) = taskbar.bounds;
    if taskbar.hwnd.is_null() || right <= left || bottom <= top || IsWindowVisible(taskbar.hwnd) == 0 {
        return std::ptr::null_mut();
    }
    taskbar.hwnd
}

unsafe fn attach_to_taskbar(wnd: HWND, taskbar: HWND) -> bool {
    use windows_sys::Win32::Foundation::SetLastError;
    SetLastError(0);
    SetParent(wnd, taskbar);
    let error = GetLastError();
    if !is_attached(wnd, taskbar) {
        crate::log(&format!("widget: 挂载任务栏失败 err={}", error));
        return false;
    }
    true
}

unsafe fn is_attached(wnd: HWND, taskbar: HWND) -> bool {
    use windows_sys::Win32::UI::WindowsAndMessaging::{GetAncestor, GA_PARENT};
    !wnd.is_null() && GetAncestor(wnd, GA_PARENT) == taskbar
}

pub fn alive() -> bool {
    s().is_some_and(|st| unsafe { is_attached(st.wnd, st.taskbar) })
}

/// 更新条目与悬停提示。
///
/// 条目为空（用户在菜单里把设备全关掉）时把挂件整个隐藏，任务栏上什么都不留。
pub fn set_items(items: Vec<Item>, tooltip: String) {
    let Some(st) = s() else { return };
    if st.tip_text != tooltip {
        st.tip_text = tooltip;
        unsafe { update_tip() };
    }
    if st.items == items {
        return;
    }
    st.items = items;
    if st.items.is_empty() {
        unsafe {
            ShowWindow(st.wnd, 0); // SW_HIDE
        }
        return;
    }
    paint();
    reposition();
    unsafe {
        ShowWindow(st.wnd, 4); // SW_SHOWNOACTIVATE
    }
}

pub fn set_theme(light: bool) {
    if let Some(st) = s() {
        st.light = light;
        // 掩膜是白字灰度图，与主题无关；只是颜色变量变了，不需要清缓存
        paint();
    }
}

pub fn set_anchor(anchor: Anchor) {
    if let Some(st) = s() {
        st.anchor = anchor;
        reposition();
    }
}

pub fn set_h_offset(offset: i32) {
    if let Some(st) = s() {
        st.h_offset = offset;
        reposition();
    }
}

pub fn set_v_offset(offset: i32) {
    if let Some(st) = s() {
        st.v_offset = offset;
        reposition();
    }
}

unsafe fn update_tip() {
    let Some(st) = s() else { return };
    if st.tip.is_null() {
        return;
    }
    let mut buf: Vec<u16> = st.tip_text.encode_utf16().chain(std::iter::once(0)).collect();
    let mut ti: TTTOOLINFOW = std::mem::zeroed();
    ti.cbSize = std::mem::size_of::<TTTOOLINFOW>() as u32;
    ti.hwnd = st.notify;
    ti.uId = st.wnd as usize;
    ti.lpszText = buf.as_mut_ptr();
    SendMessageW(
        st.tip,
        TTM_UPDATETIPTEXTW,
        0,
        &ti as *const TTTOOLINFOW as isize,
    );
    SendMessageW(st.tip, WM_SETFONT, 0, 0);
}

/// 按当前锚点与偏移，把挂件摆到任务栏上。
pub fn reposition() {
    let Some(st) = s() else { return };
    if st.wnd.is_null() {
        return;
    }
    unsafe {
        let tb = FindWindowW(wide("Shell_TrayWnd").as_ptr(), std::ptr::null());
        if tb.is_null() {
            return;
        }
        let mut bar: RECT = std::mem::zeroed();
        if GetWindowRect(tb, &mut bar) == 0 {
            return;
        }
        let tray = FindWindowExW(
            tb,
            std::ptr::null_mut(),
            wide("TrayNotifyWnd").as_ptr(),
            std::ptr::null(),
        );
        let mut tr: RECT = std::mem::zeroed();
        if tray.is_null() || GetWindowRect(tray, &mut tr) == 0 {
            tr = RECT {
                left: bar.right,
                top: bar.top,
                right: bar.right,
                bottom: bar.bottom,
            };
        }

        let dpi = st.dpi;
        let base_left = match st.anchor {
            Anchor::Tray => tr.left - st.size.cx - px(2, dpi),
            Anchor::Left => bar.left + px(4, dpi),
            Anchor::Center => bar.left + (bar.right - bar.left - st.size.cx) / 2,
        };
        let left = base_left + px(st.h_offset, dpi);
        let bar_h = bar.bottom - bar.top;
        let centered = bar.top + (bar_h - st.size.cy) / 2;
        let max_top = (bar.bottom - st.size.cy).max(bar.top);
        let top = (centered + px(st.v_offset, dpi)).clamp(bar.top, max_top);

        // 子窗口坐标是任务栏客户区的，不是屏幕坐标
        let mut origin = POINT {
            x: bar.left,
            y: bar.top,
        };
        ScreenToClient(tb, &mut origin);
        let x = left - bar.left + origin.x;
        let y = top - bar.top + origin.y;

        let pos = (x, y, st.size.cx, st.size.cy);
        if pos == st.last_pos && IsWindowVisible(st.wnd) != 0 {
            return;
        }
        st.last_pos = pos;
        SetWindowPos(
            st.wnd,
            HWND_TOP,
            x,
            y,
            st.size.cx,
            st.size.cy,
            SWP_NOACTIVATE | SWP_SHOWWINDOW,
        );
    }
}

/// 通知区域（含「展开隐藏图标」按钮）的宽度变了就重算位置。
///
/// 这个函数由 UI 线程每 1 秒调一次，只在宽度真的变化时才 SetWindowPos，
/// 平时完全不动窗口，所以不会有可见的抖动。
pub fn follow_tray_width() {
    let Some(st) = s() else { return };
    if st.wnd.is_null() {
        return;
    }
    unsafe {
        let tb = FindWindowW(wide("Shell_TrayWnd").as_ptr(), std::ptr::null());
        if tb.is_null() {
            return;
        }
        let tray = FindWindowExW(
            tb,
            std::ptr::null_mut(),
            wide("TrayNotifyWnd").as_ptr(),
            std::ptr::null(),
        );
        if tray.is_null() {
            return;
        }
        let mut tr: RECT = std::mem::zeroed();
        if GetWindowRect(tray, &mut tr) == 0 {
            return;
        }
        let width = tr.right - tr.left;
        if width == st.tray_width {
            return;
        }
        st.tray_width = width;
        st.last_pos = (i32::MIN, i32::MIN, 0, 0);
        reposition();
    }
}

/// 只重新声明置顶层级，不移动也不重画。
///
/// 挂件现在是任务栏的子窗口，层级天然在任务栏内，
/// 只需要在极端情况（被任务栏自己的内容盖住）把它提到最上面。
pub fn keep_on_top() {
    let Some(st) = s() else { return };
    if st.wnd.is_null() {
        return;
    }
    unsafe {
        if GetWindow(st.wnd, GW_HWNDPREV).is_null() {
            return;
        }
        SetWindowPos(
            st.wnd,
            HWND_TOP,
            0,
            0,
            0,
            0,
            SWP_NOACTIVATE | SWP_NOMOVE | SWP_NOSIZE,
        );
    }
}

/// 任务栏重建（Explorer 重启）后，把挂件重新挂上去。
pub fn rebuild_if_needed() {
    let Some(st) = s() else { return };
    unsafe {
        let tb = FindWindowW(wide("Shell_TrayWnd").as_ptr(), std::ptr::null());
        if tb.is_null() {
            return;
        }
        if IsWindow(st.wnd) == 0 {
            // 窗口已经随 Explore 一起没了，交给上层重建
            let notify = st.notify;
            let click = st.click_msg;
            let light = st.light;
            let anchor = st.anchor;
            let h = st.h_offset;
            let v = st.v_offset;
            destroy();
            create(notify, click, light, anchor, h, v);
            return;
        }
        st.last_pos = (i32::MIN, i32::MIN, 0, 0);
    }
}

/// 显示器 / DPI 变化后重新排版与绘制。
pub fn refresh_layout() {
    let Some(st) = s() else { return };
    st.dpi = 0; // 强制重建字体
    st.rebuild_fonts();
    // 字号变了，字形掩膜全部作废
    MASKS.with(|c| c.borrow_mut().clear());
    st.last_pos = (i32::MIN, i32::MIN, 0, 0);
    paint();
    reposition();
}

/// 挂件在屏幕上的矩形（左, 上, 右, 下）；挂件不在时返回 None。
pub fn screen_rect() -> Option<(i32, i32, i32, i32)> {
    let st = s()?;
    if st.wnd.is_null() {
        return None;
    }
    unsafe {
        let mut r: RECT = std::mem::zeroed();
        if GetWindowRect(st.wnd, &mut r) == 0 {
            return None;
        }
        Some((r.left, r.top, r.right, r.bottom))
    }
}

/// 任务栏是否横向（纵向时挂件不可用）。
pub fn horizontal_taskbar() -> bool {
    unsafe {
        let tb = FindWindowW(wide("Shell_TrayWnd").as_ptr(), std::ptr::null());
        if tb.is_null() {
            return false;
        }
        let mut r: RECT = std::mem::zeroed();
        if GetWindowRect(tb, &mut r) == 0 {
            return false;
        }
        r.bottom - r.top <= r.right - r.left
    }
}
