//! 统一矢量渲染管线：Canvas + Lucide SDF 图标 + 圆环/点阵电量表 + 统一色彩语义。
//!
//! 原 `canvas.rs` + `icons.rs` + `gauge.rs` 合并精简，消除重复缓存与手写光栅化。

use wmon_core::{Form, GaugeStyle};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Rgb(pub u8, pub u8, pub u8);

/// 统一全应用的色彩系统（与 Apple macOS / Win11 语义色对齐，深浅任务栏高对比度）。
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
                fg: Rgb(0x1A, 0x1A, 0x1A),
                charge: Rgb(0x1E, 0x8E, 0x3E), // 浅底高对比 Apple/Google 绿
                low: Rgb(0xD7, 0x00, 0x15),    // Apple System Red Light
                badge_cutout: Rgb(0xF3, 0xF3, 0xF3),
                track_alpha: 46,
                hover_bg: Rgb(0x00, 0x00, 0x00),
                hover_alpha: 16,
                hover_border_alpha: 24,
            }
        } else {
            Self {
                fg: Rgb(0xFF, 0xFF, 0xFF),
                charge: Rgb(0x30, 0xD1, 0x58), // Apple System Green Dark
                low: Rgb(0xFF, 0x45, 0x3A),    // Apple System Red Dark
                badge_cutout: Rgb(0x1C, 0x1C, 0x1E),
                track_alpha: 62,
                hover_bg: Rgb(0xFF, 0xFF, 0xFF),
                hover_alpha: 22,
                hover_border_alpha: 32,
            }
        }
    }

    /// 优先级：充电（绿） > 低电量（红） > 正常（前景色）。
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

    pub fn fill_circle(&mut self, cx: i32, cy: i32, r: i32, c: Rgb, alpha: i32) {
        if r <= 0 {
            return;
        }
        let rf = r as f32;
        for dy in -r..=r {
            for dx in -r..=r {
                let d = ((dx * dx + dy * dy) as f32).sqrt() - rf;
                let cover = (0.5 - d).clamp(0.0, 1.0);
                if cover > 0.0 {
                    self.blend(cx + dx, cy + dy, c, (cover * alpha as f32) as i32);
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
                let d = (qx.max(0.0).hypot(qy.max(0.0))) + qx.max(qy).min(0.0) - r;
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
// 矢量图元与 SDF 光栅化（Lucide 24×24 网格）
// ---------------------------------------------------------------------------

pub const VIEWBOX: f32 = 24.0;
pub const ICON_STROKE: f32 = 2.15;
pub const GAUGE_DP: i32 = 24;
pub const GAUGE_GLYPH_DP: i32 = 13;
pub const GAUGE_R: f32 = 9.8;
pub const GAUGE_STROKE: f32 = 2.35;
pub const DIAL_SEGMENTS: usize = 12;
pub const BADGE_R: f32 = 3.1;
pub const BADGE_DIST: f32 = 8.2;

#[derive(Clone, Copy)]
pub enum Shape {
    Line { x1: f32, y1: f32, x2: f32, y2: f32 },
    Circle { cx: f32, cy: f32, r: f32 },
    RoundRect { x: f32, y: f32, w: f32, h: f32, rx: f32 },
    Arc { cx: f32, cy: f32, r: f32, start: f32, sweep: f32 },
}

const MOUSE: &[Shape] = &[
    Shape::RoundRect { x: 5.0, y: 2.0, w: 14.0, h: 20.0, rx: 7.0 },
    Shape::Line { x1: 12.0, y1: 6.0, x2: 12.0, y2: 10.0 },
];
const KEYBOARD: &[Shape] = &[
    Shape::RoundRect { x: 2.0, y: 4.0, w: 20.0, h: 16.0, rx: 2.0 },
    Shape::Line { x1: 6.0, y1: 8.0, x2: 6.0, y2: 8.0 },
    Shape::Line { x1: 10.0, y1: 8.0, x2: 10.0, y2: 8.0 },
    Shape::Line { x1: 14.0, y1: 8.0, x2: 14.0, y2: 8.0 },
    Shape::Line { x1: 18.0, y1: 8.0, x2: 18.0, y2: 8.0 },
    Shape::Line { x1: 8.0, y1: 12.0, x2: 8.0, y2: 12.0 },
    Shape::Line { x1: 12.0, y1: 12.0, x2: 12.0, y2: 12.0 },
    Shape::Line { x1: 16.0, y1: 12.0, x2: 16.0, y2: 12.0 },
    Shape::Line { x1: 7.0, y1: 16.0, x2: 17.0, y2: 16.0 },
];
const GAMEPAD: &[Shape] = &[
    Shape::RoundRect { x: 2.0, y: 6.0, w: 20.0, h: 12.0, rx: 4.0 },
    Shape::Line { x1: 6.0, y1: 12.0, x2: 10.0, y2: 12.0 },
    Shape::Line { x1: 8.0, y1: 10.0, x2: 8.0, y2: 14.0 },
    Shape::Line { x1: 16.0, y1: 13.0, x2: 16.0, y2: 13.0 },
    Shape::Line { x1: 18.0, y1: 11.0, x2: 18.0, y2: 11.0 },
];
const HEADPHONES: &[Shape] = &[
    Shape::Arc { cx: 12.0, cy: 12.0, r: 9.0, start: 180.0, sweep: 180.0 },
    Shape::RoundRect { x: 3.0, y: 14.0, w: 5.0, h: 7.0, rx: 2.0 },
    Shape::RoundRect { x: 16.0, y: 14.0, w: 5.0, h: 7.0, rx: 2.0 },
];
const EARBUDS: &[Shape] = &[
    Shape::RoundRect { x: 3.0, y: 4.0, w: 7.0, h: 9.0, rx: 3.5 },
    Shape::Line { x1: 6.5, y1: 13.0, x2: 6.5, y2: 18.0 },
    Shape::RoundRect { x: 14.0, y: 4.0, w: 7.0, h: 9.0, rx: 3.5 },
    Shape::Line { x1: 17.5, y1: 13.0, x2: 17.5, y2: 18.0 },
];
const HEADSET_MIC: &[Shape] = &[
    Shape::Arc { cx: 12.0, cy: 12.0, r: 9.0, start: 180.0, sweep: 180.0 },
    Shape::RoundRect { x: 3.0, y: 11.0, w: 5.0, h: 7.0, rx: 2.0 },
    Shape::RoundRect { x: 16.0, y: 11.0, w: 5.0, h: 7.0, rx: 2.0 },
    Shape::Line { x1: 21.0, y1: 16.0, x2: 21.0, y2: 18.0 },
    Shape::Arc { cx: 17.0, cy: 18.0, r: 4.0, start: 0.0, sweep: 90.0 },
    Shape::Line { x1: 17.0, y1: 22.0, x2: 12.0, y2: 22.0 },
];
const SPEAKER: &[Shape] = &[
    Shape::RoundRect { x: 4.0, y: 2.0, w: 16.0, h: 20.0, rx: 2.0 },
    Shape::Circle { cx: 12.0, cy: 14.0, r: 4.0 },
    Shape::Line { x1: 12.0, y1: 6.0, x2: 12.0, y2: 6.0 },
];
const BLUETOOTH: &[Shape] = &[
    Shape::Line { x1: 7.0, y1: 7.0, x2: 17.0, y2: 17.0 },
    Shape::Line { x1: 17.0, y1: 17.0, x2: 12.0, y2: 22.0 },
    Shape::Line { x1: 12.0, y1: 22.0, x2: 12.0, y2: 2.0 },
    Shape::Line { x1: 12.0, y1: 2.0, x2: 17.0, y2: 7.0 },
    Shape::Line { x1: 17.0, y1: 7.0, x2: 7.0, y2: 17.0 },
];
const DEVICE: &[Shape] = &[
    Shape::Circle { cx: 10.0, cy: 7.0, r: 1.0 },
    Shape::Circle { cx: 4.0, cy: 20.0, r: 1.0 },
    Shape::Line { x1: 4.7, y1: 19.3, x2: 19.0, y2: 5.0 },
];

pub fn icon_shapes(form: Form) -> &'static [Shape] {
    match form {
        Form::Mouse => MOUSE,
        Form::Keyboard => KEYBOARD,
        Form::Gamepad => GAMEPAD,
        Form::Headphone => HEADPHONES,
        Form::Earbuds => EARBUDS,
        Form::HeadsetMic => HEADSET_MIC,
        Form::Speaker => SPEAKER,
        Form::Bluetooth => BLUETOOTH,
        Form::Device => DEVICE,
    }
}

pub fn gauge_glyph_dp(form: Form) -> i32 {
    match form {
        Form::Keyboard | Form::Gamepad | Form::Speaker => GAUGE_GLYPH_DP * 7 / 8,
        _ => GAUGE_GLYPH_DP,
    }
}

pub fn rasterize_shapes(shapes: &[Shape], stroke_w: f32, side: i32) -> Mask {
    if side <= 0 || shapes.is_empty() {
        return Mask::default();
    }
    let mut alpha = vec![0u8; (side * side) as usize];
    let stroke_r = (stroke_w * 0.5).max(0.0);
    let scale = side as f32 / VIEWBOX;
    let inv_scale = 1.0 / scale;
    let cutoff = stroke_r + 0.5 * inv_scale;

    for row in 0..side {
        let gy = (row as f32 + 0.5) * inv_scale;
        for col in 0..side {
            let gx = (col as f32 + 0.5) * inv_scale;
            let mut best = cutoff;
            for s in shapes {
                let d = shape_distance(s, gx, gy, best);
                if d < best {
                    best = d;
                }
            }
            if best < cutoff {
                let cover = (0.5 - (best - stroke_r) * scale).clamp(0.0, 1.0);
                if cover > 0.0 {
                    alpha[(row * side + col) as usize] = (cover * 255.0) as u8;
                }
            }
        }
    }
    Mask { w: side, h: side, alpha }
}

fn shape_distance(s: &Shape, px: f32, py: f32, best: f32) -> f32 {
    match *s {
        Shape::Line { x1, y1, x2, y2 } => {
            if px < x1.min(x2) - best || px > x1.max(x2) + best || py < y1.min(y2) - best || py > y1.max(y2) + best {
                return best;
            }
            let (dx, dy) = (x2 - x1, y2 - y1);
            let len2 = dx * dx + dy * dy;
            let t = if len2 > 1e-9 { (((px - x1) * dx + (py - y1) * dy) / len2).clamp(0.0, 1.0) } else { 0.0 };
            let d2 = (px - (x1 + t * dx)).powi(2) + (py - (y1 + t * dy)).powi(2);
            if d2 < best * best { d2.sqrt() } else { best }
        }
        Shape::Circle { cx, cy, r } => ((px - cx).hypot(py - cy) - r).abs(),
        Shape::RoundRect { x, y, w, h, rx } => {
            let (cx, cy) = (x + w * 0.5, y + h * 0.5);
            let qx = (px - cx).abs() - (w * 0.5 - rx);
            let qy = (py - cy).abs() - (h * 0.5 - rx);
            (qx.max(0.0).hypot(qy.max(0.0)) + qx.max(qy).min(0.0) - rx).abs()
        }
        Shape::Arc { cx, cy, r, start, sweep } => {
            let (rx, ry) = (px - cx, py - cy);
            let ring_d = (rx.hypot(ry) - r).abs();
            if ring_d >= best {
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
                ring_d
            } else {
                let a0 = start.to_radians();
                let a1 = (start + sweep).to_radians();
                let d0 = (px - (cx + r * a0.cos())).powi(2) + (py - (cy + r * a0.sin())).powi(2);
                let d1 = (px - (cx + r * a1.cos())).powi(2) + (py - (cy + r * a1.sin())).powi(2);
                let d2 = d0.min(d1);
                if d2 < best * best { d2.sqrt() } else { best }
            }
        }
    }
}

#[derive(Clone, Default)]
pub struct GaugeMasks {
    pub track: Option<Mask>,
    pub active: Option<Mask>,
}

/// 生成圆环或点阵电量表两层掩膜（精准按真实电量绘制，充电态不再把 12 格全刷满遮盖真实进度）。
pub fn build_gauge_masks(style: GaugeStyle, side: i32, percent: u8, charging: bool) -> GaugeMasks {
    if side <= 0 {
        return GaugeMasks::default();
    }
    let frac = (percent.min(100) as f32 / 100.0).clamp(0.0, 1.0);
    match style {
        GaugeStyle::Ring => {
            let track = Some(rasterize_shapes(
                &[Shape::Arc { cx: 12.0, cy: 12.0, r: GAUGE_R, start: -90.0, sweep: 359.6 }],
                GAUGE_STROKE,
                side,
            ));
            // 充电时即使电量为 0% 也保留最小 8% 绿弧，确保充电色可见
            let eff_frac = if charging { frac.max(0.08) } else { frac };
            let active = (eff_frac > 0.004).then(|| {
                let sweep = (eff_frac * 360.0).min(359.6);
                rasterize_shapes(
                    &[Shape::Arc { cx: 12.0, cy: 12.0, r: GAUGE_R, start: -90.0, sweep }],
                    GAUGE_STROKE,
                    side,
                )
            });
            GaugeMasks { track, active }
        }
        GaugeStyle::Dial => {
            let step = 250.0 / (DIAL_SEGMENTS - 1) as f32;
            let mut segs = Vec::with_capacity(DIAL_SEGMENTS);
            for i in 0..DIAL_SEGMENTS {
                let a = (-215.0 + i as f32 * step).to_radians();
                let (s, c) = a.sin_cos();
                segs.push(Shape::Line {
                    x1: 12.0 + 8.6 * c,
                    y1: 12.0 + 8.6 * s,
                    x2: 12.0 + 11.2 * c,
                    y2: 12.0 + 11.2 * s,
                });
            }
            let mut active_n = (frac * DIAL_SEGMENTS as f32).round() as usize;
            if (frac > 0.005 || charging) && active_n == 0 {
                active_n = 1;
            }
            active_n = active_n.min(DIAL_SEGMENTS);
            GaugeMasks {
                track: (active_n < DIAL_SEGMENTS).then(|| rasterize_shapes(&segs[active_n..], 2.0, side)),
                active: (active_n > 0).then(|| rasterize_shapes(&segs[..active_n], 2.0, side)),
            }
        }
        GaugeStyle::Text => GaugeMasks::default(),
    }
}

pub fn badge_center(side: i32) -> (i32, i32) {
    let u = side as f32 / VIEWBOX;
    let c = side as f32 * 0.5;
    let off = BADGE_DIST * u * std::f32::consts::FRAC_1_SQRT_2;
    ((c + off).round() as i32, (c + off).round() as i32)
}

pub fn badge_bolt_size(side: i32) -> (i32, i32) {
    let u = side as f32 / VIEWBOX;
    let br = ((BADGE_R * u).round() as i32).max(3);
    let bh = ((br * 2) as f32 * 0.80).round() as i32;
    let bw = (bh as f32 * 0.80).round() as i32;
    (bw.max(3), bh.max(3))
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
    fn ring_and_inner_icons_rasterize_cleanly() {
        for form in [Form::Mouse, Form::Keyboard, Form::Gamepad, Form::Headphone] {
            let glyph_px = (gauge_glyph_dp(form) * 144 + 48) / 96;
            let gm = rasterize_shapes(icon_shapes(form), ICON_STROKE, glyph_px);
            let lit = gm.alpha.iter().filter(|&&a| a > 128).count();
            assert!(lit >= 12, "{form:?} 内嵌图标像素过少: {lit}");
        }
        let ring = build_gauge_masks(GaugeStyle::Ring, 36, 85, true);
        assert!(ring.track.unwrap().alpha.iter().any(|&a| a > 128));
        assert!(ring.active.unwrap().alpha.iter().any(|&a| a > 128));

        let dial = build_gauge_masks(GaugeStyle::Dial, 36, 50, true);
        assert!(dial.track.unwrap().alpha.iter().any(|&a| a > 128));
        assert!(dial.active.unwrap().alpha.iter().any(|&a| a > 128));
    }
}
