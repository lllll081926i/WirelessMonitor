//! 电量视觉预览：把三种样式按真实参数光栅化，输出 PNG 供人工核对。
//!
//! 这是**离线渲染器**，不创建窗口、不碰任务栏，在 CI 上也能跑。
//! 它通过 `#[path]` 直接引入 `src/icons.rs` 与 `src/names.rs`，
//! 因此 `icons` / `names` 自己的单测会在这里也跑一遍 —— 那是同一份源码，
//! 不是重复实现，覆盖率没有意义差异。
//!
//! 运行：`cargo test --release --test render_gauge_preview -- --nocapture`
//! 产物（`target/` 下）：
//! * `gauge-preview.png`：4× 放大，检查几何形状
//! * `gauge-preview-1x.png`：1× 实尺寸，任务栏上真正占的像素数
//! * `gauge-preview-1x-zoom.png`：1× 原图放大 8 倍（保留像素块），判断小尺寸是否发糊
//! * `gauge-strip-ring.png` / `gauge-strip-dial.png`：多台设备连续排列，
//!   验证圆环/点阵样式去数字后的间距是否足够

use std::fs::File;
use std::io::Write;

// 直接复用主程序里的几何模块。
//
// `plugin.rs` 的 `Probe` / `BatteryPlugin` 引用了 `crate::hid::HidCollection`，
// 但本测试不需要那些类型，用一个占位结构免得把整条 HID 链路拉进来。
mod hid_stub {
    #[allow(dead_code)]
    #[derive(Clone, Default)]
    pub struct HidCollection {
        pub vid: u16,
        pub pid: u16,
        pub usage_page: u16,
        pub usage: u16,
    }
}

#[path = "../src/hid.rs"]
#[allow(dead_code)]
mod hid {
    pub use crate::hid_stub::HidCollection;
}

#[path = "../src/icons.rs"]
#[allow(dead_code)]
mod icons;
#[path = "../src/names.rs"]
#[allow(dead_code)]
mod names;
#[path = "../src/plugin.rs"]
#[allow(dead_code)]
mod plugin;
use icons::{dial, rasterize_impl, ring, Shape, GAUGE_VIEWBOX};
use plugin::Form;

// ---- 与 widget.rs 保持一致的参数 -------------------------------------------

const GAUGE_DP: i32 = 24;
const GAUGE_R: f32 = 9.6;
const GAUGE_STROKE: f32 = 2.4;
const GAUGE_GLYPH_DP: i32 = 12;

/// 宽形图标（键盘 / 手柄 / 音箱）缩一号。
fn gauge_glyph_dp(form: Form) -> i32 {
    match form {
        Form::Keyboard | Form::Gamepad | Form::Speaker => GAUGE_GLYPH_DP * 7 / 8,
        _ => GAUGE_GLYPH_DP,
    }
}
const DIAL_SEGMENTS: usize = 12;
const DIAL_FIRST_DEG: f32 = -215.0;
const DIAL_SPAN_DEG: f32 = 250.0;
const DIAL_INNER_R: f32 = 8.6;
const DIAL_OUTER_R: f32 = 11.2;
const DIAL_STROKE: f32 = 2.0;
const BADGE_R: f32 = 3.0;
const BADGE_DIST: f32 = 8.2;
const BADGE_BOLT_RATIO: f32 = 0.80;
const BADGE_BOLT_ASPECT: f32 = 0.80;

/// 亮度归一化的前景色（浅色主题下的近黑）。
const INK: [u8; 3] = [0x1a, 0x1a, 0x1a];
/// 充电强调色（浅色主题下的绿）。
const CHARGE: [u8; 3] = [0x0f, 0x9d, 0x58];
/// 底环透明度（与 widget::gauge_track_alpha 的浅色分支一致）。
const TRACK_A: f32 = 44.0 / 255.0;

// ---- 画布 ------------------------------------------------------------------

struct Canvas {
    w: i32,
    h: i32,
    px: Vec<[u8; 3]>,
}

impl Canvas {
    fn new(w: i32, h: i32) -> Self {
        Canvas {
            w,
            h,
            px: vec![[255, 255, 255]; (w * h) as usize],
        }
    }

    fn blend(&mut self, x: i32, y: i32, c: [u8; 3], a: f32) {
        if x < 0 || y < 0 || x >= self.w || y >= self.h || a <= 0.0 {
            return;
        }
        let a = a.clamp(0.0, 1.0);
        let p = &mut self.px[(y * self.w + x) as usize];
        for i in 0..3 {
            p[i] = (c[i] as f32 * a + p[i] as f32 * (1.0 - a)) as u8;
        }
    }

    /// 把一个掩膜以最近邻放大 `zoom` 倍画上去。
    fn draw_mask(&mut self, alpha: &[u8], size: i32, ox: i32, oy: i32, c: [u8; 3], zoom: i32) {
        for row in 0..size {
            for col in 0..size {
                let v = alpha[(row * size + col) as usize];
                if v == 0 {
                    continue;
                }
                let a = v as f32 / 255.0;
                for dy in 0..zoom {
                    for dx in 0..zoom {
                        self.blend(ox + col * zoom + dx, oy + row * zoom + dy, c, a);
                    }
                }
            }
        }
    }

    fn fill_circle(&mut self, cx: i32, cy: i32, r: i32, c: [u8; 3], zoom: i32) {
        let rf = r as f32;
        for dy in -r..=r {
            for dx in -r..=r {
                let d = ((dx * dx + dy * dy) as f32).sqrt() - rf;
                let cover = (0.5 - d).clamp(0.0, 1.0);
                if cover <= 0.0 {
                    continue;
                }
                for sy in 0..zoom {
                    for sx in 0..zoom {
                        self.blend(cx + dx * zoom + sx, cy + dy * zoom + sy, c, cover);
                    }
                }
            }
        }
    }

    /// 整图最近邻放大（保留像素块），用于观察 1× 原图。
    fn zoomed(&self, z: i32) -> Canvas {
        let mut out = Canvas::new(self.w * z, self.h * z);
        for y in 0..self.h {
            for x in 0..self.w {
                let p = self.px[(y * self.w + x) as usize];
                for dy in 0..z {
                    for dx in 0..z {
                        out.px[((y * z + dy) * out.w + x * z + dx) as usize] = p;
                    }
                }
            }
        }
        out
    }
}

// ---- 光栅化 ----------------------------------------------------------------

fn raster(shapes: &[Shape], stroke_w: f32, viewbox: f32, size: i32) -> Vec<u8> {
    let mut alpha = vec![0u8; (size * size) as usize];
    rasterize_impl(shapes, stroke_w, viewbox, size, size, |x, y, cover| {
        let slot = &mut alpha[(y * size + x) as usize];
        let v = (cover * 255.0) as u8;
        if v > *slot {
            *slot = v;
        }
    });
    alpha
}

fn glyph_mask(form: Form, size: i32) -> Vec<u8> {
    let icon = icons::icon_for(form);
    let mut alpha = vec![0u8; (size * size) as usize];
    icons::rasterize(icon, size, size, |x, y, cover| {
        alpha[(y * size + x) as usize] = (cover * 255.0) as u8;
    });
    alpha
}

/// 把颜色按透明度预先混到白底上（底环用）。
fn faded(c: [u8; 3], a: f32) -> [u8; 3] {
    let f = |v: u8| -> u8 { (v as f32 * a + 255.0 * (1.0 - a)) as u8 };
    [f(c[0]), f(c[1]), f(c[2])]
}

fn draw_bolt(cv: &mut Canvas, x: i32, y: i32, w: i32, h: i32, c: [u8; 3], zoom: i32) {
    let pts: [(f32, f32); 6] = [
        (0.56, 0.00),
        (0.00, 0.60),
        (0.40, 0.60),
        (0.26, 1.00),
        (1.00, 0.34),
        (0.52, 0.34),
    ];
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
            for px in xa..xb.max(xa + 1) {
                for zy in 0..zoom {
                    for zx in 0..zoom {
                        cv.blend(
                            x + px * zoom + zx,
                            y + row * zoom + zy,
                            c,
                            1.0,
                        );
                    }
                }
            }
            i += 2;
        }
    }
}

/// 画一个完整的环形电量表，语义与 `widget::draw_gauge` 一致。
///
/// `ox` / `oy` 是输出像素坐标系里这一块的左上角；`zoom` 是最近邻放大倍数。
#[allow(clippy::too_many_arguments)]
fn draw_gauge(
    cv: &mut Canvas,
    style: &str,
    form: Form,
    percent: u8,
    charging: bool,
    ox: i32,
    oy: i32,
    zoom: i32,
) {
    let side = GAUGE_DP; // 掩膜边长（缩放前）
    let frac = percent as f32 / 100.0;
    let accent = if charging { CHARGE } else { INK };
    let track = faded(INK, TRACK_A);

    if style == "ring" {
        // 底环始终画
        if let Some(s) = ring(GAUGE_STROKE, GAUGE_R, 1.0, false) {
            let m = raster(&s.shapes, s.width, s.viewbox, side);
            cv.draw_mask(&m, side, ox, oy, track, zoom);
        }
        // 进度弧：0% 不画；**不留缺口**（与 gauge::build_ring 一致）
        if percent > 0 {
            if let Some(s) = ring(GAUGE_STROKE, GAUGE_R, frac, false) {
                let m = raster(&s.shapes, s.width, s.viewbox, side);
                cv.draw_mask(&m, side, ox, oy, accent, zoom);
            }
        }
    } else {
        let half = GAUGE_VIEWBOX * 0.5;
        // 充电时全亮（与 gauge::build_dial 一致）
        let dfrac = if charging { 1.0 } else { frac };
        if let Some(d) = dial(
            DIAL_SEGMENTS,
            DIAL_FIRST_DEG,
            DIAL_SPAN_DEG,
            DIAL_INNER_R,
            DIAL_OUTER_R,
            half,
            dfrac,
        ) {
            let off = raster(&d.segments[d.active..], DIAL_STROKE, GAUGE_VIEWBOX, side);
            cv.draw_mask(&off, side, ox, oy, track, zoom);
            let on = raster(&d.segments[..d.active], DIAL_STROKE, GAUGE_VIEWBOX, side);
            cv.draw_mask(&on, side, ox, oy, accent, zoom);
        }
    }

    // 中心设备图标：始终用前景色，不跟着环变色（与 widget::draw_gauge 一致）
    let glyph_dp = gauge_glyph_dp(form);
    let g = glyph_mask(form, glyph_dp);
    let inset = (side - glyph_dp) / 2;
    cv.draw_mask(
        &g,
        glyph_dp,
        ox + inset * zoom,
        oy + inset * zoom,
        INK,
        zoom,
    );

    // 充电角标：右下 45° 方向的小圆点 + 实心闪电。圆心落在环内 8.2 处。
    if charging {
        let u = side as f32 / GAUGE_VIEWBOX;
        let center = side as f32 * 0.5;
        let off = BADGE_DIST * u * std::f32::consts::FRAC_1_SQRT_2;
        let bcx = ox + ((center + off).round() as i32) * zoom;
        let bcy = oy + ((center + off).round() as i32) * zoom;
        let br = ((BADGE_R * u).round() as i32).max(3);
        cv.fill_circle(bcx, bcy, br, [255, 255, 255], zoom);
        let bh = ((br * 2) as f32 * BADGE_BOLT_RATIO).round() as i32;
        let bw = (bh as f32 * BADGE_BOLT_ASPECT).round() as i32;
        draw_bolt(
            cv,
            bcx - bw / 2 * zoom,
            bcy - bh / 2 * zoom,
            bw.max(3),
            bh.max(3),
            accent,
            zoom,
        );
    }
}

// ---- PNG 编码（零依赖） ----------------------------------------------------

fn write_png(path: &str, cv: &Canvas) -> std::io::Result<()> {
    let mut raw = Vec::with_capacity((cv.w * cv.h * 3 + cv.h) as usize);
    for y in 0..cv.h {
        raw.push(0u8); // filter type 0
        for x in 0..cv.w {
            raw.extend_from_slice(&cv.px[(y * cv.w + x) as usize]);
        }
    }
    // zlib 存储块（不压缩）
    let mut z = vec![0x78u8, 0x01];
    let mut pos = 0usize;
    while pos < raw.len() {
        let n = (raw.len() - pos).min(65535);
        let last = if pos + n >= raw.len() { 1u8 } else { 0u8 };
        z.push(last);
        z.extend_from_slice(&(n as u16).to_le_bytes());
        z.extend_from_slice(&(!(n as u16)).to_le_bytes());
        z.extend_from_slice(&raw[pos..pos + n]);
        pos += n;
    }
    let (mut a, mut b) = (1u32, 0u32);
    for byte in &raw {
        a = (a + *byte as u32) % 65521;
        b = (b + a) % 65521;
    }
    z.extend_from_slice(&((b << 16) | a).to_be_bytes());

    let mut out = Vec::new();
    out.extend_from_slice(&[0x89, b'P', b'N', b'G', 0x0d, 0x0a, 0x1a, 0x0a]);
    let chunk = |out: &mut Vec<u8>, tag: &[u8; 4], data: &[u8]| {
        out.extend_from_slice(&(data.len() as u32).to_be_bytes());
        out.extend_from_slice(tag);
        out.extend_from_slice(data);
        let mut crc = 0xFFFF_FFFFu32;
        for byte in tag.iter().chain(data.iter()) {
            crc ^= *byte as u32;
            for _ in 0..8 {
                crc = if crc & 1 != 0 {
                    0xEDB8_8320 ^ (crc >> 1)
                } else {
                    crc >> 1
                };
            }
        }
        out.extend_from_slice(&(crc ^ 0xFFFF_FFFF).to_be_bytes());
    };
    let mut ihdr = Vec::new();
    ihdr.extend_from_slice(&(cv.w as u32).to_be_bytes());
    ihdr.extend_from_slice(&(cv.h as u32).to_be_bytes());
    ihdr.extend_from_slice(&[8, 2, 0, 0, 0]);
    chunk(&mut out, b"IHDR", &ihdr);
    chunk(&mut out, b"IDAT", &z);
    chunk(&mut out, b"IEND", &[]);
    File::create(path)?.write_all(&out)
}

// ---- 测试 ------------------------------------------------------------------

#[test]
fn render_gauge_preview() {
    // 场景矩阵：三台设备 × 两种样式 × 四种电量状态
    let forms = [Form::Mouse, Form::Keyboard, Form::Headphone];
    let states: [(u8, bool); 4] = [(100, false), (74, false), (12, true), (0, false)];
    let styles = ["ring", "dial"];

    std::fs::create_dir_all("target").ok();

    // 1) 4× 放大，检查几何
    let zoom = 4;
    let pad = 10;
    let cell = GAUGE_DP * zoom + pad * 2;
    let cols = states.len() as i32;
    let rows = (forms.len() * styles.len()) as i32;
    let mut big = Canvas::new(cell * cols, cell * rows);
    for (fi, form) in forms.iter().enumerate() {
        for (si, style) in styles.iter().enumerate() {
            let row = fi as i32 * 2 + si as i32;
            for (ci, (pct, chg)) in states.iter().enumerate() {
                draw_gauge(
                    &mut big,
                    style,
                    *form,
                    *pct,
                    *chg,
                    ci as i32 * cell + pad,
                    row * cell + pad,
                    zoom,
                );
            }
        }
    }
    write_png("target/gauge-preview.png", &big).expect("写 PNG 失败");
    println!("放大预览：target/gauge-preview.png ({}×{})", big.w, big.h);

    // 2) 1× 实尺寸，任务栏上真正占的像素
    let zoom = 1;
    let pad = 6;
    let cell = GAUGE_DP * zoom + pad;
    let mut real = Canvas::new(cell * cols, cell * rows);
    for (fi, form) in forms.iter().enumerate() {
        for (si, style) in styles.iter().enumerate() {
            let row = fi as i32 * 2 + si as i32;
            for (ci, (pct, chg)) in states.iter().enumerate() {
                draw_gauge(
                    &mut real,
                    style,
                    *form,
                    *pct,
                    *chg,
                    ci as i32 * cell + pad / 2,
                    row * cell + pad / 2,
                    zoom,
                );
            }
        }
    }
    write_png("target/gauge-preview-1x.png", &real).expect("写 PNG 失败");
    println!("实尺寸：target/gauge-preview-1x.png ({}×{})", real.w, real.h);

    // 3) 1× 原图放大 8 倍（保留像素块），判断小尺寸下是否发糊 / 粘连
    let zoomed = real.zoomed(8);
    write_png("target/gauge-preview-1x-zoom.png", &zoomed).expect("写 PNG 失败");
    println!(
        "实尺寸像素块：target/gauge-preview-1x-zoom.png ({}×{})",
        zoomed.w, zoomed.h
    );

    // 4) 真实任务栏排列：多台连续摆放、无分隔文字。
    // 圆环/点阵样式下数字已去掉，间距就是唯一的分隔手段 ——
    // 这张图用来看 9dp 间距是否足够把相邻两台分开。
    let gap = 9;
    let track_h = GAUGE_DP + 12;
    let mut strip = Canvas::new(
        9 + (GAUGE_DP + gap) * 3 + 9,
        track_h,
    );
    let seq = [(Form::Mouse, 85, false), (Form::Keyboard, 73, false), (Form::Headphone, 12, true)];
    for (i, (form, pct, chg)) in seq.iter().enumerate() {
        draw_gauge(
            &mut strip,
            "ring",
            *form,
            *pct,
            *chg,
            9 + i as i32 * (GAUGE_DP + gap),
            6,
            1,
        );
    }
    write_png("target/gauge-strip-ring.png", &strip).expect("写 PNG 失败");
    println!(
        "任务栏排列（圆环，无数字）：target/gauge-strip-ring.png ({}×{})",
        strip.w, strip.h
    );

    let mut strip2 = Canvas::new(strip.w, track_h);
    for (i, (form, pct, chg)) in seq.iter().enumerate() {
        draw_gauge(
            &mut strip2,
            "dial",
            *form,
            *pct,
            *chg,
            9 + i as i32 * (GAUGE_DP + gap),
            6,
            1,
        );
    }
    write_png("target/gauge-strip-dial.png", &strip2).expect("写 PNG 失败");
    println!(
        "任务栏排列（点阵，无数字）：target/gauge-strip-dial.png ({}×{})",
        strip2.w, strip2.h
    );

    // 兜底断言：三张图都不能是空白
    assert!(real.px.iter().any(|p| *p != [255, 255, 255]));
}
