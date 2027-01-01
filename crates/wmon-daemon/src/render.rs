//! 统一矢量渲染管线：光学尺寸自适应 SDF 精绘引擎
//! - 9 类外设 × 6 套独立主题风格（直接在目标画布坐标系光栅化，零二次采样模糊）
//! - 6 款标志性任务栏圆环（Nothing 透明适配底、Google 恒定表现波浪无底标、0% 空闲 CPU 缓存）

use std::f32::consts::PI;

use wmon_core::{Form, GaugeStyle};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Rgb(pub u8, pub u8, pub u8);

impl Rgb {
    #[inline]
    pub fn lerp(self, b: Rgb, t: f32) -> Rgb {
        let t = t.clamp(0.0, 1.0);
        Rgb(
            (self.0 as f32 + (b.0 as f32 - self.0 as f32) * t).round() as u8,
            (self.1 as f32 + (b.1 as f32 - self.1 as f32) * t).round() as u8,
            (self.2 as f32 + (b.2 as f32 - self.2 as f32) * t).round() as u8,
        )
    }
}

/// 统一全应用的色彩系统（深浅任务栏高对比度）。
pub struct Palette {
    pub fg: Rgb,
    pub charge: Rgb,
    pub low: Rgb,
    pub badge_cutout: Rgb,
    pub track_alpha: i32,
    pub hover_bg: Rgb,
    pub hover_alpha: i32,
    pub hover_border_alpha: i32,
}

impl Palette {
    pub fn for_theme(light: bool) -> Self {
        if light {
            Self {
                fg: Rgb(0x1C, 0x1D, 0x22),
                charge: Rgb(0x1E, 0x8E, 0x3E),
                low: Rgb(0xD7, 0x00, 0x15),
                badge_cutout: Rgb(0xF3, 0xF4, 0xF7),
                track_alpha: 42,
                hover_bg: Rgb(0x00, 0x00, 0x00),
                hover_alpha: 15,
                hover_border_alpha: 24,
            }
        } else {
            Self {
                fg: Rgb(0xF5, 0xF6, 0xFA),
                charge: Rgb(0x30, 0xD1, 0x58),
                low: Rgb(0xFF, 0x45, 0x3A),
                badge_cutout: Rgb(0x1C, 0x1D, 0x22),
                track_alpha: 56,
                hover_bg: Rgb(0xFF, 0xFF, 0xFF),
                hover_alpha: 22,
                hover_border_alpha: 32,
            }
        }
    }

    pub fn state_color(&self, charging: bool, low: bool) -> Rgb {
        if charging {
            self.charge
        } else if low {
            self.low
        } else {
            self.fg
        }
    }
}

#[derive(Clone, Default)]
pub struct Mask {
    pub w: i32,
    pub h: i32,
    pub alpha: Vec<u8>,
}

/// 预合成的 BGRA 预乘精灵（缓存后任务栏重绘仅需微秒级拷贝）。
#[derive(Clone, Default)]
pub struct GaugeSprite {
    pub w: i32,
    pub h: i32,
    pub px: Vec<u32>,
}

/// 离屏 BGRA 预乘画布（与 Windows DIB 直接对应）。
pub struct Canvas {
    pub w: i32,
    pub h: i32,
    pub px: Vec<u32>,
}

impl Canvas {
    pub fn new(w: i32, h: i32) -> Self {
        Self {
            w,
            h,
            px: vec![0u32; (w * h).max(0) as usize],
        }
    }

    pub fn fill_hit_floor(&mut self) {
        self.px.fill(0x0100_0000);
    }

    #[inline]
    pub fn blend(&mut self, x: i32, y: i32, c: Rgb, a: i32) {
        if x < 0 || y < 0 || x >= self.w || y >= self.h || a <= 0 {
            return;
        }
        let a = a.min(255);
        let idx = (y * self.w + x) as usize;
        let d = self.px[idx];
        let inv = 255 - a;
        let oa = a + (((d >> 24) & 255) as i32) * inv / 255;
        let orr = c.0 as i32 * a / 255 + (((d >> 16) & 255) as i32) * inv / 255;
        let og = c.1 as i32 * a / 255 + (((d >> 8) & 255) as i32) * inv / 255;
        let ob = c.2 as i32 * a / 255 + ((d & 255) as i32) * inv / 255;
        self.px[idx] = ((oa as u32) << 24) | ((orr as u32) << 16) | ((og as u32) << 8) | ob as u32;
    }

    pub fn draw_sprite(&mut self, sp: &GaugeSprite, x: i32, y: i32) {
        if sp.w <= 0 || sp.h <= 0 {
            return;
        }
        let j0 = (-y).max(0);
        let j1 = sp.h.min(self.h - y);
        let i0 = (-x).max(0);
        let i1 = sp.w.min(self.w - x);
        for j in j0..j1 {
            let srow = (j * sp.w) as usize;
            let drow = ((y + j) * self.w) as usize;
            for i in i0..i1 {
                let s = sp.px[srow + i as usize];
                let sa = ((s >> 24) & 255) as i32;
                if sa == 0 {
                    continue;
                }
                let didx = drow + (x + i) as usize;
                if sa == 255 {
                    self.px[didx] = s;
                } else {
                    let d = self.px[didx];
                    let inv = 255 - sa;
                    let oa = sa + (((d >> 24) & 255) as i32) * inv / 255;
                    let orr = (((s >> 16) & 255) as i32 + (((d >> 16) & 255) as i32) * inv / 255).min(255);
                    let og = (((s >> 8) & 255) as i32 + (((d >> 8) & 255) as i32) * inv / 255).min(255);
                    let ob = ((s & 255) as i32 + ((d & 255) as i32) * inv / 255).min(255);
                    self.px[didx] = ((oa as u32) << 24) | ((orr as u32) << 16) | ((og as u32) << 8) | ob as u32;
                }
            }
        }
    }

    pub fn draw_mask(&mut self, m: &Mask, x: i32, y: i32, c: Rgb, alpha: i32) {
        let alpha = alpha.clamp(0, 255);
        if alpha == 0 || m.w <= 0 || m.h <= 0 {
            return;
        }
        let j0 = (-y).max(0);
        let j1 = m.h.min(self.h - y);
        let i0 = (-x).max(0);
        let i1 = m.w.min(self.w - x);
        for j in j0..j1 {
            let mrow = (j * m.w) as usize;
            for i in i0..i1 {
                let ma = m.alpha[mrow + i as usize] as i32;
                if ma > 0 {
                    let a = ma * alpha / 255;
                    if a > 0 {
                        self.blend(x + i, y + j, c, a);
                    }
                }
            }
        }
    }

    pub fn fill_circle_f(&mut self, cx: f32, cy: f32, r: f32, c: Rgb, alpha: i32) {
        if r <= 0.0 || alpha <= 0 {
            return;
        }
        let x0 = ((cx - r - 1.0).floor() as i32).max(0);
        let x1 = ((cx + r + 1.0).ceil() as i32).min(self.w - 1);
        let y0 = ((cy - r - 1.0).floor() as i32).max(0);
        let y1 = ((cy + r + 1.0).ceil() as i32).min(self.h - 1);
        for y in y0..=y1 {
            let py = y as f32 + 0.5;
            for x in x0..=x1 {
                let px = x as f32 + 0.5;
                let d = (px - cx).hypot(py - cy) - r;
                let cover = (0.5 - d).clamp(0.0, 1.0);
                if cover > 0.0 {
                    self.blend(x, y, c, (cover * alpha as f32).round() as i32);
                }
            }
        }
    }

    /// Win11 原生感悬停胶囊（带 1px 细腻描边高亮）。
    pub fn draw_hover_pill(&mut self, inset_y: i32, radius: i32, pal: &Palette) {
        let (x0, y0) = (1.0f32, inset_y as f32);
        let (x1, y1) = ((self.w - 1) as f32, (self.h - inset_y) as f32);
        if x1 <= x0 || y1 <= y0 {
            return;
        }
        let cx = (x0 + x1) * 0.5;
        let cy = (y0 + y1) * 0.5;
        let r = (radius as f32).min((x1 - x0) * 0.5).min((y1 - y0) * 0.5);
        let hw = (x1 - x0) * 0.5 - r;
        let hh = (y1 - y0) * 0.5 - r;

        for y in (inset_y - 1).max(0)..(self.h - inset_y + 1).min(self.h) {
            let py = y as f32 + 0.5;
            let qy = (py - cy).abs() - hh;
            for x in 0..self.w {
                let px = x as f32 + 0.5;
                let qx = (px - cx).abs() - hw;
                let d = qx.max(0.0).hypot(qy.max(0.0)) + qx.max(qy).min(0.0) - r;
                let fill_cov = (0.5 - d).clamp(0.0, 1.0);
                if fill_cov > 0.0 {
                    self.blend(x, y, pal.hover_bg, (fill_cov * pal.hover_alpha as f32).round() as i32);
                }
                let border_cov = (0.5 - (d + 0.5).abs()).clamp(0.0, 1.0);
                if border_cov > 0.0 {
                    self.blend(x, y, pal.hover_bg, (border_cov * pal.hover_border_alpha as f32).round() as i32);
                }
            }
        }
    }
}

// ---------------------------------------------------------------------------
// 矢量图元与光学尺寸 SDF 精绘（直接在 140×140 统一坐标系下光栅化，小尺寸零糊边）
// ---------------------------------------------------------------------------

pub const VIEWBOX: f32 = 24.0;
pub const ICON_STROKE: f32 = 2.05;
pub const GAUGE_DP: i32 = 30;

#[derive(Clone, Copy)]
pub enum Shape {
    Line { x1: f32, y1: f32, x2: f32, y2: f32 },
    Circle { cx: f32, cy: f32, r: f32 },
    FillCircle { cx: f32, cy: f32, r: f32 },
    RoundRect { x: f32, y: f32, w: f32, h: f32, rx: f32 },
    FillRoundRect { x: f32, y: f32, w: f32, h: f32, rx: f32 },
    Arc { cx: f32, cy: f32, r: f32, start: f32, sweep: f32 },
}

// 文字条模式用基础 24×24 图标（大留白、极锐利）
const MOUSE_TEXT: &[Shape] = &[
    Shape::RoundRect { x: 5.8, y: 2.2, w: 12.4, h: 19.6, rx: 6.2 },
    Shape::Line { x1: 12.0, y1: 6.2, x2: 12.0, y2: 10.2 },
];
const KEYBOARD_TEXT: &[Shape] = &[
    Shape::RoundRect { x: 2.2, y: 5.0, w: 19.6, h: 14.0, rx: 3.0 },
    Shape::Line { x1: 6.2, y1: 9.2, x2: 8.4, y2: 9.2 },
    Shape::Line { x1: 10.9, y1: 9.2, x2: 13.1, y2: 9.2 },
    Shape::Line { x1: 15.6, y1: 9.2, x2: 17.8, y2: 9.2 },
    Shape::Line { x1: 7.4, y1: 14.6, x2: 16.6, y2: 14.6 },
];
const GAMEPAD_TEXT: &[Shape] = &[
    Shape::RoundRect { x: 2.2, y: 5.8, w: 19.6, h: 12.4, rx: 5.2 },
    Shape::Line { x1: 6.0, y1: 12.0, x2: 9.6, y2: 12.0 },
    Shape::Line { x1: 7.8, y1: 10.2, x2: 7.8, y2: 13.8 },
    Shape::FillCircle { cx: 15.4, cy: 13.2, r: 1.15 },
    Shape::FillCircle { cx: 17.8, cy: 10.8, r: 1.15 },
];
const HEADPHONES_TEXT: &[Shape] = &[
    Shape::Arc { cx: 12.0, cy: 12.0, r: 8.4, start: 180.0, sweep: 180.0 },
    Shape::RoundRect { x: 3.4, y: 13.4, w: 4.4, h: 7.0, rx: 2.1 },
    Shape::RoundRect { x: 16.2, y: 13.4, w: 4.4, h: 7.0, rx: 2.1 },
];
const EARBUDS_TEXT: &[Shape] = &[
    Shape::RoundRect { x: 3.2, y: 4.2, w: 6.4, h: 8.0, rx: 3.2 },
    Shape::Line { x1: 6.8, y1: 12.2, x2: 6.8, y2: 18.6 },
    Shape::RoundRect { x: 14.4, y: 4.2, w: 6.4, h: 8.0, rx: 3.2 },
    Shape::Line { x1: 17.2, y1: 12.2, x2: 17.2, y2: 18.6 },
];
const HEADSET_MIC_TEXT: &[Shape] = &[
    Shape::Arc { cx: 12.0, cy: 11.4, r: 8.2, start: 180.0, sweep: 180.0 },
    Shape::RoundRect { x: 3.6, y: 11.0, w: 4.2, h: 6.4, rx: 2.0 },
    Shape::RoundRect { x: 16.2, y: 11.0, w: 4.2, h: 6.4, rx: 2.0 },
    Shape::Arc { cx: 16.4, cy: 17.6, r: 3.8, start: 0.0, sweep: 90.0 },
    Shape::Line { x1: 16.4, y1: 21.4, x2: 12.0, y2: 21.4 },
];
const SPEAKER_TEXT: &[Shape] = &[
    Shape::RoundRect { x: 4.6, y: 2.4, w: 14.8, h: 19.2, rx: 3.0 },
    Shape::Circle { cx: 12.0, cy: 14.2, r: 3.6 },
    Shape::FillCircle { cx: 12.0, cy: 6.6, r: 1.2 },
];
const BLUETOOTH_TEXT: &[Shape] = &[
    Shape::Line { x1: 7.2, y1: 7.2, x2: 16.8, y2: 16.8 },
    Shape::Line { x1: 16.8, y1: 16.8, x2: 12.0, y2: 21.4 },
    Shape::Line { x1: 12.0, y1: 21.4, x2: 12.0, y2: 2.6 },
    Shape::Line { x1: 12.0, y1: 2.6, x2: 16.8, y2: 7.2 },
    Shape::Line { x1: 16.8, y1: 7.2, x2: 7.2, y2: 16.8 },
];
const DEVICE_TEXT: &[Shape] = &[
    Shape::Circle { cx: 12.0, cy: 12.0, r: 6.4 },
    Shape::FillCircle { cx: 12.0, cy: 12.0, r: 2.1 },
];

pub fn icon_shapes(form: Form) -> &'static [Shape] {
    match form {
        Form::Mouse => MOUSE_TEXT,
        Form::Keyboard => KEYBOARD_TEXT,
        Form::Gamepad => GAMEPAD_TEXT,
        Form::Headphone => HEADPHONES_TEXT,
        Form::Earbuds => EARBUDS_TEXT,
        Form::HeadsetMic => HEADSET_MIC_TEXT,
        Form::Speaker => SPEAKER_TEXT,
        Form::Bluetooth => BLUETOOTH_TEXT,
        Form::Device => DEVICE_TEXT,
    }
}

pub fn rasterize_shapes(shapes: &[Shape], stroke_w: f32, side: i32) -> Mask {
    rasterize_shapes_vb(shapes, VIEWBOX, stroke_w, side)
}

fn rasterize_shapes_vb(shapes: &[Shape], viewbox: f32, stroke_w: f32, side: i32) -> Mask {
    if side <= 0 || shapes.is_empty() {
        return Mask::default();
    }
    let mut alpha = vec![0u8; (side * side) as usize];
    let stroke_r = (stroke_w * 0.5).max(0.0);
    let scale = side as f32 / viewbox;
    let inv_scale = 1.0 / scale;
    let cutoff = stroke_r + 0.5 * inv_scale;

    for row in 0..side {
        let gy = (row as f32 + 0.5) * inv_scale;
        for col in 0..side {
            let gx = (col as f32 + 0.5) * inv_scale;
            let mut best = cutoff;
            for s in shapes {
                let d = shape_sdf(s, gx, gy, stroke_r, best);
                if d < best {
                    best = d;
                }
            }
            if best < cutoff {
                let cover = (0.5 - best * scale).clamp(0.0, 1.0);
                if cover > 0.0 {
                    alpha[(row * side + col) as usize] = (cover * 255.0) as u8;
                }
            }
        }
    }
    Mask { w: side, h: side, alpha }
}

/// 在 `140×140` 统一坐标系中直接把一组图元精准光栅化并混合到画布上（零二次采样、像素级锐利）。
/// `icon_scale` 用于围绕中心 `(70, 70)` 统一放大中心外设图标，确保小尺寸依然饱满清晰。
fn paint_shapes_140_scaled(
    cv: &mut Canvas,
    shapes: &[Shape],
    stroke_140: f32,
    icon_scale: f32,
    color: Rgb,
    alpha: i32,
) {
    if shapes.is_empty() || alpha <= 0 || cv.w <= 0 {
        return;
    }
    let side = cv.w;
    let scale = side as f32 / 140.0;
    // 确保物理线宽在 100%~150% DPI 下始终饱满锐利（>= 1.35px）
    let stroke_px = (stroke_140 * scale).max(1.35);
    let stroke_r = (stroke_px / (scale * icon_scale)) * 0.5;
    let inv_scale = 1.0 / scale;
    let eff_scale = scale * icon_scale;
    let cutoff = stroke_r + 0.5 / eff_scale;

    for row in 0..side {
        let gy = 70.0 + ((row as f32 + 0.5) * inv_scale - 70.0) / icon_scale;
        for col in 0..side {
            let gx = 70.0 + ((col as f32 + 0.5) * inv_scale - 70.0) / icon_scale;
            let mut best = cutoff;
            for s in shapes {
                let d = shape_sdf(s, gx, gy, stroke_r, best);
                if d < best {
                    best = d;
                }
            }
            if best < cutoff {
                let cover = (0.5 - best * eff_scale).clamp(0.0, 1.0);
                if cover > 0.0 {
                    cv.blend(col, row, color, (cover * alpha as f32).round() as i32);
                }
            }
        }
    }
}

fn paint_shapes_140(cv: &mut Canvas, shapes: &[Shape], stroke_140: f32, color: Rgb, alpha: i32) {
    paint_shapes_140_scaled(cv, shapes, stroke_140, 1.0, color, alpha);
}

fn shape_sdf(s: &Shape, px: f32, py: f32, stroke_r: f32, best: f32) -> f32 {
    match *s {
        Shape::FillCircle { cx, cy, r } => (px - cx).hypot(py - cy) - r,
        Shape::FillRoundRect { x, y, w, h, rx } => {
            let (cx, cy) = (x + w * 0.5, y + h * 0.5);
            let qx = (px - cx).abs() - (w * 0.5 - rx);
            let qy = (py - cy).abs() - (h * 0.5 - rx);
            qx.max(0.0).hypot(qy.max(0.0)) + qx.max(qy).min(0.0) - rx
        }
        Shape::Line { x1, y1, x2, y2 } => {
            let pad = best + stroke_r;
            if px < x1.min(x2) - pad || px > x1.max(x2) + pad || py < y1.min(y2) - pad || py > y1.max(y2) + pad {
                return best;
            }
            let (dx, dy) = (x2 - x1, y2 - y1);
            let len2 = dx * dx + dy * dy;
            let t = if len2 > 1e-9 { (((px - x1) * dx + (py - y1) * dy) / len2).clamp(0.0, 1.0) } else { 0.0 };
            (px - (x1 + t * dx)).hypot(py - (y1 + t * dy)) - stroke_r
        }
        Shape::Circle { cx, cy, r } => ((px - cx).hypot(py - cy) - r).abs() - stroke_r,
        Shape::RoundRect { x, y, w, h, rx } => {
            let (cx, cy) = (x + w * 0.5, y + h * 0.5);
            let qx = (px - cx).abs() - (w * 0.5 - rx);
            let qy = (py - cy).abs() - (h * 0.5 - rx);
            (qx.max(0.0).hypot(qy.max(0.0)) + qx.max(qy).min(0.0) - rx).abs() - stroke_r
        }
        Shape::Arc { cx, cy, r, start, sweep } => {
            let (rx, ry) = (px - cx, py - cy);
            let ring_d = (rx.hypot(ry) - r).abs();
            if ring_d - stroke_r >= best {
                return best;
            }
            let mut s_deg = start % 360.0;
            if s_deg >= 180.0 { s_deg -= 360.0; }
            if s_deg < -180.0 { s_deg += 360.0; }
            let mut ang = ry.atan2(rx).to_degrees();
            if ang >= 180.0 { ang -= 360.0; }
            let mut rel = ang - s_deg;
            if rel < 0.0 { rel += 360.0; } else if rel >= 360.0 { rel -= 360.0; }
            let on_arc = if sweep >= 0.0 {
                sweep >= 360.0 || rel <= sweep
            } else {
                -sweep >= 360.0 || (360.0 - rel) <= -sweep
            };
            if on_arc {
                ring_d - stroke_r
            } else {
                let a0 = start.to_radians();
                let a1 = (start + sweep).to_radians();
                let d0 = (px - (cx + r * a0.cos())).hypot(py - (cy + r * a0.sin()));
                let d1 = (px - (cx + r * a1.cos())).hypot(py - (cy + r * a1.sin()));
                d0.min(d1) - stroke_r
            }
        }
    }
}

// ---------------------------------------------------------------------------
// 9 类外设 × 6 套主题光学小尺寸精绘（140×140 坐标系，严格留足负空间，36px 绝不糊成一坨！）
// ---------------------------------------------------------------------------

fn draw_taskbar_themed_icon(
    cv: &mut Canvas,
    style: GaugeStyle,
    form: Form,
    fg: Rgb,
    accent: Rgb,
    light: bool,
) {
    // 140×140 统一坐标系，配合 1.14× 饱满缩放 + 5.8~7.0 清晰笔触，任务栏小尺寸一眼看清
    let sw = match style {
        GaugeStyle::Linear => 5.6,
        GaugeStyle::Nothing | GaugeStyle::Optical => 6.4,
        GaugeStyle::Fluent => 6.6,
        GaugeStyle::Google => 6.8,
        GaugeStyle::Apple | GaugeStyle::Text => 7.0,
    };

    let fluent_blue = if light { Rgb(0x00, 0x78, 0xD4) } else { Rgb(0x60, 0xCD, 0xFF) };
    let accent_col = match style {
        GaugeStyle::Fluent => fluent_blue,
        _ => accent,
    };

    let (main, acc): (&[Shape], &[Shape]) = match (style, form) {
        // ---- 1. Mouse ----
        (GaugeStyle::Nothing, Form::Mouse) => (
            &[
                Shape::Arc { cx: 70.0, cy: 59.0, r: 19.0, start: 195.0, sweep: 150.0 },
                Shape::Arc { cx: 70.0, cy: 81.0, r: 19.0, start: 15.0, sweep: 150.0 },
                Shape::Line { x1: 51.0, y1: 65.0, x2: 51.0, y2: 75.0 },
                Shape::Line { x1: 89.0, y1: 65.0, x2: 89.0, y2: 75.0 },
            ],
            &[
                Shape::FillRoundRect { x: 66.5, y: 51.0, w: 7.0, h: 5.5, rx: 1.5 },
                Shape::FillRoundRect { x: 66.5, y: 61.5, w: 7.0, h: 5.5, rx: 1.5 },
            ],
        ),
        (GaugeStyle::Linear, Form::Mouse) => (
            &[
                Shape::RoundRect { x: 52.0, y: 41.0, w: 36.0, h: 58.0, rx: 18.0 },
                Shape::Line { x1: 70.0, y1: 70.0, x2: 70.0, y2: 86.0 },
            ],
            &[Shape::Circle { cx: 70.0, cy: 57.0, r: 5.5 }],
        ),
        (GaugeStyle::Google, Form::Mouse) => (
            &[Shape::RoundRect { x: 49.0, y: 42.0, w: 42.0, h: 56.0, rx: 21.0 }],
            &[Shape::FillCircle { cx: 70.0, cy: 58.0, r: 5.5 }],
        ),
        (GaugeStyle::Fluent, Form::Mouse) => (
            &[
                Shape::RoundRect { x: 51.0, y: 42.0, w: 38.0, h: 56.0, rx: 17.0 },
                Shape::Line { x1: 54.0, y1: 69.0, x2: 86.0, y2: 69.0 },
            ],
            &[Shape::FillRoundRect { x: 66.8, y: 51.0, w: 6.4, h: 13.0, rx: 3.2 }],
        ),
        (GaugeStyle::Optical, Form::Mouse) => (
            &[Shape::RoundRect { x: 51.0, y: 41.5, w: 38.0, h: 57.0, rx: 19.0 }],
            &[Shape::FillRoundRect { x: 66.8, y: 52.0, w: 6.4, h: 13.5, rx: 3.2 }],
        ),
        (_, Form::Mouse) => (
            &[
                Shape::RoundRect { x: 51.0, y: 42.0, w: 38.0, h: 56.0, rx: 19.0 },
                Shape::FillRoundRect { x: 67.2, y: 52.0, w: 5.6, h: 13.5, rx: 2.8 },
            ],
            &[],
        ),

        // ---- 2. Keyboard（光学小尺寸仅保留 3 颗清晰上键 + 宽空格，绝不粘连成糊！）----
        (GaugeStyle::Nothing, Form::Keyboard) => (
            &[
                Shape::RoundRect { x: 40.0, y: 50.0, w: 60.0, h: 40.0, rx: 4.5 },
                Shape::FillRoundRect { x: 50.0, y: 60.0, w: 8.0, h: 7.0, rx: 1.5 },
                Shape::FillRoundRect { x: 66.0, y: 60.0, w: 8.0, h: 7.0, rx: 1.5 },
                Shape::FillRoundRect { x: 82.0, y: 60.0, w: 8.0, h: 7.0, rx: 1.5 },
            ],
            &[
                Shape::FillRoundRect { x: 51.0, y: 75.0, w: 16.0, h: 6.0, rx: 1.5 },
                Shape::FillRoundRect { x: 73.0, y: 75.0, w: 16.0, h: 6.0, rx: 1.5 },
            ],
        ),
        (GaugeStyle::Linear, Form::Keyboard) => (
            &[
                Shape::RoundRect { x: 40.0, y: 50.0, w: 60.0, h: 40.0, rx: 7.0 },
                Shape::Line { x1: 51.0, y1: 63.0, x2: 89.0, y2: 63.0 },
                Shape::Line { x1: 57.0, y1: 77.0, x2: 83.0, y2: 77.0 },
            ],
            &[],
        ),
        (GaugeStyle::Google, Form::Keyboard) => (
            &[
                Shape::RoundRect { x: 40.0, y: 50.0, w: 60.0, h: 40.0, rx: 13.0 },
                Shape::FillCircle { cx: 55.0, cy: 64.0, r: 4.0 },
                Shape::FillCircle { cx: 70.0, cy: 64.0, r: 4.0 },
                Shape::FillCircle { cx: 85.0, cy: 64.0, r: 4.0 },
            ],
            &[Shape::FillRoundRect { x: 54.0, y: 75.0, w: 32.0, h: 6.5, rx: 3.25 }],
        ),
        (GaugeStyle::Fluent, Form::Keyboard) => (
            &[
                Shape::RoundRect { x: 40.0, y: 50.0, w: 60.0, h: 40.0, rx: 9.0 },
                Shape::FillRoundRect { x: 66.0, y: 60.5, w: 8.0, h: 6.5, rx: 2.5 },
                Shape::FillRoundRect { x: 81.0, y: 60.5, w: 8.0, h: 6.5, rx: 2.5 },
            ],
            &[
                Shape::FillRoundRect { x: 51.0, y: 60.5, w: 8.0, h: 6.5, rx: 2.5 },
                Shape::FillRoundRect { x: 54.0, y: 75.5, w: 32.0, h: 6.0, rx: 3.0 },
            ],
        ),
        (_, Form::Keyboard) => (
            &[
                Shape::RoundRect { x: 40.0, y: 50.0, w: 60.0, h: 40.0, rx: 9.5 },
                Shape::FillCircle { cx: 55.0, cy: 64.0, r: 3.6 },
                Shape::FillCircle { cx: 70.0, cy: 64.0, r: 3.6 },
                Shape::FillCircle { cx: 85.0, cy: 64.0, r: 3.6 },
                Shape::FillRoundRect { x: 54.0, y: 75.5, w: 32.0, h: 5.5, rx: 2.75 },
            ],
            &[],
        ),

        // ---- 3. Gamepad ----
        (GaugeStyle::Nothing, Form::Gamepad) => (
            &[
                Shape::RoundRect { x: 39.0, y: 52.0, w: 62.0, h: 36.0, rx: 6.0 },
                Shape::FillRoundRect { x: 49.0, y: 67.5, w: 15.0, h: 5.0, rx: 1.0 },
                Shape::FillRoundRect { x: 54.0, y: 62.5, w: 5.0, h: 15.0, rx: 1.0 },
            ],
            &[
                Shape::FillRoundRect { x: 77.0, y: 71.0, w: 6.5, h: 6.5, rx: 1.2 },
                Shape::FillRoundRect { x: 85.5, y: 62.5, w: 6.5, h: 6.5, rx: 1.2 },
            ],
        ),
        (GaugeStyle::Linear, Form::Gamepad) => (
            &[
                Shape::RoundRect { x: 39.0, y: 52.0, w: 62.0, h: 36.0, rx: 13.0 },
                Shape::Line { x1: 50.0, y1: 70.0, x2: 63.0, y2: 70.0 },
                Shape::Line { x1: 56.5, y1: 63.5, x2: 56.5, y2: 76.5 },
            ],
            &[Shape::Circle { cx: 83.0, cy: 70.0, r: 6.5 }],
        ),
        (GaugeStyle::Google | GaugeStyle::Fluent | GaugeStyle::Optical, Form::Gamepad) => (
            &[
                Shape::RoundRect { x: 39.0, y: 51.0, w: 62.0, h: 38.0, rx: 18.0 },
                Shape::Line { x1: 50.0, y1: 70.0, x2: 63.0, y2: 70.0 },
                Shape::Line { x1: 56.5, y1: 63.5, x2: 56.5, y2: 76.5 },
            ],
            &[
                Shape::FillCircle { cx: 79.0, cy: 74.0, r: 4.2 },
                Shape::FillCircle { cx: 87.5, cy: 65.5, r: 4.2 },
            ],
        ),
        (_, Form::Gamepad) => (
            &[
                Shape::RoundRect { x: 39.0, y: 51.0, w: 62.0, h: 38.0, rx: 18.0 },
                Shape::Line { x1: 50.0, y1: 70.0, x2: 63.0, y2: 70.0 },
                Shape::Line { x1: 56.5, y1: 63.5, x2: 56.5, y2: 76.5 },
                Shape::FillCircle { cx: 79.0, cy: 74.0, r: 3.8 },
                Shape::FillCircle { cx: 87.5, cy: 65.5, r: 3.8 },
            ],
            &[],
        ),

        // ---- 4. Headphone ----
        (GaugeStyle::Nothing, Form::Headphone) => (
            &[
                Shape::Arc { cx: 70.0, cy: 70.0, r: 24.0, start: 188.0, sweep: 164.0 },
                Shape::RoundRect { x: 44.0, y: 72.0, w: 13.0, h: 22.0, rx: 3.0 },
                Shape::RoundRect { x: 83.0, y: 72.0, w: 13.0, h: 22.0, rx: 3.0 },
            ],
            &[
                Shape::FillCircle { cx: 50.5, cy: 83.0, r: 2.5 },
                Shape::FillCircle { cx: 89.5, cy: 83.0, r: 2.5 },
            ],
        ),
        (GaugeStyle::Google | GaugeStyle::Fluent | GaugeStyle::Optical, Form::Headphone) => (
            &[Shape::Arc { cx: 70.0, cy: 70.0, r: 24.0, start: 180.0, sweep: 180.0 }],
            &[
                Shape::FillRoundRect { x: 44.0, y: 72.0, w: 13.0, h: 22.0, rx: 6.5 },
                Shape::FillRoundRect { x: 83.0, y: 72.0, w: 13.0, h: 22.0, rx: 6.5 },
            ],
        ),
        (_, Form::Headphone) => (
            &[
                Shape::Arc { cx: 70.0, cy: 70.0, r: 24.0, start: 180.0, sweep: 180.0 },
                Shape::RoundRect { x: 44.0, y: 72.0, w: 13.0, h: 22.0, rx: 6.5 },
                Shape::RoundRect { x: 83.0, y: 72.0, w: 13.0, h: 22.0, rx: 6.5 },
            ],
            &[],
        ),

        // ---- 5. Earbuds ----
        (GaugeStyle::Google | GaugeStyle::Fluent | GaugeStyle::Optical, Form::Earbuds) => (
            &[
                Shape::Line { x1: 56.0, y1: 71.0, x2: 56.0, y2: 92.0 },
                Shape::Line { x1: 84.0, y1: 71.0, x2: 84.0, y2: 92.0 },
            ],
            &[
                Shape::FillRoundRect { x: 45.0, y: 47.0, w: 19.0, h: 24.0, rx: 9.5 },
                Shape::FillRoundRect { x: 76.0, y: 47.0, w: 19.0, h: 24.0, rx: 9.5 },
            ],
        ),
        (_, Form::Earbuds) => (
            &[
                Shape::RoundRect { x: 45.0, y: 47.0, w: 19.0, h: 23.0, rx: 9.5 },
                Shape::Line { x1: 56.0, y1: 70.0, x2: 56.0, y2: 92.0 },
                Shape::RoundRect { x: 76.0, y: 47.0, w: 19.0, h: 23.0, rx: 9.5 },
                Shape::Line { x1: 84.0, y1: 70.0, x2: 84.0, y2: 92.0 },
            ],
            &[],
        ),

        // ---- 6. HeadsetMic ----
        (GaugeStyle::Google | GaugeStyle::Fluent | GaugeStyle::Optical, Form::HeadsetMic) => (
            &[
                Shape::Arc { cx: 70.0, cy: 66.0, r: 23.0, start: 180.0, sweep: 180.0 },
                Shape::RoundRect { x: 45.0, y: 67.0, w: 12.0, h: 20.0, rx: 6.0 },
                Shape::RoundRect { x: 83.0, y: 67.0, w: 12.0, h: 20.0, rx: 6.0 },
            ],
            &[
                Shape::Arc { cx: 81.0, cy: 85.0, r: 12.0, start: 0.0, sweep: 90.0 },
                Shape::Line { x1: 81.0, y1: 97.0, x2: 69.0, y2: 97.0 },
            ],
        ),
        (_, Form::HeadsetMic) => (
            &[
                Shape::Arc { cx: 70.0, cy: 66.0, r: 23.0, start: 180.0, sweep: 180.0 },
                Shape::RoundRect { x: 45.0, y: 67.0, w: 12.0, h: 20.0, rx: 6.0 },
                Shape::RoundRect { x: 83.0, y: 67.0, w: 12.0, h: 20.0, rx: 6.0 },
                Shape::Arc { cx: 81.0, cy: 85.0, r: 12.0, start: 0.0, sweep: 90.0 },
                Shape::Line { x1: 81.0, y1: 97.0, x2: 69.0, y2: 97.0 },
            ],
            &[],
        ),

        // ---- 7. Speaker ----
        (GaugeStyle::Nothing, Form::Speaker) => (
            &[
                Shape::RoundRect { x: 48.0, y: 42.0, w: 44.0, h: 56.0, rx: 5.0 },
                Shape::Circle { cx: 70.0, cy: 78.0, r: 12.0 },
            ],
            &[Shape::FillRoundRect { x: 66.5, y: 52.0, w: 7.0, h: 7.0, rx: 1.5 }],
        ),
        (_, Form::Speaker) => (
            &[
                Shape::RoundRect { x: 48.0, y: 42.0, w: 44.0, h: 56.0, rx: 9.0 },
                Shape::Circle { cx: 70.0, cy: 78.0, r: 11.5 },
            ],
            &[Shape::FillCircle { cx: 70.0, cy: 55.0, r: 4.0 }],
        ),

        // ---- 8. Bluetooth ----
        (_, Form::Bluetooth) => (
            &[
                Shape::Line { x1: 56.0, y1: 56.0, x2: 84.0, y2: 84.0 },
                Shape::Line { x1: 84.0, y1: 84.0, x2: 70.0, y2: 97.0 },
                Shape::Line { x1: 70.0, y1: 97.0, x2: 70.0, y2: 43.0 },
                Shape::Line { x1: 70.0, y1: 43.0, x2: 84.0, y2: 56.0 },
                Shape::Line { x1: 84.0, y1: 56.0, x2: 56.0, y2: 84.0 },
            ],
            &[],
        ),

        // ---- 9. Device ----
        (_, Form::Device) => (
            &[Shape::Circle { cx: 70.0, cy: 70.0, r: 19.0 }],
            &[Shape::FillCircle { cx: 70.0, cy: 70.0, r: 6.5 }],
        ),
    };

    const ICON_SCALE: f32 = 1.14;
    paint_shapes_140_scaled(cv, main, sw, ICON_SCALE, fg, 255);
    if !acc.is_empty() {
        paint_shapes_140_scaled(cv, acc, sw, ICON_SCALE, accent_col, 255);
    }
}

// ---------------------------------------------------------------------------
// 6 款标志性任务栏圆环精灵渲染（静态高精度 SDF + 透明适配底，0% 空闲 CPU）
// ---------------------------------------------------------------------------

#[allow(clippy::too_many_arguments)]
fn paint_gradient_arc(
    cv: &mut Canvas,
    cx: f32,
    cy: f32,
    r: f32,
    stroke: f32,
    start_deg: f32,
    sweep_deg: f32,
    c0: Rgb,
    c1: Rgb,
    alpha: i32,
) {
    if sweep_deg <= 0.5 || alpha <= 0 {
        return;
    }
    let sweep = sweep_deg.min(359.7);
    let half_w = stroke * 0.5;
    let max_r = r + half_w + 1.5;
    let x0 = ((cx - max_r).floor() as i32).max(0);
    let x1 = ((cx + max_r).ceil() as i32).min(cv.w - 1);
    let y0 = ((cy - max_r).floor() as i32).max(0);
    let y1 = ((cy + max_r).ceil() as i32).min(cv.h - 1);

    let a_start = (start_deg - 90.0).to_radians();
    let a_end = (start_deg + sweep - 90.0).to_radians();
    let (sx, sy) = (cx + r * a_start.cos(), cy + r * a_start.sin());
    let (ex, ey) = (cx + r * a_end.cos(), cy + r * a_end.sin());

    for y in y0..=y1 {
        let py = y as f32 + 0.5;
        for x in x0..=x1 {
            let px = x as f32 + 0.5;
            let (dx, dy) = (px - cx, py - cy);
            let dist_c = dx.hypot(dy);
            let radial = (dist_c - r).abs();
            if radial > half_w + 1.5 {
                continue;
            }
            let mut deg = dy.atan2(dx).to_degrees() + 90.0;
            if deg < 0.0 {
                deg += 360.0;
            }
            let mut rel = deg - start_deg;
            if rel < 0.0 {
                rel += 360.0;
            }
            let (sdf, grad_t) = if sweep >= 359.5 || rel <= sweep {
                (radial - half_w, (rel / sweep.max(1.0)).clamp(0.0, 1.0))
            } else {
                let d0 = (px - sx).hypot(py - sy);
                let d1 = (px - ex).hypot(py - ey);
                if d0 < d1 {
                    (d0 - half_w, 0.0)
                } else {
                    (d1 - half_w, 1.0)
                }
            };
            let cover = (0.5 - sdf).clamp(0.0, 1.0);
            if cover > 0.0 {
                let col = c0.lerp(c1, grad_t);
                cv.blend(x, y, col, (cover * alpha as f32).round() as i32);
            }
        }
    }
}

fn paint_ring_circle(cv: &mut Canvas, cx: f32, cy: f32, r: f32, stroke: f32, c: Rgb, alpha: i32) {
    let half_w = stroke * 0.5;
    let max_r = r + half_w + 1.5;
    let x0 = ((cx - max_r).floor() as i32).max(0);
    let x1 = ((cx + max_r).ceil() as i32).min(cv.w - 1);
    let y0 = ((cy - max_r).floor() as i32).max(0);
    let y1 = ((cy + max_r).ceil() as i32).min(cv.h - 1);
    for y in y0..=y1 {
        let py = y as f32 + 0.5;
        for x in x0..=x1 {
            let px = x as f32 + 0.5;
            let sdf = ((px - cx).hypot(py - cy) - r).abs() - half_w;
            let cover = (0.5 - sdf).clamp(0.0, 1.0);
            if cover > 0.0 {
                cv.blend(x, y, c, (cover * alpha as f32).round() as i32);
            }
        }
    }
}

/// Google Material 3 表现波浪圆弧（始终为柔和正弦波浪，普通/充电态均具辨识度）。
#[allow(clippy::too_many_arguments)]
fn paint_wavy_arc(
    cv: &mut Canvas,
    cx: f32,
    cy: f32,
    r: f32,
    stroke: f32,
    start_deg: f32,
    sweep_deg: f32,
    amp: f32,
    freq: f32,
    c: Rgb,
    alpha: i32,
) {
    if sweep_deg <= 1.0 {
        return;
    }
    let half_w = stroke * 0.5;
    let max_r = r + amp + half_w + 1.5;
    let x0 = ((cx - max_r).floor() as i32).max(0);
    let x1 = ((cx + max_r).ceil() as i32).min(cv.w - 1);
    let y0 = ((cy - max_r).floor() as i32).max(0);
    let y1 = ((cy + max_r).ceil() as i32).min(cv.h - 1);
    for y in y0..=y1 {
        let py = y as f32 + 0.5;
        for x in x0..=x1 {
            let px = x as f32 + 0.5;
            let (dx, dy) = (px - cx, py - cy);
            let dist_c = dx.hypot(dy);
            if (dist_c - r).abs() > amp + half_w + 1.5 {
                continue;
            }
            let rad = dy.atan2(dx);
            let mut deg = rad.to_degrees() + 90.0;
            if deg < 0.0 {
                deg += 360.0;
            }
            let mut rel = deg - start_deg;
            if rel < 0.0 {
                rel += 360.0;
            }
            if rel > sweep_deg {
                continue;
            }
            let t = rel / sweep_deg.max(1.0);
            let fade = if sweep_deg > 345.0 {
                1.0
            } else {
                ((t * 6.0).min(1.0) * PI * 0.5).sin() * (((1.0 - t) * 6.0).min(1.0) * PI * 0.5).sin()
            };
            let rr = r + (rad * freq).sin() * amp * fade;
            let sdf = (dist_c - rr).abs() - half_w;
            let cover = (0.5 - sdf).clamp(0.0, 1.0);
            if cover > 0.0 {
                cv.blend(x, y, c, (cover * alpha as f32).round() as i32);
            }
        }
    }
}

/// 生成 6 款风格的任务栏预合成精灵（透明自适应底、光学精绘图标、零糊边）。
pub fn render_gauge_sprite(
    style: GaugeStyle,
    form: Form,
    side: i32,
    percent: Option<u8>,
    charging: bool,
    low: bool,
    light: bool,
) -> GaugeSprite {
    if side <= 0 {
        return GaugeSprite::default();
    }
    let mut cv = Canvas::new(side, side);
    let pal = Palette::for_theme(light);
    let cx = side as f32 * 0.5;
    let cy = side as f32 * 0.5;
    let u = side as f32 / 140.0;
    let pct = percent.unwrap_or(0).min(100);
    let eff_pct = if charging { pct.max(8) } else { pct };
    let sweep = (eff_pct as f32 / 100.0) * 360.0;
    let has_arc = percent.is_some() || charging;

    match style {
        // 1. Optical Glass · 棱镜折射环
        GaugeStyle::Optical => {
            let r = 57.5 * u;
            let sw = (14.5 * u).max(2.6);
            let (c0, c1) = if low && !charging {
                (Rgb(0xFB, 0x71, 0x85), Rgb(0xF4, 0x3F, 0x5E))
            } else if charging {
                (Rgb(0x34, 0xD3, 0x99), Rgb(0x38, 0xBD, 0xF8))
            } else {
                (Rgb(0x38, 0xBD, 0xF8), Rgb(0x81, 0x8C, 0xF8))
            };
            paint_ring_circle(&mut cv, cx, cy, r, sw, pal.fg, if light { 30 } else { 42 });
            paint_ring_circle(&mut cv, cx, cy, r + sw * 0.5, 0.9, pal.fg, if light { 40 } else { 54 });
            paint_ring_circle(&mut cv, cx, cy, r - sw * 0.5, 0.9, pal.fg, if light { 36 } else { 48 });
            if has_arc {
                paint_gradient_arc(&mut cv, cx, cy, r, sw, 0.0, sweep, c0, c1, 245);
                paint_gradient_arc(
                    &mut cv,
                    cx,
                    cy,
                    r - sw * 0.24,
                    (sw * 0.24).max(0.9),
                    0.0,
                    sweep,
                    Rgb(255, 255, 255),
                    Rgb(255, 255, 255),
                    if light { 170 } else { 150 },
                );
                if charging {
                    let end_a = (sweep - 90.0).to_radians();
                    cv.fill_circle_f(cx + r * end_a.cos(), cy + r * end_a.sin(), (4.5 * u).max(1.6), Rgb(255, 255, 255), 245);
                }
            }
            draw_taskbar_themed_icon(&mut cv, style, form, pal.fg, c0, light);
        }

        // 2. Apple · Liquid Glass 液态玻璃（常态高对比黑/白外环，低电红，充电翡翠绿）
        GaugeStyle::Apple | GaugeStyle::Text => {
            let r = 57.5 * u;
            let sw = (14.5 * u).max(2.6);
            let (c0, c1) = if charging {
                (Rgb(0x34, 0xC7, 0x59), Rgb(0x00, 0xE5, 0xA0))
            } else if low {
                (Rgb(0xFF, 0x3B, 0x30), Rgb(0xFF, 0x45, 0x3A))
            } else if light {
                (Rgb(0x1C, 0x1D, 0x22), Rgb(0x32, 0x35, 0x3E))
            } else {
                (Rgb(0xF5, 0xF6, 0xFA), Rgb(0xD8, 0xDC, 0xE6))
            };
            paint_ring_circle(&mut cv, cx, cy, r, sw, pal.fg, pal.track_alpha);
            if has_arc {
                let gap = if charging { 19.0 } else { 0.0 };
                let end_s = (sweep - if charging && pct > 90 { gap } else { 0.0 }).max(gap + 8.0);
                paint_gradient_arc(&mut cv, cx, cy, r, sw, gap, (end_s - gap).max(0.0), c0, c1, 255);
            }
            draw_taskbar_themed_icon(&mut cv, GaugeStyle::Apple, form, pal.fg, c0, light);
            if charging {
                let br = (12.5 * u).max(3.4);
                cv.fill_circle_f(cx, cy - r, br, pal.badge_cutout, 255);
                let bh = (br * 1.55).round() as i32;
                let bw = (bh as f32 * 0.72).round() as i32;
                draw_bolt(&mut cv, cx.round() as i32 - bw / 2, (cy - r).round() as i32 - bh / 2, bw, bh, c0, 255);
            }
        }

        // 3. Google · Material 3 Expressive 表现波浪（常态高对比黑/白波浪，低电红，充电绿，无底标）
        GaugeStyle::Google => {
            let r = 56.5 * u;
            let sw = (12.5 * u).max(2.4);
            let col = if low && !charging {
                if light { Rgb(0xD9, 0x30, 0x25) } else { Rgb(0xFF, 0x45, 0x3A) }
            } else if charging {
                if light { Rgb(0x1E, 0x8E, 0x3E) } else { Rgb(0x30, 0xD1, 0x58) }
            } else {
                pal.fg
            };
            let gap = if pct >= 99 || pct <= 1 { 0.0 } else { 15.0 };
            let active_sw = (sweep - gap * 0.5).max(0.0);
            let track_start = gap * 0.25 + active_sw + gap;
            let track_end = 360.0 - gap * 0.75;
            if track_end > track_start + 2.0 {
                paint_gradient_arc(
                    &mut cv,
                    cx,
                    cy,
                    r,
                    sw,
                    track_start,
                    track_end - track_start,
                    col,
                    col,
                    if light { 46 } else { 62 },
                );
            }
            if has_arc {
                let wave_amp = if charging { 3.5 * u } else { 2.7 * u };
                paint_wavy_arc(&mut cv, cx, cy, r, sw, gap * 0.25, active_sw, wave_amp, 12.0, col, 255);
            }
            draw_taskbar_themed_icon(&mut cv, style, form, pal.fg, col, light);
        }

        // 4. Nothing · Glyph Matrix 点阵矩阵（完全透明底！饱满径向 LED 胶囊）
        GaugeStyle::Nothing => {
            const SEGS: usize = 22;
            let active_n = if has_arc {
                ((eff_pct as f32 / 100.0) * SEGS as f32).round().max(1.0) as usize
            } else {
                0
            }
            .min(SEGS);

            let active_col = if low && !charging {
                Rgb(0xD7, 0x19, 0x21)
            } else if charging {
                pal.charge
            } else {
                pal.fg
            };
            let track_a = if light { 42 } else { 52 };

            let mut off_segs = Vec::new();
            let mut on_segs = Vec::new();
            for i in 0..SEGS {
                let a = ((i as f32 / SEGS as f32) * 360.0 - 90.0).to_radians();
                let (sn, cs) = a.sin_cos();
                let seg = Shape::Line {
                    x1: 70.0 + 50.0 * cs,
                    y1: 70.0 + 50.0 * sn,
                    x2: 70.0 + 64.5 * cs,
                    y2: 70.0 + 64.5 * sn,
                };
                if i < active_n {
                    on_segs.push(seg);
                } else {
                    off_segs.push(seg);
                }
            }
            if !off_segs.is_empty() {
                paint_shapes_140(&mut cv, &off_segs, 5.4, pal.fg, track_a);
            }
            if !on_segs.is_empty() {
                paint_shapes_140(&mut cv, &on_segs, 5.8, active_col, 255);
            }
            draw_taskbar_themed_icon(&mut cv, style, form, pal.fg, active_col, light);
        }

        // 5. Microsoft · Fluent 2 Acrylic 云母流光（无底部突兀小胶囊）
        GaugeStyle::Fluent => {
            let r = 57.5 * u;
            let sw = (13.2 * u).max(2.4);
            let (c0, c1) = if low && !charging {
                (Rgb(0xE8, 0x11, 0x23), Rgb(0xFF, 0x6B, 0x6B))
            } else if charging {
                (Rgb(0x00, 0x9E, 0xE2), Rgb(0x22, 0xC5, 0x5E))
            } else {
                (Rgb(0x00, 0x78, 0xD4), Rgb(0x26, 0xC6, 0xDA))
            };
            paint_ring_circle(&mut cv, cx, cy, r, sw, pal.fg, pal.track_alpha);
            if has_arc {
                paint_gradient_arc(&mut cv, cx, cy, r, sw, 0.0, sweep, c0, c1, 255);
            }
            draw_taskbar_themed_icon(&mut cv, style, form, pal.fg, c0, light);
        }

        // 6. Linear · 精密矢量轨道
        GaugeStyle::Linear => {
            let r_outer = 64.5 * u;
            let r_main = 55.0 * u;
            let sw_main = (9.4 * u).max(2.0);
            let (c0, c1) = if charging {
                (Rgb(0x63, 0x66, 0xF1), Rgb(0x38, 0xBD, 0xF8))
            } else if low {
                (Rgb(0xEF, 0x44, 0x44), Rgb(0xF8, 0x71, 0x71))
            } else {
                (pal.fg, pal.fg)
            };
            paint_ring_circle(&mut cv, cx, cy, r_outer, (1.4 * u).max(0.95), pal.fg, if light { 54 } else { 68 });
            let ticks = [
                Shape::Line { x1: 70.0, y1: 2.0, x2: 70.0, y2: 9.5 },
                Shape::Line { x1: 130.5, y1: 70.0, x2: 138.0, y2: 70.0 },
                Shape::Line { x1: 70.0, y1: 130.5, x2: 70.0, y2: 138.0 },
                Shape::Line { x1: 2.0, y1: 70.0, x2: 9.5, y2: 70.0 },
            ];
            paint_shapes_140(&mut cv, &ticks, 2.6, pal.fg, if light { 84 } else { 96 });

            paint_ring_circle(&mut cv, cx, cy, r_main, sw_main, pal.fg, pal.track_alpha);
            if has_arc {
                paint_gradient_arc(&mut cv, cx, cy, r_main, sw_main, 0.0, sweep, c0, c1, 255);
                if charging {
                    paint_gradient_arc(
                        &mut cv,
                        cx,
                        cy,
                        r_outer,
                        (2.4 * u).max(1.3),
                        20.0,
                        56.0,
                        Rgb(0x81, 0x8C, 0xF8),
                        Rgb(0x38, 0xBD, 0xF8),
                        245,
                    );
                    let end_a = (sweep - 90.0).to_radians();
                    cv.fill_circle_f(
                        cx + r_main * end_a.cos(),
                        cy + r_main * end_a.sin(),
                        (4.8 * u).max(1.6),
                        Rgb(0x81, 0x8C, 0xF8),
                        255,
                    );
                }
            }
            draw_taskbar_themed_icon(&mut cv, style, form, pal.fg, c0, light);
        }
    }

    GaugeSprite {
        w: cv.w,
        h: cv.h,
        px: cv.px,
    }
}

/// 实心闪电（4×4 超采样抗锯齿）。
pub fn draw_bolt(cv: &mut Canvas, x: i32, y: i32, w: i32, h: i32, color: Rgb, alpha: i32) {
    if w <= 0 || h <= 0 || alpha <= 0 {
        return;
    }
    const PTS: [(f32, f32); 6] = [
        (0.56, 0.00), (0.00, 0.60), (0.40, 0.60), (0.26, 1.00), (1.00, 0.34), (0.52, 0.34),
    ];
    const OFF: [f32; 4] = [0.125, 0.375, 0.625, 0.875];
    let inv_h = 1.0 / h as f32;
    for row in 0..h {
        let mut counts = [0u8; 64];
        let cols = (w as usize).min(counts.len());
        for &sy in &OFF {
            let fy = (row as f32 + sy) * inv_h;
            let mut xs = [0.0f32; 6];
            let mut n = 0;
            for i in 0..PTS.len() {
                let (x0, y0) = PTS[i];
                let (x1, y1) = PTS[(i + 1) % PTS.len()];
                if (y0 <= fy) != (y1 <= fy) {
                    xs[n] = x0 + (fy - y0) * (x1 - x0) / (y1 - y0);
                    n += 1;
                }
            }
            xs[..n].sort_by(|a, b| a.total_cmp(b));
            let mut k = 0;
            while k + 1 < n {
                let (xa, xb) = (xs[k] * w as f32, xs[k + 1] * w as f32);
                let c0 = (xa.floor() as i32).max(0) as usize;
                let c1 = (xb.ceil() as i32).min(cols as i32) as usize;
                for (off, slot) in counts[c0..c1].iter_mut().enumerate() {
                    let base = (c0 + off) as f32;
                    for &sx in &OFF {
                        let px = base + sx;
                        if px >= xa && px <= xb {
                            *slot += 1;
                        }
                    }
                }
                k += 2;
            }
        }
        for (col, &hit) in counts[..cols].iter().enumerate() {
            if hit > 0 {
                cv.blend(x + col as i32, y + row, color, alpha * hit as i32 / 16);
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn all_six_ring_styles_and_all_nine_forms_rasterize_cleanly() {
        for style in GaugeStyle::RINGS {
            for form in Form::ALL {
                let sp = render_gauge_sprite(style, form, 39, Some(72), false, false, true);
                let lit = sp.px.iter().filter(|&&p| (p >> 24) > 128).count();
                assert!(lit >= 50, "{style:?} / {form:?} 精灵有效像素过少: {lit}");
            }
        }
        // 可选 QA 精灵图导出：仅当设置环境变量 WMON_DUMP_QA_PPM 时输出真实 39px 任务栏像素表（2× 放大便于逐像素审查）
        if let Ok(out_path) = std::env::var("WMON_DUMP_QA_PPM") {
            let side = 45i32; // GAUGE_DP = 30 @ 150% DPI = 45px 真实任务栏物理像素
            let scale = 3i32; // 3× 整数倍近邻放大，清晰暴露每一个真实任务栏像素
            let pad = 8i32;
            let cell = side + pad * 2;
            let cols = Form::ALL.len() as i32;
            let rows = (GaugeStyle::RINGS.len() * 2) as i32; // 上半 6 行浅色任务栏，下半 6 行深色任务栏
            let w = (cols * cell) * scale;
            let h = (rows * cell) * scale;
            let mut rgb = vec![0u8; (w * h * 3) as usize];
            for (pass, (light, bg)) in [(true, (0xF3u8, 0xF4u8, 0xF7u8)), (false, (0x1Cu8, 0x1Du8, 0x22u8))]
                .into_iter()
                .enumerate()
            {
                for (si, &style) in GaugeStyle::RINGS.iter().enumerate() {
                    let row = (pass * GaugeStyle::RINGS.len() + si) as i32;
                    for (fi, &form) in Form::ALL.iter().enumerate() {
                        let charging = fi % 3 == 2; // 每行穿插充电态验证
                        let sp = render_gauge_sprite(style, form, side, Some(72), charging, false, light);
                        let ox = fi as i32 * cell;
                        let oy = row * cell;
                        for cy in 0..cell {
                            for cx in 0..cell {
                                let (mut r, mut g, mut b) = bg;
                                let sx = cx - pad;
                                let sy = cy - pad;
                                if sx >= 0 && sx < side && sy >= 0 && sy < side {
                                    let p = sp.px[(sy * side + sx) as usize];
                                    let a = (p >> 24) & 0xFF;
                                    let pr = (p >> 16) & 0xFF;
                                    let pg = (p >> 8) & 0xFF;
                                    let pb = p & 0xFF;
                                    let inv = 255 - a;
                                    r = (pr + (r as u32 * inv + 127) / 255).min(255) as u8;
                                    g = (pg + (g as u32 * inv + 127) / 255).min(255) as u8;
                                    b = (pb + (b as u32 * inv + 127) / 255).min(255) as u8;
                                }
                                for dy in 0..scale {
                                    for dx in 0..scale {
                                        let px = (ox + cx) * scale + dx;
                                        let py = (oy + cy) * scale + dy;
                                        let idx = ((py * w + px) * 3) as usize;
                                        rgb[idx] = r;
                                        rgb[idx + 1] = g;
                                        rgb[idx + 2] = b;
                                    }
                                }
                            }
                        }
                    }
                }
            }
            let header = format!("P6\n{w} {h}\n255\n");
            let mut out = Vec::with_capacity(header.len() + rgb.len());
            out.extend_from_slice(header.as_bytes());
            out.extend_from_slice(&rgb);
            let _ = std::fs::write(out_path, out);
        }
    }
}
