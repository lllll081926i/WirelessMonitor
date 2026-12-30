//! GPU 硬件加速矢量图形 + 内嵌 Pulse Ring 高清品牌 Logo。

use std::f32::consts::PI;
use std::sync::{Arc, OnceLock};

use gpui::{
    canvas, img, point, px, rgb, rgba, Bounds, Hsla, Image, ImageFormat, IntoElement,
    PathBuilder, Pixels, Styled, Window,
};
use wmon_core::{Form, GaugeStyle};

const LOGO_PNG: &[u8] = include_bytes!("../assets/logo_128.png");

fn cached_logo() -> Arc<Image> {
    static LOGO: OnceLock<Arc<Image>> = OnceLock::new();
    Arc::clone(LOGO.get_or_init(|| Arc::new(Image::from_bytes(ImageFormat::Png, LOGO_PNG.to_vec()))))
}

/// 品牌高清 Squircle Logo（Pulse Ring 暗夜玻璃光环，与 `res/app.ico` 完全一致）。
pub fn brand_logo(size: f32) -> impl IntoElement {
    img(cached_logo()).size(px(size))
}

fn stroke_line(w: &mut Window, x0: f32, y0: f32, x1: f32, y1: f32, width: f32, color: Hsla) {
    let mut b = PathBuilder::stroke(px(width));
    b.move_to(point(px(x0), px(y0)));
    b.line_to(point(px(x1), px(y1)));
    if let Ok(path) = b.build() {
        w.paint_path(path, color);
    }
}

#[allow(clippy::too_many_arguments)]
fn stroke_arc(
    w: &mut Window,
    cx: f32,
    cy: f32,
    r: f32,
    start_deg: f32,
    sweep_deg: f32,
    width: f32,
    color: Hsla,
) {
    if sweep_deg.abs() < 0.5 || r <= 0.2 {
        return;
    }
    let full = sweep_deg.abs() >= 359.0;
    let steps = ((sweep_deg.abs() / 4.5).ceil() as usize).clamp(14, 80);
    let mut b = PathBuilder::stroke(px(width));
    for i in 0..=steps {
        let deg = start_deg + sweep_deg * (i as f32 / steps as f32);
        let rad = deg * PI / 180.0;
        let pt = point(px(cx + r * rad.cos()), px(cy + r * rad.sin()));
        if i == 0 {
            b.move_to(pt);
        } else {
            b.line_to(pt);
        }
    }
    if full {
        b.close();
    }
    if let Ok(path) = b.build() {
        w.paint_path(path, color);
    }
}

fn fill_circle(w: &mut Window, cx: f32, cy: f32, r: f32, color: Hsla) {
    let steps = 32;
    let mut b = PathBuilder::fill();
    for i in 0..steps {
        let a = 2.0 * PI * (i as f32 / steps as f32);
        let pt = point(px(cx + r * a.cos()), px(cy + r * a.sin()));
        if i == 0 {
            b.move_to(pt);
        } else {
            b.line_to(pt);
        }
    }
    b.close();
    if let Ok(path) = b.build() {
        w.paint_path(path, color);
    }
}

#[allow(clippy::too_many_arguments)]
fn stroke_round_rect(
    w: &mut Window,
    x: f32,
    y: f32,
    rw: f32,
    rh: f32,
    rx: f32,
    stroke: f32,
    color: Hsla,
) {
    let r = rx.min(rw * 0.5).min(rh * 0.5);
    let mut b = PathBuilder::stroke(px(stroke));
    let seg = 6;
    let corners = [
        (x + rw - r, y + r, -90.0f32, 0.0f32),
        (x + rw - r, y + rh - r, 0.0, 90.0),
        (x + r, y + rh - r, 90.0, 180.0),
        (x + r, y + r, 180.0, 270.0),
    ];
    let mut first = true;
    for (cx, cy, a0, a1) in corners {
        for i in 0..=seg {
            let a = (a0 + (a1 - a0) * (i as f32 / seg as f32)) * PI / 180.0;
            let pt = point(px(cx + r * a.cos()), px(cy + r * a.sin()));
            if first {
                b.move_to(pt);
                first = false;
            } else {
                b.line_to(pt);
            }
        }
    }
    b.close();
    if let Ok(path) = b.build() {
        w.paint_path(path, color);
    }
}

pub fn paint_bolt(w: &mut Window, ox: f32, oy: f32, bw: f32, bh: f32, color: Hsla) {
    const PTS: [(f32, f32); 6] = [
        (0.56, 0.00), (0.00, 0.60), (0.40, 0.60),
        (0.26, 1.00), (1.00, 0.34), (0.52, 0.34),
    ];
    let mut b = PathBuilder::fill();
    for (i, (px_n, py_n)) in PTS.iter().enumerate() {
        let pt = point(px(ox + px_n * bw), px(oy + py_n * bh));
        if i == 0 {
            b.move_to(pt);
        } else {
            b.line_to(pt);
        }
    }
    b.close();
    if let Ok(path) = b.build() {
        w.paint_path(path, color);
    }
}

pub fn paint_form_in_rect(w: &mut Window, ox: f32, oy: f32, side: f32, form: Form, color: Hsla) {
    let s = side / 24.0;
    let sw = (2.05 * s).max(1.3);
    let tx = |v: f32| ox + v * s;
    let ty = |v: f32| oy + v * s;

    match form {
        Form::Mouse => {
            stroke_round_rect(w, tx(5.0), ty(2.0), 14.0 * s, 20.0 * s, 7.0 * s, sw, color);
            stroke_line(w, tx(12.0), ty(6.0), tx(12.0), ty(10.0), sw, color);
        }
        Form::Keyboard => {
            stroke_round_rect(w, tx(2.0), ty(4.0), 20.0 * s, 16.0 * s, 2.2 * s, sw, color);
            for (x, y) in [
                (6.5, 8.5), (10.2, 8.5), (13.8, 8.5), (17.5, 8.5),
                (8.0, 12.2), (12.0, 12.2), (16.0, 12.2),
            ] {
                fill_circle(w, tx(x), ty(y), (1.05 * s).max(0.85), color);
            }
            stroke_line(w, tx(7.0), ty(16.0), tx(17.0), ty(16.0), sw, color);
        }
        Form::Gamepad => {
            stroke_round_rect(w, tx(2.0), ty(6.0), 20.0 * s, 12.0 * s, 4.0 * s, sw, color);
            stroke_line(w, tx(6.0), ty(12.0), tx(10.0), ty(12.0), sw, color);
            stroke_line(w, tx(8.0), ty(10.0), tx(8.0), ty(14.0), sw, color);
            fill_circle(w, tx(15.8), ty(13.2), (1.1 * s).max(0.9), color);
            fill_circle(w, tx(18.0), ty(10.8), (1.1 * s).max(0.9), color);
        }
        Form::Headphone => {
            stroke_arc(w, tx(12.0), ty(12.0), 9.0 * s, 180.0, 180.0, sw, color);
            stroke_round_rect(w, tx(3.0), ty(14.0), 5.0 * s, 7.0 * s, 2.0 * s, sw, color);
            stroke_round_rect(w, tx(16.0), ty(14.0), 5.0 * s, 7.0 * s, 2.0 * s, sw, color);
        }
        Form::Earbuds => {
            stroke_round_rect(w, tx(3.0), ty(4.0), 7.0 * s, 9.0 * s, 3.5 * s, sw, color);
            stroke_line(w, tx(6.5), ty(13.0), tx(6.5), ty(18.5), sw, color);
            stroke_round_rect(w, tx(14.0), ty(4.0), 7.0 * s, 9.0 * s, 3.5 * s, sw, color);
            stroke_line(w, tx(17.5), ty(13.0), tx(17.5), ty(18.5), sw, color);
        }
        Form::HeadsetMic => {
            stroke_arc(w, tx(12.0), ty(12.0), 9.0 * s, 180.0, 180.0, sw, color);
            stroke_round_rect(w, tx(3.0), ty(11.0), 5.0 * s, 7.0 * s, 2.0 * s, sw, color);
            stroke_round_rect(w, tx(16.0), ty(11.0), 5.0 * s, 7.0 * s, 2.0 * s, sw, color);
            stroke_line(w, tx(21.0), ty(16.0), tx(21.0), ty(18.0), sw, color);
            stroke_arc(w, tx(17.0), ty(18.0), 4.0 * s, 0.0, 90.0, sw, color);
            stroke_line(w, tx(17.0), ty(22.0), tx(12.0), ty(22.0), sw, color);
        }
        Form::Speaker => {
            stroke_round_rect(w, tx(4.0), ty(2.0), 16.0 * s, 20.0 * s, 2.2 * s, sw, color);
            stroke_arc(w, tx(12.0), ty(14.0), 4.0 * s, 0.0, 360.0, sw, color);
            fill_circle(w, tx(12.0), ty(6.5), (1.15 * s).max(0.9), color);
        }
        Form::Bluetooth => {
            stroke_line(w, tx(7.0), ty(7.0), tx(17.0), ty(17.0), sw, color);
            stroke_line(w, tx(17.0), ty(17.0), tx(12.0), ty(22.0), sw, color);
            stroke_line(w, tx(12.0), ty(22.0), tx(12.0), ty(2.0), sw, color);
            stroke_line(w, tx(12.0), ty(2.0), tx(17.0), ty(7.0), sw, color);
            stroke_line(w, tx(17.0), ty(7.0), tx(7.0), ty(17.0), sw, color);
        }
        Form::Device => {
            stroke_arc(w, tx(10.0), ty(7.0), 1.5 * s, 0.0, 360.0, sw, color);
            stroke_arc(w, tx(4.5), ty(19.5), 1.5 * s, 0.0, 360.0, sw, color);
            stroke_line(w, tx(5.5), ty(18.5), tx(19.0), ty(5.0), sw, color);
        }
    }
}

pub fn form_icon(form: Form, size: f32, color: Hsla) -> impl IntoElement {
    canvas(
        |bounds, _, _| bounds,
        move |bounds: Bounds<Pixels>, _, window, _| {
            let ox: f32 = bounds.origin.x.into();
            let oy: f32 = bounds.origin.y.into();
            let side: f32 = bounds.size.width.min(bounds.size.height).into();
            paint_form_in_rect(window, ox, oy, side, form, color);
        },
    )
    .size(px(size))
}

pub fn bolt_icon(width: f32, height: f32, color: Hsla) -> impl IntoElement {
    canvas(
        |bounds, _, _| bounds,
        move |bounds: Bounds<Pixels>, _, window, _| {
            let ox: f32 = bounds.origin.x.into();
            let oy: f32 = bounds.origin.y.into();
            let w: f32 = bounds.size.width.into();
            let h: f32 = bounds.size.height.into();
            paint_bolt(window, ox, oy, w, h, color);
        },
    )
    .w(px(width))
    .h(px(height))
}

/// Apple Battery Widget 风格的彩色能量环（用于设备 Bento 卡片主视觉）。
#[allow(clippy::too_many_arguments)]
pub fn device_hero_ring(
    form: Form,
    percent: Option<f32>,
    charging: bool,
    ring_color: Hsla,
    icon_color: Hsla,
    halo_bg: Hsla,
    cutout_bg: Hsla,
    size: f32,
) -> impl IntoElement {
    let mut track = ring_color;
    track.a = 0.16;

    canvas(
        |bounds, _, _| bounds,
        move |bounds: Bounds<Pixels>, _, window, _| {
            let ox: f32 = bounds.origin.x.into();
            let oy: f32 = bounds.origin.y.into();
            let side: f32 = bounds.size.width.min(bounds.size.height).into();
            let s = side / 24.0;
            let cx = ox + side * 0.5;
            let cy = oy + side * 0.5;

            // 柔和内发光底圆
            fill_circle(window, cx, cy, 8.2 * s, halo_bg);
            // 轨道底环
            stroke_arc(window, cx, cy, 10.0 * s, -90.0, 360.0, 2.2 * s, track);
            // 彩色电量弧
            let frac = percent.unwrap_or(0.0).clamp(0.0, 100.0) / 100.0;
            let ef = if charging { frac.max(0.08) } else { frac };
            if (percent.is_some() || charging) && ef > 0.004 {
                stroke_arc(
                    window,
                    cx,
                    cy,
                    10.0 * s,
                    -90.0,
                    (ef * 360.0).min(360.0),
                    2.25 * s,
                    ring_color,
                );
            }
            // 居中高清设备图标
            let gside = side * 0.44;
            paint_form_in_rect(
                window,
                ox + (side - gside) * 0.5,
                oy + (side - gside) * 0.5,
                gside,
                form,
                icon_color,
            );
            // 充电角标
            if charging {
                let off = 8.4 * s * std::f32::consts::FRAC_1_SQRT_2;
                let bcx = cx + off;
                let bcy = cy + off;
                let br = (3.4 * s).max(5.5);
                fill_circle(window, bcx, bcy, br, cutout_bg);
                let bh = br * 1.65;
                let bw = bh * 0.70;
                paint_bolt(window, bcx - bw * 0.5, bcy - bh * 0.5, bw, bh, ring_color);
            }
        },
    )
    .size(px(size))
}

/// 与任务栏 1:1 对齐的电量圆环 / 点阵预览元素。
pub fn gauge_visual(
    style: GaugeStyle,
    form: Form,
    percent: Option<u8>,
    charging: bool,
    low: bool,
    size: f32,
    light_bg: bool,
) -> impl IntoElement {
    let fg: Hsla = if light_bg { rgb(0x1A1A1A).into() } else { rgb(0xFFFFFF).into() };
    let charge: Hsla = if light_bg { rgb(0x1E8E3E).into() } else { rgb(0x30D158).into() };
    let low_c: Hsla = if light_bg { rgb(0xD70015).into() } else { rgb(0xFF453A).into() };
    let cutout: Hsla = if light_bg { rgb(0xE9EDF4).into() } else { rgb(0x18181B).into() };
    let track: Hsla = if light_bg { rgba(0x1A1A1A30).into() } else { rgba(0xFFFFFF3A).into() };
    let dial_chg_track: Hsla = if light_bg { rgba(0x1E8E3E48).into() } else { rgba(0x30D15848).into() };

    let accent = if charging { charge } else if low { low_c } else { fg };

    canvas(
        |bounds, _, _| bounds,
        move |bounds: Bounds<Pixels>, _, window, _| {
            let ox: f32 = bounds.origin.x.into();
            let oy: f32 = bounds.origin.y.into();
            let side: f32 = bounds.size.width.min(bounds.size.height).into();
            let s = side / 24.0;
            let cx = ox + side * 0.5;
            let cy = oy + side * 0.5;
            let frac = (percent.unwrap_or(0).min(100) as f32) / 100.0;

            match style {
                GaugeStyle::Ring => {
                    stroke_arc(window, cx, cy, 9.8 * s, -90.0, 360.0, 2.35 * s, track);
                    if percent.is_some() || charging {
                        let ef = if charging { frac.max(0.08) } else { frac };
                        if ef > 0.004 {
                            stroke_arc(window, cx, cy, 9.8 * s, -90.0, (ef * 360.0).min(360.0), 2.35 * s, accent);
                        }
                    }
                }
                GaugeStyle::Dial => {
                    let segs = 12usize;
                    let step = 250.0 / (segs - 1) as f32;
                    let mut active_n = (frac * segs as f32).round() as usize;
                    if (frac > 0.005 || charging) && active_n == 0 {
                        active_n = 1;
                    }
                    active_n = active_n.min(segs);
                    for i in 0..segs {
                        let a = (-215.0 + i as f32 * step) * PI / 180.0;
                        let (sn, cs) = a.sin_cos();
                        let col = if i < active_n && (percent.is_some() || charging) {
                            accent
                        } else if charging {
                            dial_chg_track
                        } else {
                            track
                        };
                        stroke_line(
                            window,
                            cx + 8.6 * s * cs,
                            cy + 8.6 * s * sn,
                            cx + 11.2 * s * cs,
                            cy + 11.2 * s * sn,
                            1.95 * s,
                            col,
                        );
                    }
                }
                GaugeStyle::Text => {}
            }

            let glyph_ratio = match form {
                Form::Keyboard | Form::Gamepad | Form::Speaker => 0.46,
                _ => 0.52,
            };
            let gside = side * glyph_ratio;
            paint_form_in_rect(
                window,
                ox + (side - gside) * 0.5,
                oy + (side - gside) * 0.5,
                gside,
                form,
                fg,
            );

            if charging {
                let off = 8.2 * s * std::f32::consts::FRAC_1_SQRT_2;
                let bcx = cx + off;
                let bcy = cy + off;
                let br = (3.3 * s).max(3.5);
                fill_circle(window, bcx, bcy, br, cutout);
                let bh = br * 1.65;
                let bw = bh * 0.72;
                paint_bolt(window, bcx - bw * 0.5, bcy - bh * 0.5, bw, bh, charge);
            }
        },
    )
    .size(px(size))
}

/// 侧边栏纯图标按钮：可平滑旋转的刷新矢量图标。
pub fn refresh_icon_rot(size: f32, color: Hsla, angle_rad: f32) -> impl IntoElement {
    canvas(
        |bounds, _, _| bounds,
        move |bounds: Bounds<Pixels>, _, window, _| {
            let ox: f32 = bounds.origin.x.into();
            let oy: f32 = bounds.origin.y.into();
            let side: f32 = bounds.size.width.min(bounds.size.height).into();
            let s = side / 24.0;
            let sw = (2.0 * s).max(1.35);
            let cx = ox + side * 0.5;
            let cy = oy + side * 0.5;
            let deg_off = angle_rad.to_degrees();
            stroke_arc(window, cx, cy, 7.8 * s, -45.0 + deg_off, 295.0, sw, color);
            let (sn, cs) = angle_rad.sin_cos();
            let rot = |vx: f32, vy: f32| {
                let dx = (vx - 12.0) * s;
                let dy = (vy - 12.0) * s;
                (cx + dx * cs - dy * sn, cy + dx * sn + dy * cs)
            };
            let (ax, ay) = rot(17.5, 4.0);
            let (bx, by) = rot(17.8, 8.2);
            let (ex, ey) = rot(13.6, 8.2);
            stroke_line(window, ax, ay, bx, by, sw, color);
            stroke_line(window, ex, ey, bx, by, sw, color);
        },
    )
    .size(px(size))
}

/// 侧边栏纯图标按钮：日月丝滑旋转渐变切换图标（0.0 = 弯月，1.0 = 太阳）。
pub fn theme_toggle_icon(size: f32, dark_blend: f32, moon_col: Hsla, sun_col: Hsla) -> impl IntoElement {
    let blend = dark_blend.clamp(0.0, 1.0);
    canvas(
        |bounds, _, _| bounds,
        move |bounds: Bounds<Pixels>, _, window, _| {
            let ox: f32 = bounds.origin.x.into();
            let oy: f32 = bounds.origin.y.into();
            let side: f32 = bounds.size.width.min(bounds.size.height).into();
            let s = side / 24.0;
            let sw = (1.95 * s).max(1.3);
            let cx = ox + side * 0.5;
            let cy = oy + side * 0.5;

            if blend < 0.98 {
                let mut mc = moon_col;
                mc.a *= (1.0 - blend).powf(1.2);
                let rot_deg = blend * 65.0;
                let rot_rad = rot_deg.to_radians();
                let (sn, cs) = rot_rad.sin_cos();
                let dx = 3.4 * s;
                let dy = -2.6 * s;
                stroke_arc(window, cx, cy, 7.8 * s, 30.0 + rot_deg, 235.0, sw, mc);
                stroke_arc(
                    window,
                    cx + dx * cs - dy * sn,
                    cy + dx * sn + dy * cs,
                    6.2 * s,
                    68.0 + rot_deg,
                    145.0,
                    sw,
                    mc,
                );
            }
            if blend > 0.02 {
                let mut sc = sun_col;
                sc.a *= blend.powf(1.2);
                let rot_rad = ((1.0 - blend) * -55.0).to_radians();
                stroke_arc(window, cx, cy, 4.2 * s, 0.0, 360.0, sw, sc);
                for i in 0..8 {
                    let a = (i as f32 * 45.0) * PI / 180.0 + rot_rad;
                    let (sn, cs) = a.sin_cos();
                    stroke_line(
                        window,
                        cx + 7.2 * s * cs,
                        cy + 7.2 * s * sn,
                        cx + 9.4 * s * cs,
                        cy + 9.4 * s * sn,
                        sw,
                        sc,
                    );
                }
            }
        },
    )
    .size(px(size))
}

/// 任务栏预览舞台的 GPU 过程式 Bloom 氛围壁纸（零位图开销、柔光层次丰富）。
pub fn stage_backdrop(bar_light: bool) -> impl IntoElement {
    canvas(
        |bounds, _, _| bounds,
        move |bounds: Bounds<Pixels>, _, window, _| {
            let ox: f32 = bounds.origin.x.into();
            let oy: f32 = bounds.origin.y.into();
            let w: f32 = bounds.size.width.into();
            let h: f32 = bounds.size.height.into();
            if w <= 2.0 || h <= 2.0 {
                return;
            }
            // 多层同心柔光球模拟 macOS Sequoia / Windows 11 Bloom 流体光晕
            let orbs: &[(f32, f32, f32, u32, f32)] = if bar_light {
                &[
                    (0.14, 0.18, 0.52, 0x7EB4FF, 0.28),
                    (0.52, -0.10, 0.56, 0x9AD8FF, 0.24),
                    (0.86, 0.22, 0.48, 0xA8B8FF, 0.26),
                    (0.32, 0.85, 0.42, 0x7CE3D8, 0.18),
                ]
            } else {
                &[
                    (0.16, 0.15, 0.54, 0x1D4ED8, 0.30),
                    (0.54, -0.05, 0.58, 0x4338CA, 0.24),
                    (0.86, 0.25, 0.48, 0x0EA5E9, 0.22),
                    (0.72, 0.88, 0.44, 0x10B981, 0.14),
                ]
            };
            for &(fx, fy, fr, hex, max_a) in orbs {
                let cx = ox + w * fx;
                let cy = oy + h * fy;
                let max_r = w.max(h) * fr;
                let layers = 6;
                for i in 0..layers {
                    let frac = 1.0 - (i as f32 / layers as f32);
                    let r = max_r * frac;
                    let mut col: Hsla = rgb(hex).into();
                    col.a = max_a / (layers as f32) * (1.25 - frac * 0.45);
                    fill_circle(window, cx, cy, r, col);
                }
            }
        },
    )
    .size_full()
}

/// 侧边栏 SF-Symbol 风格统一矢量导航图标。
pub fn nav_icon(idx: u8, size: f32, color: Hsla) -> impl IntoElement {
    canvas(
        |bounds, _, _| bounds,
        move |bounds: Bounds<Pixels>, _, window, _| {
            let ox: f32 = bounds.origin.x.into();
            let oy: f32 = bounds.origin.y.into();
            let side: f32 = bounds.size.width.min(bounds.size.height).into();
            let s = side / 24.0;
            let sw = (1.9 * s).max(1.3);
            let tx = |v: f32| ox + v * s;
            let ty = |v: f32| oy + v * s;
            match idx {
                0 => {
                    stroke_round_rect(window, tx(3.0), ty(5.0), 18.0 * s, 14.0 * s, 4.0 * s, sw, color);
                    stroke_line(window, tx(7.5), ty(12.0), tx(11.5), ty(12.0), sw, color);
                    fill_circle(window, tx(16.0), ty(12.0), 1.6 * s, color);
                }
                1 => {
                    stroke_arc(window, tx(12.0), ty(12.0), 8.5 * s, 0.0, 360.0, sw, color);
                    stroke_arc(window, tx(12.0), ty(12.0), 4.2 * s, -90.0, 220.0, sw, color);
                }
                2 => {
                    paint_bolt(window, tx(6.0), ty(3.0), 12.0 * s, 18.0 * s, color);
                }
                _ => {
                    let mut b = PathBuilder::stroke(px(sw));
                    b.move_to(point(px(tx(2.5)), px(ty(12.5))));
                    b.line_to(point(px(tx(7.0)), px(ty(12.5))));
                    b.line_to(point(px(tx(9.8)), px(ty(5.5))));
                    b.line_to(point(px(tx(14.2)), px(ty(18.5))));
                    b.line_to(point(px(tx(17.0)), px(ty(12.5))));
                    b.line_to(point(px(tx(21.5)), px(ty(12.5))));
                    if let Ok(path) = b.build() {
                        window.paint_path(path, color);
                    }
                }
            }
        },
    )
    .size(px(size))
}

/// 窗口控制图标：0 = 最小化，1 = 最大化，2 = 还原，3 = 关闭（1px 锐利几何线条）。
pub fn window_caption_icon(kind: u8, color: Hsla) -> impl IntoElement {
    canvas(
        |_, _, _| {},
        move |bounds, _, window, _| {
            let cx = f32::from(bounds.origin.x) + f32::from(bounds.size.width) * 0.5;
            let cy = f32::from(bounds.origin.y) + f32::from(bounds.size.height) * 0.5;
            let sw = 1.15f32;
            match kind {
                // 最小化：水平细线
                0 => {
                    let mut b = PathBuilder::stroke(px(sw));
                    b.move_to(point(px(cx - 5.0), px(cy)));
                    b.line_to(point(px(cx + 5.0), px(cy)));
                    if let Ok(p) = b.build() {
                        window.paint_path(p, color);
                    }
                }
                // 最大化：单圆角方框
                1 => {
                    stroke_round_rect(window, cx - 4.75, cy - 4.75, 9.5, 9.5, 1.5, sw, color);
                }
                // 还原：前后双层叠方框
                2 => {
                    stroke_round_rect(window, cx - 5.0, cy - 3.0, 8.0, 8.0, 1.2, sw, color);
                    let mut back = PathBuilder::stroke(px(sw));
                    back.move_to(point(px(cx - 2.6), px(cy - 3.0)));
                    back.line_to(point(px(cx - 2.6), px(cy - 5.0)));
                    back.line_to(point(px(cx + 5.0), px(cy - 5.0)));
                    back.line_to(point(px(cx + 5.0), px(cy + 2.6)));
                    back.line_to(point(px(cx + 3.0), px(cy + 2.6)));
                    if let Ok(p) = back.build() {
                        window.paint_path(p, color);
                    }
                }
                // 关闭：锐利对角叉
                _ => {
                    let mut b1 = PathBuilder::stroke(px(1.25));
                    b1.move_to(point(px(cx - 4.8), px(cy - 4.8)));
                    b1.line_to(point(px(cx + 4.8), px(cy + 4.8)));
                    if let Ok(p) = b1.build() {
                        window.paint_path(p, color);
                    }
                    let mut b2 = PathBuilder::stroke(px(1.25));
                    b2.move_to(point(px(cx + 4.8), px(cy - 4.8)));
                    b2.line_to(point(px(cx - 4.8), px(cy + 4.8)));
                    if let Ok(p) = b2.build() {
                        window.paint_path(p, color);
                    }
                }
            }
        },
    )
    .size(px(12.0))
}
