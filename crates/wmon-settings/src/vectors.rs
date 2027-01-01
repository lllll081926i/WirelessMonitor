//! GPU 原生矢量图形库（140×140 精密光学坐标系）：
//! - 9 类外设 × 6 套完全独立的精密图标设计语言（精细纤锐笔触 + 小尺寸光学简化防糊）
//! - 6 款标志性圆环（Optical / Apple / Google 恒定表现波浪 / Nothing 透明自适应点阵 / Fluent / Linear）
//! - 专属风格舞台背景、自绘顶栏图标与导航图标。

use std::f32::consts::PI;
use std::sync::{Arc, OnceLock};

use gpui::{
    canvas, img, point, prelude::*, px, rgb, rgba, Bounds, Hsla, Image, ImageFormat, IntoElement,
    PathBuilder, Pixels, Window,
};
use wmon_core::{Form, GaugeStyle};

use crate::theme::mix_hsla;

const BRAND_LOGO_PNG: &[u8] = include_bytes!("../assets/logo_128.png");

fn brand_logo_image() -> Arc<Image> {
    static IMG: OnceLock<Arc<Image>> = OnceLock::new();
    Arc::clone(IMG.get_or_init(|| {
        Arc::new(Image::from_bytes(ImageFormat::Png, BRAND_LOGO_PNG.to_vec()))
    }))
}

pub fn brand_logo(size: f32) -> impl IntoElement {
    img(brand_logo_image())
        .size(px(size))
        .rounded(px(size * 0.24))
}

// ---------------------------------------------------------------------------
// 基础 GPU 矢量原语
// ---------------------------------------------------------------------------

#[inline]
fn polar(cx: f32, cy: f32, r: f32, deg_from_top: f32) -> (f32, f32) {
    let a = (deg_from_top - 90.0).to_radians();
    (cx + r * a.cos(), cy + r * a.sin())
}

#[inline]
fn with_alpha(mut c: Hsla, a: f32) -> Hsla {
    c.a = (c.a * a).clamp(0.0, 1.0);
    c
}

#[allow(clippy::too_many_arguments)]
fn stroke_arc(
    w: &mut Window,
    cx: f32,
    cy: f32,
    r: f32,
    start_deg: f32,
    sweep_deg: f32,
    stroke: f32,
    color: Hsla,
) {
    if sweep_deg.abs() < 0.4 || r <= 0.1 || color.a <= 0.004 {
        return;
    }
    let steps = ((sweep_deg.abs() / 6.0).ceil() as usize).clamp(8, 72);
    let mut b = PathBuilder::stroke(px(stroke));
    for i in 0..=steps {
        let a = (start_deg + sweep_deg * (i as f32 / steps as f32)).to_radians();
        let pt = point(px(cx + r * a.cos()), px(cy + r * a.sin()));
        if i == 0 {
            b.move_to(pt);
        } else {
            b.line_to(pt);
        }
    }
    if let Ok(path) = b.build() {
        w.paint_path(path, color);
    }
}

#[allow(clippy::too_many_arguments)]
fn stroke_gradient_arc(
    w: &mut Window,
    cx: f32,
    cy: f32,
    r: f32,
    start_top_deg: f32,
    sweep_deg: f32,
    stroke: f32,
    c0: Hsla,
    c1: Hsla,
    c2: Option<Hsla>,
) {
    let sweep = sweep_deg.clamp(0.0, 359.7);
    if sweep < 0.6 || r <= 0.1 {
        return;
    }
    let segs = ((sweep / 9.0).ceil() as usize).clamp(6, 40);
    let overlap = 1.6f32;
    for i in 0..segs {
        let t0 = i as f32 / segs as f32;
        let t1 = (i + 1) as f32 / segs as f32;
        let tm = (t0 + t1) * 0.5;
        let col = if let Some(c_end) = c2 {
            if tm < 0.5 {
                mix_hsla(c0, c1, tm * 2.0)
            } else {
                mix_hsla(c1, c_end, (tm - 0.5) * 2.0)
            }
        } else {
            mix_hsla(c0, c1, tm)
        };
        let a0 = start_top_deg + sweep * t0 - 90.0;
        let mut sw = sweep * (t1 - t0);
        if i + 1 < segs {
            sw += overlap;
        }
        let mut b = PathBuilder::stroke(px(stroke));
        let sub = 3;
        for j in 0..=sub {
            let a = (a0 + sw * (j as f32 / sub as f32)).to_radians();
            let pt = point(px(cx + r * a.cos()), px(cy + r * a.sin()));
            if j == 0 {
                b.move_to(pt);
            } else {
                b.line_to(pt);
            }
        }
        if let Ok(path) = b.build() {
            w.paint_path(path, col);
        }
    }
    let (sx, sy) = polar(cx, cy, r, start_top_deg);
    let (ex, ey) = polar(cx, cy, r, start_top_deg + sweep);
    fill_circle(w, sx, sy, stroke * 0.5, c0);
    fill_circle(w, ex, ey, stroke * 0.5, c2.unwrap_or(c1));
}

fn fill_circle(w: &mut Window, cx: f32, cy: f32, r: f32, color: Hsla) {
    if r <= 0.1 || color.a <= 0.004 {
        return;
    }
    let steps = 28;
    let mut b = PathBuilder::fill();
    for i in 0..steps {
        let a = (i as f32 / steps as f32) * 2.0 * PI;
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

fn stroke_line(w: &mut Window, x1: f32, y1: f32, x2: f32, y2: f32, stroke: f32, color: Hsla) {
    if color.a <= 0.004 {
        return;
    }
    let mut b = PathBuilder::stroke(px(stroke));
    b.move_to(point(px(x1), px(y1)));
    b.line_to(point(px(x2), px(y2)));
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
    if color.a <= 0.004 {
        return;
    }
    let r = rx.min(rw * 0.5).min(rh * 0.5).max(0.0);
    let mut b = PathBuilder::stroke(px(stroke));
    build_round_rect_path(&mut b, x, y, rw, rh, r);
    if let Ok(path) = b.build() {
        w.paint_path(path, color);
    }
}

#[allow(clippy::too_many_arguments)]
fn fill_round_rect(w: &mut Window, x: f32, y: f32, rw: f32, rh: f32, rx: f32, color: Hsla) {
    if color.a <= 0.004 || rw <= 0.05 || rh <= 0.05 {
        return;
    }
    let r = rx.min(rw * 0.5).min(rh * 0.5).max(0.0);
    let mut b = PathBuilder::fill();
    build_round_rect_path(&mut b, x, y, rw, rh, r);
    if let Ok(path) = b.build() {
        w.paint_path(path, color);
    }
}

fn build_round_rect_path(b: &mut PathBuilder, x: f32, y: f32, rw: f32, rh: f32, r: f32) {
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
            let a = (a0 + (a1 - a0) * (i as f32 / seg as f32)).to_radians();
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
}

fn paint_bolt(w: &mut Window, x: f32, y: f32, bw: f32, bh: f32, color: Hsla) {
    if color.a <= 0.004 {
        return;
    }
    const PTS: [(f32, f32); 6] = [
        (0.56, 0.00),
        (0.00, 0.60),
        (0.40, 0.60),
        (0.26, 1.00),
        (1.00, 0.34),
        (0.52, 0.34),
    ];
    let mut b = PathBuilder::fill();
    for (i, (pxf, pyf)) in PTS.iter().enumerate() {
        let pt = point(px(x + pxf * bw), px(y + pyf * bh));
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
fn paint_scallop(w: &mut Window, cx: f32, cy: f32, base_r: f32, amp: f32, lobes: f32, rot: f32, color: Hsla) {
    if color.a <= 0.004 {
        return;
    }
    let steps = 84;
    let mut b = PathBuilder::fill();
    for i in 0..=steps {
        let a = (i as f32 / steps as f32) * 2.0 * PI;
        let r = base_r + (a * lobes).cos() * amp;
        let pt = point(px(cx + r * (a + rot).cos()), px(cy + r * (a + rot).sin()));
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
fn paint_wavy_arc(
    w: &mut Window,
    cx: f32,
    cy: f32,
    r: f32,
    start_top_deg: f32,
    sweep_deg: f32,
    amp: f32,
    freq: f32,
    phase: f32,
    stroke: f32,
    color: Hsla,
) {
    if sweep_deg <= 0.8 || color.a <= 0.004 {
        return;
    }
    let steps = ((sweep_deg / 2.4).ceil() as usize).clamp(24, 150);
    let mut b = PathBuilder::stroke(px(stroke));
    let mut first_pt = point(px(cx), px(cy));
    let mut last_pt = first_pt;
    for i in 0..=steps {
        let t = i as f32 / steps as f32;
        let rad = (start_top_deg + sweep_deg * t - 90.0).to_radians();
        let fade = if sweep_deg > 350.0 {
            1.0
        } else {
            ((t * 7.0).min(1.0) * PI * 0.5).sin() * (((1.0 - t) * 7.0).min(1.0) * PI * 0.5).sin()
        };
        let rr = r + (rad * freq + phase).sin() * amp * fade;
        let pt = point(px(cx + rr * rad.cos()), px(cy + rr * rad.sin()));
        if i == 0 {
            b.move_to(pt);
            first_pt = pt;
        } else {
            b.line_to(pt);
        }
        last_pt = pt;
    }
    if let Ok(path) = b.build() {
        w.paint_path(path, color);
    }
    fill_circle(w, first_pt.x.into(), first_pt.y.into(), stroke * 0.5, color);
    fill_circle(w, last_pt.x.into(), last_pt.y.into(), stroke * 0.5, color);
}

#[allow(clippy::too_many_arguments)]
fn paint_radial_capsule(
    w: &mut Window,
    cx: f32,
    cy: f32,
    r_inner: f32,
    r_outer: f32,
    thickness: f32,
    deg_from_top: f32,
    color: Hsla,
) {
    if color.a <= 0.004 {
        return;
    }
    let (x1, y1) = polar(cx, cy, r_inner, deg_from_top);
    let (x2, y2) = polar(cx, cy, r_outer, deg_from_top);
    stroke_line(w, x1, y1, x2, y2, thickness, color);
    fill_circle(w, x1, y1, thickness * 0.5, color);
    fill_circle(w, x2, y2, thickness * 0.5, color);
}

// ---------------------------------------------------------------------------
// 9 类外设 × 6 套主题精密图标（精确对标 140×140 精致纤细笔触 + 小尺寸光学简化）
// ---------------------------------------------------------------------------

/// 通用表单图标（列表/图标选择器/文字条使用，内部自动映射到 140 坐标系）。
pub fn form_icon(form: Form, size: f32, color: Hsla) -> impl IntoElement {
    canvas(
        |bounds, _, _| bounds,
        move |bounds: Bounds<Pixels>, _, window, _| {
            let ox: f32 = bounds.origin.x.into();
            let oy: f32 = bounds.origin.y.into();
            let side: f32 = bounds.size.width.min(bounds.size.height).into();
            // 图标本身约占 140 坐标系的 62 宽，缩放使图标充满组件
            let virt_side = side * (140.0 / 68.0);
            let virt_ox = ox - (virt_side - side) * 0.5;
            let virt_oy = oy - (virt_side - side) * 0.5;
            paint_themed_icon_140(
                window,
                GaugeStyle::Apple,
                form,
                virt_ox,
                virt_oy,
                virt_side,
                side <= 20.0,
                color,
                color,
                false,
                0.0,
                0.0,
            );
        },
    )
    .size(px(size))
}

pub fn bolt_icon(w: f32, h: f32, color: Hsla) -> impl IntoElement {
    canvas(
        |bounds, _, _| bounds,
        move |bounds: Bounds<Pixels>, _, window, _| {
            let ox: f32 = bounds.origin.x.into();
            let oy: f32 = bounds.origin.y.into();
            let bw: f32 = bounds.size.width.into();
            let bh: f32 = bounds.size.height.into();
            paint_bolt(window, ox, oy, bw, bh, color);
        },
    )
    .w(px(w))
    .h(px(h))
}

/// 在 140×140 统一坐标系下绘制 9 类外设 × 6 套独立主题图标。
///
/// 关键美学修正：
/// - 线宽严格对齐参考 HTML（`2.6~3.6 / 140`），优雅纤锐绝不粗笨；
/// - `compact == true`（任务栏小尺寸 preview）自动走光学简化版，零微小键帽粘连成糊；
/// - 9 类设备（鼠/键/手柄/头戴/入耳/耳麦/音箱/蓝牙/通用）全部按主题单独精绘，无敷衍兜底！
#[allow(clippy::too_many_arguments)]
fn paint_themed_icon_140(
    w: &mut Window,
    style: GaugeStyle,
    form: Form,
    ox: f32,
    oy: f32,
    side: f32,
    compact: bool,
    fg: Hsla,
    accent: Hsla,
    dark_surface: bool,
    time_s: f32,
    micro_act: f32,
) {
    // 围绕圆心 (70, 70) 统一光学放大 1.14×，让中心外设图标饱满清晰、高辨识度
    const ICON_SCALE: f32 = 1.14;
    let u = (side / 140.0) * ICON_SCALE;
    let cx_off = ox + side * 0.5;
    let cy_off = oy + side * 0.5;
    let tx = |v: f32| cx_off + (v - 70.0) * u;
    let ty = |v: f32| cy_off + (v - 70.0) * u;
    // 仅充电态或接入冲击时播放中心图标微动效，平时保持完全静止
    let active = micro_act > 0.02;
    let wheel_dy = if active {
        (time_s * 5.2).sin() * 2.4 * micro_act
    } else {
        0.0
    };
    let key_alpha = |idx: usize| -> f32 {
        if active {
            let wave = ((time_s * 6.5 - idx as f32 * 0.55).sin()).max(0.0) * micro_act;
            (1.0 - wave * 0.45).clamp(0.46, 1.0)
        } else {
            1.0
        }
    };
    let pulse_acc = if active {
        0.62 + 0.38 * ((time_s * 4.8).sin() * 0.5 + 0.5)
    } else {
        1.0
    };
    let accent = with_alpha(accent, pulse_acc);

    // 清晰饱满的图标笔触（对齐大图标高辨识度基准，小尺寸下绝不发虚）
    let sw = match style {
        GaugeStyle::Linear => (3.8 * u).max(1.25),
        GaugeStyle::Nothing => (4.3 * u).max(1.35),
        GaugeStyle::Optical => (4.4 * u).max(1.35),
        GaugeStyle::Fluent => (4.6 * u).max(1.40),
        GaugeStyle::Google => (4.8 * u).max(1.45),
        GaugeStyle::Apple | GaugeStyle::Text => (5.0 * u).max(1.50),
    };

    let fluent_blue: Hsla = if dark_surface { rgb(0x60CDFF).into() } else { rgb(0x0078D4).into() };
    let glass_wash = with_alpha(accent, if dark_surface { 0.14 } else { 0.09 });
    let spec_white = with_alpha(rgb(0xFFFFFF).into(), if dark_surface { 0.60 } else { 0.85 });

    match (style, form) {
        // ===================================================================
        // 1. MOUSE（无线鼠标 — 6 套风格各具雕刻感）
        // ===================================================================
        (GaugeStyle::Optical, Form::Mouse) => {
            if !compact {
                fill_round_rect(w, tx(51.0), ty(42.0), 38.0 * u, 56.0 * u, 19.0 * u, glass_wash);
            }
            stroke_round_rect(w, tx(51.0), ty(42.0), 38.0 * u, 56.0 * u, 19.0 * u, sw, fg);
            if !compact {
                stroke_arc(w, tx(70.0), ty(61.0), 13.5 * u, 202.0, 56.0, (2.0 * u).max(0.8), spec_white);
            }
            fill_round_rect(
                w,
                tx(67.2),
                ty(51.5 + wheel_dy),
                5.6 * u,
                13.0 * u,
                2.8 * u,
                mix_hsla(fg, accent, 0.55),
            );
            if !compact {
                fill_circle(w, tx(69.2), ty(54.5 + wheel_dy), 1.3 * u, spec_white);
            }
        }
        (GaugeStyle::Apple | GaugeStyle::Text, Form::Mouse) => {
            // 精准复刻 HTML 参考比例：38×56, rx=19, 滚轮 5.2×13.5
            stroke_round_rect(w, tx(51.0), ty(42.0), 38.0 * u, 56.0 * u, 19.0 * u, sw, fg);
            fill_round_rect(w, tx(67.4), ty(52.0 + wheel_dy), 5.2 * u, 13.5 * u, 2.6 * u, fg);
        }
        (GaugeStyle::Google, Form::Mouse) => {
            // M3 饱满圆润轮廓 + 轻分割线 + 主题色圆形滚轮珠
            if !compact {
                fill_round_rect(w, tx(49.5), ty(42.0), 41.0 * u, 56.0 * u, 20.5 * u, with_alpha(accent, 0.14));
            }
            stroke_round_rect(w, tx(49.5), ty(42.0), 41.0 * u, 56.0 * u, 20.5 * u, sw, fg);
            if !compact {
                stroke_line(w, tx(52.5), ty(67.5), tx(87.5), ty(67.5), (2.2 * u).max(0.8), with_alpha(fg, 0.35));
            }
            fill_circle(w, tx(70.0), ty(56.5 + wheel_dy), 4.6 * u, accent);
        }
        (GaugeStyle::Nothing, Form::Mouse) => {
            // Nothing 机械虚线分段外壳 + 3 颗垂直像素点阵滚轮
            stroke_arc(w, tx(70.0), ty(61.0), 19.0 * u, 196.0, 148.0, sw, fg);
            stroke_arc(w, tx(70.0), ty(79.0), 19.0 * u, 16.0, 148.0, sw, fg);
            stroke_line(w, tx(51.0), ty(66.0), tx(51.0), ty(74.0), sw, fg);
            stroke_line(w, tx(89.0), ty(66.0), tx(89.0), ty(74.0), sw, fg);
            let dots: &[f32] = if compact { &[54.0, 63.0] } else { &[51.5, 59.0, 66.5] };
            for (i, &py) in dots.iter().enumerate() {
                fill_round_rect(
                    w,
                    tx(67.6),
                    ty(py + wheel_dy * 0.6),
                    4.8 * u,
                    4.4 * u,
                    1.2 * u,
                    with_alpha(fg, key_alpha(i * 2)),
                );
            }
        }
        (GaugeStyle::Fluent, Form::Mouse) => {
            // Win11 Fluent 双色线框 + 顶部轻按键缝 + Fluent 蔚蓝滚轮
            stroke_round_rect(w, tx(51.0), ty(42.0), 38.0 * u, 56.0 * u, 17.5 * u, sw, fg);
            if !compact {
                stroke_line(w, tx(70.0), ty(42.5), tx(70.0), ty(50.0), (2.2 * u).max(0.8), with_alpha(fg, 0.45));
                stroke_line(w, tx(53.5), ty(68.5), tx(86.5), ty(68.5), (2.2 * u).max(0.8), with_alpha(fg, 0.35));
            }
            fill_round_rect(w, tx(67.4), ty(52.0 + wheel_dy), 5.2 * u, 12.5 * u, 2.6 * u, fluent_blue);
        }
        (GaugeStyle::Linear, Form::Mouse) => {
            // Linear CAD 精密线框 + 空心滚轮编码器圆 + 垂直工程中轴标尺
            stroke_round_rect(w, tx(52.0), ty(41.5), 36.0 * u, 57.0 * u, 18.0 * u, sw, fg);
            stroke_arc(w, tx(70.0), ty(57.5 + wheel_dy), 4.8 * u, 0.0, 360.0, sw, accent);
            stroke_line(w, tx(70.0), ty(68.5), tx(70.0), ty(87.0), (2.0 * u).max(0.8), with_alpha(fg, 0.45));
            if !compact {
                stroke_line(w, tx(65.5), ty(78.0), tx(74.5), ty(78.0), (1.8 * u).max(0.75), with_alpha(fg, 0.38));
            }
        }

        // ===================================================================
        // 2. KEYBOARD（无线键盘 — 精致比例 58×42，小尺寸自动切换 3 键防糊）
        // ===================================================================
        (GaugeStyle::Optical, Form::Keyboard) => {
            if !compact {
                fill_round_rect(w, tx(41.0), ty(49.0), 58.0 * u, 42.0 * u, 9.5 * u, glass_wash);
            }
            stroke_round_rect(w, tx(41.0), ty(49.0), 58.0 * u, 42.0 * u, 9.5 * u, sw, fg);
            if compact {
                for (i, &kx) in [51.0f32, 66.5, 82.0].iter().enumerate() {
                    fill_round_rect(w, tx(kx), ty(60.5), 7.0 * u, 5.5 * u, 2.5 * u, with_alpha(fg, key_alpha(i)));
                }
                fill_round_rect(w, tx(54.0), ty(74.5), 32.0 * u, 5.5 * u, 2.75 * u, mix_hsla(fg, accent, 0.45));
            } else {
                stroke_line(w, tx(50.0), ty(54.0), tx(68.0), ty(54.0), (1.8 * u).max(0.75), spec_white);
                for (i, &kx) in [49.0f32, 61.0, 73.0, 85.0].iter().enumerate() {
                    fill_round_rect(w, tx(kx), ty(59.0), 6.2 * u, 5.2 * u, 2.6 * u, with_alpha(fg, key_alpha(i)));
                }
                for (i, &kx) in [55.0f32, 67.0, 79.0].iter().enumerate() {
                    fill_round_rect(w, tx(kx), ty(68.0), 6.2 * u, 5.2 * u, 2.6 * u, with_alpha(fg, key_alpha(i + 4)));
                }
                fill_round_rect(
                    w,
                    tx(52.5),
                    ty(77.5),
                    35.0 * u,
                    5.2 * u,
                    2.6 * u,
                    with_alpha(mix_hsla(fg, accent, 0.45), key_alpha(7)),
                );
            }
        }
        (GaugeStyle::Apple | GaugeStyle::Text, Form::Keyboard) => {
            // 精准复刻 HTML 参考比例：58×42, rx=8.5, 4+3 键 + 35×5.2 空格
            stroke_round_rect(w, tx(41.0), ty(49.0), 58.0 * u, 42.0 * u, 8.5 * u, sw, fg);
            if compact {
                for (i, &kx) in [54.5f32, 70.0, 85.5].iter().enumerate() {
                    fill_circle(w, tx(kx), ty(63.5), 3.4 * u, with_alpha(fg, key_alpha(i)));
                }
                fill_round_rect(w, tx(54.0), ty(74.5), 32.0 * u, 5.2 * u, 2.6 * u, fg);
            } else {
                for (i, &kx) in [49.3f32, 61.0, 72.6, 84.3].iter().enumerate() {
                    fill_round_rect(w, tx(kx), ty(58.2), 6.4 * u, 5.6 * u, 2.6 * u, with_alpha(fg, key_alpha(i)));
                }
                for (i, &kx) in [55.1f32, 66.8, 78.5].iter().enumerate() {
                    fill_round_rect(w, tx(kx), ty(67.6), 6.4 * u, 5.6 * u, 2.6 * u, with_alpha(fg, key_alpha(i + 4)));
                }
                fill_round_rect(w, tx(52.5), ty(77.4), 35.0 * u, 5.2 * u, 2.6 * u, with_alpha(fg, key_alpha(7)));
            }
        }
        (GaugeStyle::Google, Form::Keyboard) => {
            // M3 Expressive 胖圆键盘 + 主题色饱满空格胶囊
            if !compact {
                fill_round_rect(w, tx(40.5), ty(49.0), 59.0 * u, 42.0 * u, 13.0 * u, with_alpha(accent, 0.14));
            }
            stroke_round_rect(w, tx(40.5), ty(49.0), 59.0 * u, 42.0 * u, 13.0 * u, sw, fg);
            if compact {
                for (i, &kx) in [55.0f32, 70.0, 85.0].iter().enumerate() {
                    fill_circle(w, tx(kx), ty(63.5), 3.6 * u, with_alpha(fg, key_alpha(i)));
                }
                fill_round_rect(w, tx(54.0), ty(74.5), 32.0 * u, 5.8 * u, 2.9 * u, accent);
            } else {
                for (i, &kx) in [52.5f32, 64.2, 75.8, 87.5].iter().enumerate() {
                    fill_circle(w, tx(kx), ty(61.5), 3.5 * u, with_alpha(fg, key_alpha(i)));
                }
                for (i, &kx) in [58.3f32, 70.0, 81.7].iter().enumerate() {
                    fill_circle(w, tx(kx), ty(70.0), 3.2 * u, with_alpha(fg, key_alpha(i + 4)));
                }
                fill_round_rect(w, tx(53.0), ty(77.5), 34.0 * u, 5.8 * u, 2.9 * u, with_alpha(accent, key_alpha(7)));
            }
        }
        (GaugeStyle::Nothing, Form::Keyboard) => {
            // Nothing 锐利工业微圆角外框 + 方形点阵键帽 + 分段空格
            stroke_round_rect(w, tx(41.0), ty(49.5), 58.0 * u, 41.0 * u, 4.5 * u, sw, fg);
            if compact {
                for (i, &kx) in [50.5f32, 66.5, 82.5].iter().enumerate() {
                    fill_round_rect(w, tx(kx), ty(60.0), 7.0 * u, 6.2 * u, 1.2 * u, with_alpha(fg, key_alpha(i)));
                }
                fill_round_rect(w, tx(51.5), ty(74.5), 15.5 * u, 5.5 * u, 1.2 * u, fg);
                fill_round_rect(w, tx(73.0), ty(74.5), 15.5 * u, 5.5 * u, 1.2 * u, fg);
            } else {
                for (i, &kx) in [49.3f32, 61.0, 72.6, 84.3].iter().enumerate() {
                    fill_round_rect(w, tx(kx), ty(58.2), 6.2 * u, 5.4 * u, 1.1 * u, with_alpha(fg, key_alpha(i)));
                }
                for (i, &kx) in [55.1f32, 66.8, 78.5].iter().enumerate() {
                    fill_round_rect(w, tx(kx), ty(67.6), 6.2 * u, 5.4 * u, 1.1 * u, with_alpha(fg, key_alpha(i + 4)));
                }
                fill_round_rect(w, tx(52.0), ty(77.4), 16.0 * u, 5.0 * u, 1.1 * u, with_alpha(fg, key_alpha(7)));
                fill_round_rect(w, tx(72.0), ty(77.4), 16.0 * u, 5.0 * u, 1.1 * u, with_alpha(fg, key_alpha(8)));
            }
        }
        (GaugeStyle::Fluent, Form::Keyboard) => {
            // Win11 Fluent 蔚蓝 Esc + 规整键帽 + 蔚蓝空格
            stroke_round_rect(w, tx(41.0), ty(49.0), 58.0 * u, 42.0 * u, 8.5 * u, sw, fg);
            if compact {
                fill_round_rect(w, tx(50.5), ty(60.0), 7.2 * u, 6.0 * u, 2.0 * u, fluent_blue);
                fill_round_rect(w, tx(66.4), ty(60.0), 7.2 * u, 6.0 * u, 2.0 * u, fg);
                fill_round_rect(w, tx(82.3), ty(60.0), 7.2 * u, 6.0 * u, 2.0 * u, fg);
                fill_round_rect(w, tx(54.0), ty(74.5), 32.0 * u, 5.4 * u, 2.7 * u, fluent_blue);
            } else {
                fill_round_rect(w, tx(49.3), ty(58.2), 6.4 * u, 5.6 * u, 2.0 * u, with_alpha(fluent_blue, key_alpha(0)));
                for (i, &kx) in [61.0f32, 72.6, 84.3].iter().enumerate() {
                    fill_round_rect(w, tx(kx), ty(58.2), 6.4 * u, 5.6 * u, 2.0 * u, with_alpha(fg, key_alpha(i + 1)));
                }
                for (i, &kx) in [55.1f32, 66.8, 78.5].iter().enumerate() {
                    fill_round_rect(w, tx(kx), ty(67.6), 6.4 * u, 5.6 * u, 2.0 * u, with_alpha(fg, key_alpha(i + 4)));
                }
                fill_round_rect(w, tx(52.5), ty(77.4), 35.0 * u, 5.2 * u, 2.6 * u, with_alpha(fluent_blue, key_alpha(7)));
            }
        }
        (GaugeStyle::Linear, Form::Keyboard) => {
            // Linear CAD 极简平行发丝轨道键盘 + 精密圆点节点
            stroke_round_rect(w, tx(41.0), ty(49.0), 58.0 * u, 42.0 * u, 7.0 * u, sw, fg);
            stroke_line(w, tx(51.0), ty(61.0), tx(89.0), ty(61.0), sw, with_alpha(fg, key_alpha(0)));
            stroke_line(w, tx(51.0), ty(70.0), tx(78.0), ty(70.0), sw, with_alpha(fg, key_alpha(2)));
            fill_circle(w, tx(86.5), ty(70.0), 2.8 * u, accent);
            stroke_line(w, tx(56.0), ty(79.0), tx(84.0), ty(79.0), sw, with_alpha(fg, key_alpha(4)));
        }

        // ===================================================================
        // 3. GAMEPAD（无线手柄 — 6 套独立造型）
        // ===================================================================
        (GaugeStyle::Optical, Form::Gamepad) => {
            if !compact {
                fill_round_rect(w, tx(39.0), ty(51.0), 62.0 * u, 38.0 * u, 18.0 * u, glass_wash);
            }
            stroke_round_rect(w, tx(39.0), ty(51.0), 62.0 * u, 38.0 * u, 18.0 * u, sw, fg);
            stroke_line(w, tx(50.0), ty(70.0), tx(62.5), ty(70.0), sw, fg);
            stroke_line(w, tx(56.25), ty(63.75), tx(56.25), ty(76.25), sw, fg);
            fill_circle(w, tx(78.5), ty(74.0), 3.6 * u, mix_hsla(fg, accent, 0.5));
            fill_circle(w, tx(87.0), ty(65.5), 3.6 * u, mix_hsla(fg, accent, 0.5));
        }
        (GaugeStyle::Apple | GaugeStyle::Text, Form::Gamepad) => {
            stroke_round_rect(w, tx(39.0), ty(51.0), 62.0 * u, 38.0 * u, 18.5 * u, sw, fg);
            stroke_line(w, tx(50.0), ty(70.0), tx(62.5), ty(70.0), sw, fg);
            stroke_line(w, tx(56.25), ty(63.75), tx(56.25), ty(76.25), sw, fg);
            fill_circle(w, tx(78.5), ty(74.0), 3.2 * u, fg);
            fill_circle(w, tx(87.0), ty(65.5), 3.2 * u, fg);
            if !compact {
                fill_circle(w, tx(78.5), ty(65.5), 2.3 * u, with_alpha(fg, 0.55));
                fill_circle(w, tx(87.0), ty(74.0), 2.3 * u, with_alpha(fg, 0.55));
            }
        }
        (GaugeStyle::Google, Form::Gamepad) => {
            if !compact {
                fill_round_rect(w, tx(38.5), ty(50.5), 63.0 * u, 39.0 * u, 19.5 * u, with_alpha(accent, 0.14));
            }
            stroke_round_rect(w, tx(38.5), ty(50.5), 63.0 * u, 39.0 * u, 19.5 * u, sw, fg);
            stroke_line(w, tx(50.0), ty(70.0), tx(62.5), ty(70.0), sw, fg);
            stroke_line(w, tx(56.25), ty(63.75), tx(56.25), ty(76.25), sw, fg);
            fill_circle(w, tx(78.5), ty(74.0), 4.0 * u, accent);
            fill_circle(w, tx(87.0), ty(65.5), 4.0 * u, accent);
        }
        (GaugeStyle::Nothing, Form::Gamepad) => {
            stroke_round_rect(w, tx(39.0), ty(52.0), 62.0 * u, 36.0 * u, 5.5 * u, sw, fg);
            fill_round_rect(w, tx(49.5), ty(67.6), 14.0 * u, 4.8 * u, 1.0 * u, fg);
            fill_round_rect(w, tx(54.1), ty(63.0), 4.8 * u, 14.0 * u, 1.0 * u, fg);
            fill_round_rect(w, tx(76.5), ty(71.0), 6.0 * u, 6.0 * u, 1.2 * u, fg);
            fill_round_rect(w, tx(85.0), ty(62.5), 6.0 * u, 6.0 * u, 1.2 * u, fg);
        }
        (GaugeStyle::Fluent, Form::Gamepad) => {
            // Xbox 风格左摇杆圆 + 蔚蓝双功能键
            stroke_round_rect(w, tx(39.0), ty(51.0), 62.0 * u, 38.0 * u, 15.0 * u, sw, fg);
            stroke_arc(w, tx(56.5), ty(70.0), 6.2 * u, 0.0, 360.0, sw, fg);
            fill_circle(w, tx(78.5), ty(74.0), 3.8 * u, fluent_blue);
            fill_circle(w, tx(87.0), ty(65.5), 3.8 * u, fluent_blue);
        }
        (GaugeStyle::Linear, Form::Gamepad) => {
            stroke_round_rect(w, tx(39.0), ty(52.0), 62.0 * u, 36.0 * u, 12.0 * u, sw, fg);
            stroke_line(w, tx(50.0), ty(70.0), tx(62.5), ty(70.0), sw, fg);
            stroke_line(w, tx(56.25), ty(63.75), tx(56.25), ty(76.25), sw, fg);
            stroke_arc(w, tx(83.0), ty(70.0), 6.5 * u, 0.0, 360.0, sw, accent);
            fill_circle(w, tx(83.0), ty(70.0), 2.0 * u, fg);
        }

        // ===================================================================
        // 4. HEADPHONE（头戴式耳机 — 6 套独立造型）
        // ===================================================================
        (GaugeStyle::Optical, Form::Headphone) => {
            stroke_arc(w, tx(70.0), ty(70.0), 24.0 * u, 180.0, 180.0, sw, fg);
            if !compact {
                fill_round_rect(w, tx(44.0), ty(72.0), 13.0 * u, 22.0 * u, 6.5 * u, glass_wash);
                fill_round_rect(w, tx(83.0), ty(72.0), 13.0 * u, 22.0 * u, 6.5 * u, glass_wash);
            }
            stroke_round_rect(w, tx(44.0), ty(72.0), 13.0 * u, 22.0 * u, 6.5 * u, sw, fg);
            stroke_round_rect(w, tx(83.0), ty(72.0), 13.0 * u, 22.0 * u, 6.5 * u, sw, fg);
            if !compact {
                stroke_arc(w, tx(70.0), ty(70.0), 21.0 * u, 210.0, 50.0, (1.8 * u).max(0.75), spec_white);
            }
        }
        (GaugeStyle::Google, Form::Headphone) => {
            stroke_arc(w, tx(70.0), ty(70.0), 24.0 * u, 180.0, 180.0, sw, fg);
            fill_round_rect(w, tx(44.0), ty(72.0), 13.5 * u, 22.0 * u, 6.75 * u, with_alpha(accent, 0.25));
            fill_round_rect(w, tx(82.5), ty(72.0), 13.5 * u, 22.0 * u, 6.75 * u, with_alpha(accent, 0.25));
            stroke_round_rect(w, tx(44.0), ty(72.0), 13.5 * u, 22.0 * u, 6.75 * u, sw, fg);
            stroke_round_rect(w, tx(82.5), ty(72.0), 13.5 * u, 22.0 * u, 6.75 * u, sw, fg);
        }
        (GaugeStyle::Nothing, Form::Headphone) => {
            stroke_arc(w, tx(70.0), ty(70.0), 24.0 * u, 188.0, 164.0, sw, fg);
            stroke_round_rect(w, tx(44.0), ty(72.0), 13.0 * u, 22.0 * u, 2.8 * u, sw, fg);
            stroke_round_rect(w, tx(83.0), ty(72.0), 13.0 * u, 22.0 * u, 2.8 * u, sw, fg);
            for &py in &[78.0f32, 83.0, 88.0] {
                fill_circle(w, tx(50.5), ty(py), 1.6 * u, fg);
                fill_circle(w, tx(89.5), ty(py), 1.6 * u, fg);
            }
        }
        (GaugeStyle::Fluent, Form::Headphone) => {
            stroke_arc(w, tx(70.0), ty(70.0), 24.0 * u, 180.0, 180.0, sw, fg);
            stroke_arc(w, tx(70.0), ty(70.0), 20.5 * u, 215.0, 110.0, (2.2 * u).max(0.85), fluent_blue);
            stroke_round_rect(w, tx(44.0), ty(72.0), 13.0 * u, 22.0 * u, 5.5 * u, sw, fg);
            stroke_round_rect(w, tx(83.0), ty(72.0), 13.0 * u, 22.0 * u, 5.5 * u, sw, fg);
        }
        (GaugeStyle::Linear, Form::Headphone) => {
            stroke_arc(w, tx(70.0), ty(70.0), 24.5 * u, 180.0, 180.0, sw, fg);
            stroke_arc(w, tx(70.0), ty(70.0), 21.0 * u, 195.0, 150.0, (1.6 * u).max(0.75), with_alpha(fg, 0.4));
            stroke_round_rect(w, tx(44.5), ty(72.0), 12.0 * u, 21.0 * u, 4.0 * u, sw, fg);
            stroke_round_rect(w, tx(83.5), ty(72.0), 12.0 * u, 21.0 * u, 4.0 * u, sw, fg);
        }
        (_, Form::Headphone) => {
            stroke_arc(w, tx(70.0), ty(70.0), 24.0 * u, 180.0, 180.0, sw, fg);
            stroke_round_rect(w, tx(44.0), ty(72.0), 13.0 * u, 22.0 * u, 6.5 * u, sw, fg);
            stroke_round_rect(w, tx(83.0), ty(72.0), 13.0 * u, 22.0 * u, 6.5 * u, sw, fg);
        }

        // ===================================================================
        // 5. EARBUDS（入耳 / TWS 真无线耳机 — 6 套独立造型）
        // ===================================================================
        (GaugeStyle::Optical, Form::Earbuds) => {
            if !compact {
                fill_round_rect(w, tx(45.0), ty(47.0), 19.0 * u, 23.0 * u, 9.5 * u, glass_wash);
                fill_round_rect(w, tx(76.0), ty(47.0), 19.0 * u, 23.0 * u, 9.5 * u, glass_wash);
            }
            stroke_round_rect(w, tx(45.0), ty(47.0), 19.0 * u, 23.0 * u, 9.5 * u, sw, fg);
            stroke_line(w, tx(56.0), ty(70.0), tx(56.0), ty(92.0), sw, fg);
            stroke_round_rect(w, tx(76.0), ty(47.0), 19.0 * u, 23.0 * u, 9.5 * u, sw, fg);
            stroke_line(w, tx(84.0), ty(70.0), tx(84.0), ty(92.0), sw, fg);
            fill_circle(w, tx(54.5), ty(58.5), 2.8 * u, mix_hsla(fg, accent, 0.55));
            fill_circle(w, tx(85.5), ty(58.5), 2.8 * u, mix_hsla(fg, accent, 0.55));
        }
        (GaugeStyle::Google, Form::Earbuds) => {
            fill_round_rect(w, tx(45.0), ty(47.0), 19.0 * u, 23.0 * u, 9.5 * u, with_alpha(accent, 0.22));
            fill_round_rect(w, tx(76.0), ty(47.0), 19.0 * u, 23.0 * u, 9.5 * u, with_alpha(accent, 0.22));
            stroke_round_rect(w, tx(45.0), ty(47.0), 19.0 * u, 23.0 * u, 9.5 * u, sw, fg);
            stroke_line(w, tx(56.0), ty(70.0), tx(56.0), ty(92.0), sw, accent);
            stroke_round_rect(w, tx(76.0), ty(47.0), 19.0 * u, 23.0 * u, 9.5 * u, sw, fg);
            stroke_line(w, tx(84.0), ty(70.0), tx(84.0), ty(92.0), sw, accent);
        }
        (GaugeStyle::Nothing, Form::Earbuds) => {
            // Nothing Ear (2) 透明短柄风格（微方耳腔 + 标点柄）
            stroke_round_rect(w, tx(45.0), ty(47.0), 19.0 * u, 22.0 * u, 5.0 * u, sw, fg);
            stroke_round_rect(w, tx(76.0), ty(47.0), 19.0 * u, 22.0 * u, 5.0 * u, sw, fg);
            stroke_line(w, tx(56.0), ty(69.0), tx(56.0), ty(92.0), sw, fg);
            stroke_line(w, tx(84.0), ty(69.0), tx(84.0), ty(92.0), sw, fg);
            fill_circle(w, tx(56.0), ty(78.0), 2.4 * u, rgb(0xD71921).into());
            fill_circle(w, tx(84.0), ty(78.0), 2.4 * u, fg);
        }
        (GaugeStyle::Fluent, Form::Earbuds) => {
            stroke_round_rect(w, tx(45.0), ty(47.0), 19.0 * u, 23.0 * u, 9.5 * u, sw, fg);
            stroke_line(w, tx(56.0), ty(70.0), tx(56.0), ty(91.5), sw, fluent_blue);
            stroke_round_rect(w, tx(76.0), ty(47.0), 19.0 * u, 23.0 * u, 9.5 * u, sw, fg);
            stroke_line(w, tx(84.0), ty(70.0), tx(84.0), ty(91.5), sw, fluent_blue);
        }
        (GaugeStyle::Linear, Form::Earbuds) => {
            stroke_round_rect(w, tx(46.0), ty(47.5), 18.0 * u, 22.0 * u, 9.0 * u, sw, fg);
            stroke_line(w, tx(56.0), ty(69.5), tx(56.0), ty(92.0), sw, fg);
            stroke_round_rect(w, tx(76.0), ty(47.5), 18.0 * u, 22.0 * u, 9.0 * u, sw, fg);
            stroke_line(w, tx(84.0), ty(69.5), tx(84.0), ty(92.0), sw, fg);
            stroke_arc(w, tx(55.0), ty(58.5), 3.0 * u, 0.0, 360.0, (1.8 * u).max(0.75), accent);
            stroke_arc(w, tx(85.0), ty(58.5), 3.0 * u, 0.0, 360.0, (1.8 * u).max(0.75), accent);
        }
        (_, Form::Earbuds) => {
            stroke_round_rect(w, tx(45.0), ty(47.0), 19.0 * u, 23.0 * u, 9.5 * u, sw, fg);
            stroke_line(w, tx(56.0), ty(70.0), tx(56.0), ty(92.0), sw, fg);
            stroke_round_rect(w, tx(76.0), ty(47.0), 19.0 * u, 23.0 * u, 9.5 * u, sw, fg);
            stroke_line(w, tx(84.0), ty(70.0), tx(84.0), ty(92.0), sw, fg);
        }

        // ===================================================================
        // 6. HEADSET WITH MIC（游戏耳麦 — 6 套独立造型）
        // ===================================================================
        (GaugeStyle::Nothing, Form::HeadsetMic) => {
            stroke_arc(w, tx(70.0), ty(66.0), 23.0 * u, 188.0, 164.0, sw, fg);
            stroke_round_rect(w, tx(45.0), ty(67.0), 12.0 * u, 20.0 * u, 2.5 * u, sw, fg);
            stroke_round_rect(w, tx(83.0), ty(67.0), 12.0 * u, 20.0 * u, 2.5 * u, sw, fg);
            stroke_line(w, tx(91.0), ty(87.0), tx(85.0), ty(96.0), sw, fg);
            stroke_line(w, tx(85.0), ty(96.0), tx(70.0), ty(96.0), sw, fg);
            fill_round_rect(w, tx(66.0), ty(93.5), 6.0 * u, 5.0 * u, 1.2 * u, accent);
        }
        (GaugeStyle::Google | GaugeStyle::Fluent | GaugeStyle::Optical, Form::HeadsetMic) => {
            let boom_c = if style == GaugeStyle::Fluent { fluent_blue } else { accent };
            stroke_arc(w, tx(70.0), ty(66.0), 23.0 * u, 180.0, 180.0, sw, fg);
            if style == GaugeStyle::Google && !compact {
                fill_round_rect(w, tx(45.0), ty(67.0), 12.0 * u, 20.0 * u, 6.0 * u, with_alpha(accent, 0.22));
                fill_round_rect(w, tx(83.0), ty(67.0), 12.0 * u, 20.0 * u, 6.0 * u, with_alpha(accent, 0.22));
            }
            stroke_round_rect(w, tx(45.0), ty(67.0), 12.0 * u, 20.0 * u, 6.0 * u, sw, fg);
            stroke_round_rect(w, tx(83.0), ty(67.0), 12.0 * u, 20.0 * u, 6.0 * u, sw, fg);
            stroke_arc(w, tx(81.0), ty(85.0), 12.0 * u, 0.0, 90.0, sw, boom_c);
            stroke_line(w, tx(81.0), ty(97.0), tx(70.0), ty(97.0), sw, boom_c);
            fill_circle(w, tx(68.5), ty(97.0), 2.8 * u, boom_c);
        }
        (GaugeStyle::Linear, Form::HeadsetMic) => {
            stroke_arc(w, tx(70.0), ty(66.0), 23.0 * u, 180.0, 180.0, sw, fg);
            stroke_round_rect(w, tx(45.5), ty(67.0), 11.5 * u, 19.5 * u, 4.0 * u, sw, fg);
            stroke_round_rect(w, tx(83.0), ty(67.0), 11.5 * u, 19.5 * u, 4.0 * u, sw, fg);
            stroke_arc(w, tx(81.0), ty(85.0), 11.5 * u, 0.0, 90.0, sw, accent);
            stroke_line(w, tx(81.0), ty(96.5), tx(71.0), ty(96.5), sw, accent);
            stroke_arc(w, tx(68.0), ty(96.5), 2.6 * u, 0.0, 360.0, sw, accent);
        }
        (_, Form::HeadsetMic) => {
            stroke_arc(w, tx(70.0), ty(66.0), 23.0 * u, 180.0, 180.0, sw, fg);
            stroke_round_rect(w, tx(45.0), ty(67.0), 12.0 * u, 20.0 * u, 6.0 * u, sw, fg);
            stroke_round_rect(w, tx(83.0), ty(67.0), 12.0 * u, 20.0 * u, 6.0 * u, sw, fg);
            stroke_arc(w, tx(81.0), ty(85.0), 12.0 * u, 0.0, 90.0, sw, fg);
            stroke_line(w, tx(81.0), ty(97.0), tx(69.0), ty(97.0), sw, fg);
        }

        // ===================================================================
        // 7. SPEAKER（无线音箱 — 6 套独立造型）
        // ===================================================================
        (GaugeStyle::Nothing, Form::Speaker) => {
            stroke_round_rect(w, tx(48.0), ty(42.0), 44.0 * u, 56.0 * u, 4.5 * u, sw, fg);
            fill_round_rect(w, tx(67.0), ty(51.5), 6.0 * u, 6.0 * u, 1.2 * u, accent);
            stroke_arc(w, tx(70.0), ty(78.0), 12.0 * u, 0.0, 360.0, sw, fg);
            fill_round_rect(w, tx(67.5), ty(75.5), 5.0 * u, 5.0 * u, 1.0 * u, fg);
        }
        (GaugeStyle::Linear, Form::Speaker) => {
            stroke_round_rect(w, tx(48.5), ty(42.0), 43.0 * u, 56.0 * u, 6.5 * u, sw, fg);
            stroke_arc(w, tx(70.0), ty(55.0), 3.4 * u, 0.0, 360.0, sw, accent);
            stroke_arc(w, tx(70.0), ty(78.0), 12.5 * u, 0.0, 360.0, sw, fg);
            stroke_arc(w, tx(70.0), ty(78.0), 5.2 * u, 0.0, 360.0, (1.8 * u).max(0.75), with_alpha(fg, 0.55));
        }
        (GaugeStyle::Google | GaugeStyle::Fluent | GaugeStyle::Optical, Form::Speaker) => {
            let acc_c = if style == GaugeStyle::Fluent { fluent_blue } else { accent };
            if style != GaugeStyle::Fluent && !compact {
                fill_round_rect(w, tx(48.0), ty(42.0), 44.0 * u, 56.0 * u, 10.0 * u, with_alpha(acc_c, 0.14));
            }
            stroke_round_rect(w, tx(48.0), ty(42.0), 44.0 * u, 56.0 * u, 10.0 * u, sw, fg);
            fill_circle(w, tx(70.0), ty(55.0), 3.8 * u, acc_c);
            stroke_arc(w, tx(70.0), ty(78.0), 12.0 * u, 0.0, 360.0, sw, fg);
            fill_circle(w, tx(70.0), ty(78.0), 3.8 * u, acc_c);
        }
        (_, Form::Speaker) => {
            stroke_round_rect(w, tx(48.0), ty(42.0), 44.0 * u, 56.0 * u, 10.0 * u, sw, fg);
            fill_circle(w, tx(70.0), ty(55.0), 3.5 * u, fg);
            stroke_arc(w, tx(70.0), ty(78.0), 12.0 * u, 0.0, 360.0, sw, fg);
        }

        // ===================================================================
        // 8. BLUETOOTH（蓝牙设备 — 6 套微调风格）
        // ===================================================================
        (_, Form::Bluetooth) => {
            let spine_c = match style {
                GaugeStyle::Fluent => fluent_blue,
                GaugeStyle::Google | GaugeStyle::Linear => accent,
                _ => fg,
            };
            stroke_line(w, tx(56.0), ty(56.0), tx(84.0), ty(84.0), sw, fg);
            stroke_line(w, tx(84.0), ty(84.0), tx(70.0), ty(97.0), sw, fg);
            stroke_line(w, tx(70.0), ty(97.0), tx(70.0), ty(43.0), sw, spine_c);
            stroke_line(w, tx(70.0), ty(43.0), tx(84.0), ty(56.0), sw, fg);
            stroke_line(w, tx(84.0), ty(56.0), tx(56.0), ty(84.0), sw, fg);
            if style == GaugeStyle::Linear {
                fill_circle(w, tx(70.0), ty(70.0), 2.8 * u, accent);
            }
        }

        // ===================================================================
        // 9. DEVICE（其他通用外设 — 6 套独立造型）
        // ===================================================================
        (GaugeStyle::Nothing, Form::Device) => {
            stroke_arc(w, tx(70.0), ty(70.0), 18.0 * u, 15.0, 150.0, sw, fg);
            stroke_arc(w, tx(70.0), ty(70.0), 18.0 * u, 195.0, 150.0, sw, fg);
            fill_round_rect(w, tx(66.5), ty(66.5), 7.0 * u, 7.0 * u, 1.4 * u, accent);
        }
        (GaugeStyle::Linear, Form::Device) => {
            stroke_arc(w, tx(70.0), ty(70.0), 19.0 * u, 0.0, 360.0, sw, fg);
            stroke_line(w, tx(58.0), ty(70.0), tx(82.0), ty(70.0), (1.8 * u).max(0.75), with_alpha(fg, 0.45));
            stroke_line(w, tx(70.0), ty(58.0), tx(70.0), ty(82.0), (1.8 * u).max(0.75), with_alpha(fg, 0.45));
            stroke_arc(w, tx(70.0), ty(70.0), 5.5 * u, 0.0, 360.0, sw, accent);
        }
        (_, Form::Device) => {
            let dot_c = if style == GaugeStyle::Fluent { fluent_blue } else { accent };
            stroke_arc(w, tx(70.0), ty(70.0), 18.5 * u, 0.0, 360.0, sw, fg);
            fill_circle(w, tx(70.0), ty(70.0), 5.8 * u, dot_c);
        }
    }
}

// ---------------------------------------------------------------------------
// 6 款标志性 120fps 动态圆环统一渲染器
// ---------------------------------------------------------------------------

#[derive(Clone, Copy)]
pub struct GaugeRender {
    pub style: GaugeStyle,
    pub form: Form,
    pub percent: Option<f32>,
    pub charge_blend: f32,
    pub plug_shock: f32,
    pub low_threshold: u8,
    pub time_s: f32,
    pub size: f32,
    pub light_surface: bool,
    pub cutout_bg: Hsla,
}

pub fn styled_gauge(p: GaugeRender) -> impl IntoElement {
    canvas(
        |bounds, _, _| bounds,
        move |bounds: Bounds<Pixels>, _, window, _| {
            let ox: f32 = bounds.origin.x.into();
            let oy: f32 = bounds.origin.y.into();
            let side: f32 = bounds.size.width.min(bounds.size.height).into();
            if side <= 4.0 {
                return;
            }
            let cx = ox + side * 0.5;
            let cy = oy + side * 0.5;
            let u = side / 140.0;
            let r = 57.5 * u;
            let compact = side <= 36.0;
            let cb = p.charge_blend.clamp(0.0, 1.0);
            let shock = p.plug_shock.clamp(0.0, 1.0);
            let pct_val = p.percent.unwrap_or(0.0).clamp(0.0, 100.0);
            let has_val = p.percent.is_some() || cb > 0.05;
            let eff_pct = if cb > 0.05 { pct_val.max(8.0) } else { pct_val };
            let sweep = (eff_pct / 100.0) * 360.0;
            let is_low = cb < 0.45 && p.percent.is_some_and(|v| v <= p.low_threshold as f32);
            let dark = !p.light_surface;
            let fg: Hsla = if dark { rgb(0xF5F5F7).into() } else { rgb(0x1D1D1F).into() };
            // 平时完全静止，仅在充电或接入瞬间播放图标与光效动画
            let micro_act = (cb * 0.72).max(shock);
            let t = p.time_s;

            match p.style {
                // ===========================================================
                // 1. Optical Glass · 棱镜折射环
                // ===========================================================
                GaugeStyle::Optical => {
                    let sw = (14.2 * u).max(2.6);
                    let track_c: Hsla = if dark { rgba(0xFFFFFF1C).into() } else { rgba(0x0F172A16).into() };
                    let bevel_c: Hsla = if dark { rgba(0xFFFFFF26).into() } else { rgba(0x0F172A1C).into() };

                    let (c0, c1, c2): (Hsla, Hsla, Hsla) = if is_low {
                        (rgb(0xFB7185).into(), rgb(0xF43F5E).into(), rgb(0xFDBA74).into())
                    } else if cb > 0.5 {
                        (rgb(0x34D399).into(), rgb(0x38BDF8).into(), rgb(0xA78BFA).into())
                    } else {
                        (rgb(0x38BDF8).into(), rgb(0x34D399).into(), rgb(0x818CF8).into())
                    };

                    stroke_arc(window, cx, cy, r, 0.0, 360.0, sw, track_c);
                    stroke_arc(window, cx, cy, r + sw * 0.52, 0.0, 360.0, (1.1 * u).max(0.75), bevel_c);
                    stroke_arc(window, cx, cy, r - sw * 0.52, 0.0, 360.0, (1.1 * u).max(0.75), bevel_c);

                    if has_val && sweep > 1.0 {
                        let glow_a = (0.18 + cb * 0.22 + shock * 0.28).min(0.65);
                        stroke_gradient_arc(
                            window,
                            cx,
                            cy,
                            r,
                            0.0,
                            sweep,
                            sw * 1.38,
                            with_alpha(c0, glow_a),
                            with_alpha(c1, glow_a),
                            Some(with_alpha(c2, glow_a)),
                        );
                        stroke_gradient_arc(window, cx, cy, r, 0.0, sweep, sw, c0, c1, Some(c2));
                        stroke_arc(
                            window,
                            cx,
                            cy,
                            r - sw * 0.24,
                            -90.0,
                            sweep,
                            (2.2 * u).max(0.85),
                            with_alpha(rgb(0xFFFFFF).into(), if dark { 0.65 } else { 0.85 }),
                        );
                        // 仅充电态：棱镜色散光带在玻璃环面内部丝滑流转
                        if (cb > 0.05 || shock > 0.05) && sweep > 16.0 {
                            let prog = (t * 0.48).fract();
                            let seg = (sweep * 0.42).min(54.0);
                            let s0 = prog * (sweep - seg).max(1.0);
                            let a = cb.max(shock) * 0.88 * (prog * PI).sin();
                            stroke_gradient_arc(
                                window,
                                cx,
                                cy,
                                r,
                                s0,
                                seg,
                                sw * 0.68,
                                with_alpha(rgb(0x67E8F9).into(), a),
                                with_alpha(rgb(0xE879F9).into(), a * 0.92),
                                Some(with_alpha(rgb(0xFDE68A).into(), a)),
                            );
                        }
                        let (txp, typ) = polar(cx, cy, r, sweep);
                        let glint_pulse = if cb > 0.05 { 0.5 + 0.5 * (t * 4.2).sin() } else { 0.0 };
                        let glint_a = (0.38 + cb * (0.45 + 0.17 * glint_pulse) + shock * 0.35).min(1.0);
                        fill_circle(window, txp, typ, (3.4 * u).max(1.3), with_alpha(rgb(0xFFFFFF).into(), glint_a));
                    }

                    paint_themed_icon_140(window, p.style, p.form, ox, oy, side, compact, fg, c0, dark, t, micro_act);
                }

                // ===========================================================
                // 2. Apple · Liquid Glass 液态玻璃（常态高对比黑/白，低电红，充电绿）
                // ===========================================================
                GaugeStyle::Apple | GaugeStyle::Text => {
                    let sw = (14.2 * u).max(2.6);
                    let track_c: Hsla = if dark { rgba(0xFFFFFF24).into() } else { rgba(0x00000018).into() };
                    let (c0, c1): (Hsla, Hsla) = if cb >= 0.45 {
                        (rgb(0x34C759).into(), rgb(0x00E5A0).into())
                    } else if is_low {
                        (rgb(0xFF3B30).into(), rgb(0xFF453A).into())
                    } else if dark {
                        (rgb(0xF5F5F7).into(), rgb(0xD8DCE6).into())
                    } else {
                        (rgb(0x1D1D1F).into(), rgb(0x383B44).into())
                    };

                    if shock > 0.02 {
                        let p_rip = 1.0 - shock;
                        stroke_arc(
                            window,
                            cx,
                            cy,
                            r + p_rip * 15.0 * u,
                            0.0,
                            360.0,
                            (2.2 * u).max(0.9),
                            with_alpha(rgb(0x34C759).into(), shock * 0.65),
                        );
                    }

                    stroke_arc(window, cx, cy, r, 0.0, 360.0, sw, track_c);

                    let gap = cb * 14.5;
                    let end_ang = (sweep - if pct_val > 92.0 { gap } else { 0.0 }).max(gap);
                    if has_val && end_ang > gap + 1.0 {
                        stroke_gradient_arc(window, cx, cy, r, gap, end_ang - gap, sw, c0, c1, None);
                        // 仅充电态：翡翠彗星流光沿弧面滑行
                        if cb > 0.05 && end_ang - gap > 12.0 {
                            let prog = (t * 0.65).fract();
                            let (kx, ky) = polar(cx, cy, r, gap + prog * (end_ang - gap));
                            let ka = cb * (prog * PI).sin();
                            fill_circle(window, kx, ky, (6.5 * u).max(2.0), with_alpha(rgb(0x34C759).into(), ka * 0.48));
                            fill_circle(window, kx, ky, (4.0 * u).max(1.3), with_alpha(rgb(0xFFFFFF).into(), ka));
                        }
                    }

                    paint_themed_icon_140(window, GaugeStyle::Apple, p.form, ox, oy, side, compact, fg, c0, dark, t, micro_act);

                    if cb > 0.04 {
                        let nr = (9.5 * u).max(2.8);
                        fill_circle(window, cx, cy - r, nr, with_alpha(p.cutout_bg, cb));
                        let bh = (11.8 * u * (0.75 + 0.25 * cb)).max(3.8);
                        let bw = bh * 0.72;
                        paint_bolt(
                            window,
                            cx - bw * 0.5,
                            cy - r - bh * 0.5,
                            bw,
                            bh,
                            with_alpha(rgb(0x34C759).into(), cb),
                        );
                    }
                }

                // ===========================================================
                // 3. Google · Material 3 Expressive 表现波浪（常态高对比黑/白波浪，低电红，充电绿，无底标）
                // ===========================================================
                GaugeStyle::Google => {
                    let sw = (12.2 * u).max(2.4);
                    let r_wave = 56.5 * u;
                    let active_c: Hsla = if is_low {
                        if dark { rgb(0xFF453A).into() } else { rgb(0xD93025).into() }
                    } else if cb >= 0.45 {
                        if dark { rgb(0x30D158).into() } else { rgb(0x1E8E3E).into() }
                    } else {
                        fg
                    };
                    let track_c = with_alpha(active_c, if dark { 0.22 } else { 0.16 });
                    let scallop_c: Hsla = if dark {
                        rgba(0xFFFFFF12).into()
                    } else {
                        rgba(0xFFFFFFCC).into()
                    };

                    // 8 瓣柔和花瓣容器（常态静止，充电时缓缓旋转）
                    if !compact {
                        paint_scallop(
                            window,
                            cx,
                            cy,
                            43.0 * u,
                            (1.6 + cb * 1.6) * u,
                            8.0,
                            if cb > 0.02 { t * 0.52 * cb } else { 0.0 },
                            scallop_c,
                        );
                    }

                    let gap = if eff_pct >= 99.0 || eff_pct <= 1.0 { 0.0 } else { 14.0 };
                    let active_sw = (sweep - gap * 0.5).max(0.0);
                    let t_start = gap * 0.25 + active_sw + gap;
                    let t_end = 360.0 - gap * 0.75;
                    if t_end > t_start + 1.5 {
                        stroke_arc(window, cx, cy, r_wave, t_start - 90.0, t_end - t_start, sw, track_c);
                    }

                    // 恒定 M3 Expressive 表现波浪（常态静止饱满波浪，充电时丝滑正弦流动）
                    if has_val && active_sw > 1.0 {
                        let wave_amp = (2.5 + cb * 1.1 + shock * 1.2) * u;
                        let wave_phase = if cb > 0.02 || shock > 0.02 { t * 5.2 } else { 0.0 };
                        paint_wavy_arc(
                            window,
                            cx,
                            cy,
                            r_wave,
                            gap * 0.25,
                            active_sw,
                            wave_amp,
                            14.0,
                            wave_phase,
                            sw,
                            active_c,
                        );
                    }

                    paint_themed_icon_140(window, p.style, p.form, ox, oy, side, compact, fg, active_c, dark, t, micro_act);
                }

                // ===========================================================
                // 4. Nothing · Glyph Matrix 点阵矩阵（完全透明适配底！绝不画黑底！）
                // ===========================================================
                GaugeStyle::Nothing => {
                    let segs: usize = if compact { 22 } else { 28 };
                    let active_n = if has_val {
                        ((eff_pct / 100.0) * segs as f32).round().max(1.0) as usize
                    } else {
                        0
                    }
                    .min(segs);

                    let base_active: Hsla = if is_low {
                        rgb(0xD71921).into()
                    } else if cb > 0.45 {
                        if dark { rgb(0x30D158).into() } else { rgb(0x1E8E3E).into() }
                    } else {
                        fg
                    };
                    let off_col: Hsla = if dark { rgba(0xFFFFFF24).into() } else { rgba(0x00000020).into() };

                    let head = (t * 24.0) % (active_n.max(1) as f32);
                    let boot_scan = (1.0 - shock) * segs as f32;
                    let thick = (if compact { 5.4 } else { 4.8 } * u).max(1.35);
                    let r_in = 49.5 * u;
                    let r_out = 64.5 * u;

                    for i in 0..segs {
                        let deg = (i as f32 / segs as f32) * 360.0;
                        let col = if shock > 0.05 && ((i as f32) - boot_scan).abs() < 2.2 {
                            base_active
                        } else if i < active_n {
                            if cb > 0.05 {
                                let mut d = head - i as f32;
                                if d < 0.0 {
                                    d += active_n.max(1) as f32;
                                }
                                let trail = (1.0 - d / 7.5).max(0.0);
                                with_alpha(base_active, 0.40 + 0.60 * (1.0 - cb + cb * trail))
                            } else {
                                base_active
                            }
                        } else {
                            off_col
                        };
                        paint_radial_capsule(window, cx, cy, r_in, r_out, thick, deg, col);
                    }

                    // 充电态顶部硬件呼吸状态点（复刻 Nothing Glyph 呼吸灯）
                    if !compact && cb > 0.2 {
                        let blink = 0.35 + 0.65 * (0.5 + 0.5 * (t * 7.0).sin());
                        fill_circle(
                            window,
                            cx,
                            oy + 27.5 * u,
                            (3.0 * u).max(1.2),
                            with_alpha(base_active, cb * blink),
                        );
                    }

                    paint_themed_icon_140(window, p.style, p.form, ox, oy, side, compact, fg, base_active, dark, t, micro_act);
                }

                // ===========================================================
                // 5. Microsoft · Fluent 2 Acrylic 云母流光（干净无底部多余胶囊）
                // ===========================================================
                GaugeStyle::Fluent => {
                    let sw = (12.8 * u).max(2.4);
                    let track_c: Hsla = if dark { rgba(0xFFFFFF1A).into() } else { rgba(0x00000014).into() };
                    let (c0, c1): (Hsla, Hsla) = if is_low {
                        (rgb(0xE81123).into(), rgb(0xFF6B6B).into())
                    } else if cb > 0.45 {
                        (rgb(0x009EE2).into(), rgb(0x22C55E).into())
                    } else {
                        (rgb(0x0078D4).into(), rgb(0x26C6DA).into())
                    };

                    stroke_arc(window, cx, cy, r, 0.0, 360.0, sw, track_c);
                    if has_val && sweep > 1.0 {
                        stroke_gradient_arc(window, cx, cy, r, 0.0, sweep, sw, c0, c1, None);
                        // 仅充电态：半透明纯白金属微光沿电弧扫过
                        if cb > 0.05 && sweep > 18.0 {
                            let prog = (t * 0.52).fract();
                            let seg = (sweep * 0.38).min(42.0);
                            let s0 = prog * (sweep - seg).max(1.0);
                            let a = cb * 0.52 * (prog * PI).sin();
                            stroke_arc(
                                window,
                                cx,
                                cy,
                                r,
                                s0 - 90.0,
                                seg,
                                sw,
                                with_alpha(rgb(0xFFFFFF).into(), a),
                            );
                        }
                    }

                    paint_themed_icon_140(window, p.style, p.form, ox, oy, side, compact, fg, c0, dark, t, micro_act);
                }

                // ===========================================================
                // 6. Linear · 精密矢量轨道
                // ===========================================================
                GaugeStyle::Linear => {
                    let r_outer = 64.5 * u;
                    let r_main = 55.0 * u;
                    let sw_main = (8.6 * u).max(2.0);
                    let track_c: Hsla = if dark { rgba(0xFFFFFF1E).into() } else { rgba(0x0000001A).into() };
                    let tick_c: Hsla = if dark { rgba(0xFFFFFF32).into() } else { rgba(0x0000002A).into() };

                    stroke_arc(window, cx, cy, r_outer, 0.0, 360.0, (1.4 * u).max(0.85), track_c);
                    for deg in [0.0f32, 90.0, 180.0, 270.0] {
                        let (x1, y1) = polar(cx, cy, 61.0 * u, deg);
                        let (x2, y2) = polar(cx, cy, 67.0 * u, deg);
                        stroke_line(window, x1, y1, x2, y2, (1.6 * u).max(0.9), tick_c);
                    }

                    // 仅充电态：外层 1px 发丝轨道高速激光彗星追光
                    if cb > 0.05 {
                        let head = (t * 150.0) % 360.0;
                        stroke_gradient_arc(
                            window,
                            cx,
                            cy,
                            r_outer,
                            head,
                            48.0,
                            (1.9 * u).max(1.0),
                            with_alpha(rgb(0x6366F1).into(), cb * 0.15),
                            with_alpha(rgb(0x818CF8).into(), cb * 0.95),
                            Some(with_alpha(rgb(0x38BDF8).into(), cb)),
                        );
                    }

                    stroke_arc(window, cx, cy, r_main, 0.0, 360.0, sw_main, track_c);

                    let (c0, c1): (Hsla, Hsla) = if cb > 0.35 {
                        (rgb(0x6366F1).into(), rgb(0x38BDF8).into())
                    } else if is_low {
                        (rgb(0xEF4444).into(), rgb(0xF87171).into())
                    } else {
                        (fg, fg)
                    };

                    if has_val && sweep > 1.0 {
                        stroke_gradient_arc(window, cx, cy, r_main, 0.0, sweep, sw_main, c0, c1, None);
                        if cb > 0.1 || shock > 0.05 {
                            let (txp, typ) = polar(cx, cy, r_main, sweep);
                            fill_circle(
                                window,
                                txp,
                                typ,
                                ((3.3 + shock * 3.0) * u).max(1.3),
                                rgb(0x818CF8).into(),
                            );
                        }
                    }

                    let icon_acc = if cb > 0.35 { rgb(0x818CF8).into() } else { c0 };
                    paint_themed_icon_140(window, p.style, p.form, ox, oy, side, compact, fg, icon_acc, dark, t, micro_act);
                }
            }
        },
    )
    .size(px(p.size))
}

// ---------------------------------------------------------------------------
// 风格画廊卡片专属舞台纹理背景（全部自然适配浅/深色，Nothing 不再强塞黑底）
// ---------------------------------------------------------------------------

pub fn style_stage_backdrop(style: GaugeStyle, dark: bool) -> impl IntoElement {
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
            match style {
                GaugeStyle::Optical => {
                    let orbs: &[(f32, f32, f32, u32, f32)] = if dark {
                        &[(0.22, 0.24, 0.55, 0x38BDF8, 0.14), (0.80, 0.78, 0.52, 0x818CF8, 0.14)]
                    } else {
                        &[(0.22, 0.24, 0.55, 0x7DD3FC, 0.20), (0.82, 0.78, 0.52, 0xC7D2FE, 0.22)]
                    };
                    paint_soft_orbs(window, ox, oy, w, h, orbs);
                }
                GaugeStyle::Apple => {
                    let orbs: &[(f32, f32, f32, u32, f32)] = if dark {
                        &[(0.20, 0.22, 0.52, 0x34C759, 0.14), (0.82, 0.78, 0.52, 0x0A84FF, 0.13)]
                    } else {
                        &[(0.20, 0.22, 0.52, 0x34C759, 0.12), (0.82, 0.78, 0.52, 0x007AFF, 0.10)]
                    };
                    paint_soft_orbs(window, ox, oy, w, h, orbs);
                }
                GaugeStyle::Nothing => {
                    // 自适应浅/深色的精致 12px 微点阵纹理（浅色用淡灰点、深色用淡白点）
                    let dot_c: Hsla = if dark { rgba(0xFFFFFF16).into() } else { rgba(0x0F172A14).into() };
                    let step = 12.0;
                    let mut y = oy + 6.0;
                    while y < oy + h - 4.0 {
                        let mut x = ox + 6.0;
                        while x < ox + w - 4.0 {
                            fill_circle(window, x, y, 0.85, dot_c);
                            x += step;
                        }
                        y += step;
                    }
                }
                GaugeStyle::Linear => {
                    let line_c: Hsla = if dark { rgba(0xFFFFFF0D).into() } else { rgba(0x0F172A0C).into() };
                    let step = 16.0;
                    let mut x = ox + step;
                    while x < ox + w {
                        stroke_line(window, x, oy, x, oy + h, 0.8, line_c);
                        x += step;
                    }
                    let mut y = oy + step;
                    while y < oy + h {
                        stroke_line(window, ox, y, ox + w, y, 0.8, line_c);
                        y += step;
                    }
                }
                GaugeStyle::Fluent => {
                    let orbs: &[(f32, f32, f32, u32, f32)] = if dark {
                        &[(0.50, 0.10, 0.65, 0x0078D4, 0.16), (0.85, 0.85, 0.50, 0x26C6DA, 0.12)]
                    } else {
                        &[(0.50, 0.10, 0.65, 0x60CDFF, 0.18), (0.85, 0.85, 0.50, 0x99F6E4, 0.15)]
                    };
                    paint_soft_orbs(window, ox, oy, w, h, orbs);
                }
                GaugeStyle::Google | GaugeStyle::Text => {}
            }
        },
    )
    .size_full()
}

fn paint_soft_orbs(window: &mut Window, ox: f32, oy: f32, w: f32, h: f32, orbs: &[(f32, f32, f32, u32, f32)]) {
    for &(fx, fy, fr, hex, max_a) in orbs {
        let cx = ox + w * fx;
        let cy = oy + h * fy;
        let max_r = w.max(h) * fr;
        let layers = 5;
        for i in 0..layers {
            let frac = 1.0 - (i as f32 / layers as f32);
            let mut col: Hsla = rgb(hex).into();
            col.a = max_a / layers as f32 * (1.2 - frac * 0.4);
            fill_circle(window, cx, cy, max_r * frac, col);
        }
    }
}

// ---------------------------------------------------------------------------
// 侧边栏与窗口控制矢量图标
// ---------------------------------------------------------------------------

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
            paint_soft_orbs(window, ox, oy, w, h, orbs);
        },
    )
    .size_full()
}

pub fn nav_icon(idx: u8, size: f32, color: Hsla) -> impl IntoElement {
    canvas(
        |bounds, _, _| bounds,
        move |bounds: Bounds<Pixels>, _, window, _| {
            let ox: f32 = bounds.origin.x.into();
            let oy: f32 = bounds.origin.y.into();
            let side: f32 = bounds.size.width.min(bounds.size.height).into();
            let s = side / 24.0;
            let sw = (1.9 * s).max(1.25);
            let tx = |v: f32| ox + v * s;
            let ty = |v: f32| oy + v * s;
            match idx {
                0 => {
                    stroke_round_rect(window, tx(3.0), ty(5.0), 18.0 * s, 14.0 * s, 4.0 * s, sw, color);
                    stroke_line(window, tx(7.5), ty(12.0), tx(11.5), ty(12.0), sw, color);
                    fill_circle(window, tx(16.0), ty(12.0), 1.6 * s, color);
                }
                1 => {
                    stroke_arc(window, tx(12.0), ty(12.0), 8.6 * s, 0.0, 360.0, sw, color);
                    stroke_arc(window, tx(12.0), ty(12.0), 4.2 * s, -90.0, 240.0, sw, color);
                    fill_circle(window, tx(12.0), ty(12.0), 1.3 * s, color);
                }
                2 => {
                    stroke_line(window, tx(4.0), ty(7.5), tx(20.0), ty(7.5), sw, color);
                    fill_circle(window, tx(9.5), ty(7.5), 2.3 * s, color);
                    stroke_line(window, tx(4.0), ty(16.5), tx(20.0), ty(16.5), sw, color);
                    fill_circle(window, tx(15.0), ty(16.5), 2.3 * s, color);
                }
                3 => {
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

pub fn window_caption_icon(kind: u8, color: Hsla) -> impl IntoElement {
    canvas(
        |_, _, _| {},
        move |bounds, _, window, _| {
            let cx = f32::from(bounds.origin.x) + f32::from(bounds.size.width) * 0.5;
            let cy = f32::from(bounds.origin.y) + f32::from(bounds.size.height) * 0.5;
            let sw = 1.15f32;
            match kind {
                0 => stroke_line(window, cx - 5.0, cy, cx + 5.0, cy, sw, color),
                1 => stroke_round_rect(window, cx - 4.75, cy - 4.75, 9.5, 9.5, 1.5, sw, color),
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
                _ => {
                    stroke_line(window, cx - 4.8, cy - 4.8, cx + 4.8, cy + 4.8, 1.25, color);
                    stroke_line(window, cx + 4.8, cy - 4.8, cx - 4.8, cy + 4.8, 1.25, color);
                }
            }
        },
    )
    .size(px(12.0))
}

/// Apple 风格极简矢量电量趋势折线图（24h / 7d，充电段绿色高亮，断档自动留空不乱插值）。
pub fn battery_sparkline(
    points: Vec<wmon_core::history::Sample>,
    now_unix: u64,
    window_secs: u64,
    line_col: Hsla,
    charge_col: Hsla,
    grid_col: Hsla,
) -> impl IntoElement {
    canvas(
        |bounds, _, _| bounds,
        move |bounds: Bounds<Pixels>, _, window, _| {
            let ox: f32 = bounds.origin.x.into();
            let oy: f32 = bounds.origin.y.into();
            let w: f32 = bounds.size.width.into();
            let h: f32 = bounds.size.height.into();
            if w <= 10.0 || h <= 10.0 {
                return;
            }
            let pad_y = 6.0;
            let plot_h = (h - pad_y * 2.0).max(4.0);
            for frac in [0.0f32, 0.5, 1.0] {
                let y = oy + pad_y + plot_h * frac;
                stroke_line(window, ox, y, ox + w, y, 0.75, grid_col);
            }
            if points.is_empty() {
                return;
            }
            let start_ts = now_unix.saturating_sub(window_secs);
            let span = window_secs.max(1) as f32;
            let max_gap = (window_secs / 6).max(3 * 3600);
            let coord = |s: wmon_core::history::Sample| -> (f32, f32) {
                let fx = (s.ts.saturating_sub(start_ts) as f32 / span).clamp(0.0, 1.0);
                let fy = 1.0 - (s.percent.min(100) as f32 / 100.0);
                (ox + fx * w, oy + pad_y + fy * plot_h)
            };
            for pair in points.windows(2) {
                let (a, b) = (pair[0], pair[1]);
                if b.ts.saturating_sub(a.ts) > max_gap {
                    continue;
                }
                let (x1, y1) = coord(a);
                let (x2, y2) = coord(b);
                let col = if a.charging || b.charging { charge_col } else { line_col };
                stroke_line(window, x1, y1, x2, y2, 2.0, col);
            }
            if let Some(&last) = points.last() {
                let (lx, ly) = coord(last);
                let col = if last.charging { charge_col } else { line_col };
                fill_circle(window, lx, ly, 3.2, col);
            }
        },
    )
    .w_full()
    .h(px(62.0))
}
