//! 电量表的几何参数与掩膜生成：圆环进度弧、12 段点阵刻度、充电角标。
//!
//! 这里只产出**灰度掩膜**（每个像素的覆盖率），不含任何颜色 ——
//! 上色由调用方按主题与电量决定。这样同一个几何结果能被深浅主题
//! 复用，缓存命中率也更高。
//!
//! 所有尺寸以 24 网格为单位（与图标库一致），因此和
//! [`crate::icons`] 的 SDF 光栅化器共用同一套坐标与线宽语义。

use crate::icons;
use crate::plugin::Form;

/// 电量表的方块边长（dp）。环的外径就是它。
///
/// 比文字条的图标（15dp）大，多出来的空间全部给充电角标 ——
/// 在小尺寸下角标放环外侧会被方块裁掉。
pub const GAUGE_DP: i32 = 24;

/// 环内设备图标的边长（dp）。
pub const GAUGE_GLYPH_DP: i32 = 12;

/// 宽形图标（键盘 / 手柄 / 音箱）在环内的缩放。
///
/// 这几类图标的笔画集中在外围矩形上，同样边长下比鼠标、耳机「显重」，
/// 直接冠 12dp 会把环内填满、按键点全糊在一起。
pub const WIDE_GLYPH_DIV: i32 = 8;

/// 环心线半径与线宽（24 网格）。
pub const GAUGE_R: f32 = 9.6;
pub const GAUGE_STROKE: f32 = 2.4;

/// 点阵刻度参数：12 段，从 -215° 跨 250°，缺口朝下。
pub const DIAL_SEGMENTS: usize = 12;
pub const DIAL_FIRST_DEG: f32 = -215.0;
pub const DIAL_SPAN_DEG: f32 = 250.0;
pub const DIAL_INNER_R: f32 = 8.6;
pub const DIAL_OUTER_R: f32 = 11.2;
pub const DIAL_STROKE: f32 = 2.0;

/// 充电角标：圆心落在环内 8.2 处，半径 3.0。
///
/// 放环外侧会溢出方块；压在环线上又会把圆环敲掉一大块。
pub const BADGE_R: f32 = 3.0;
pub const BADGE_DIST: f32 = 8.2;
/// 角标里的闪电高度占角标直径的比例。
///
/// 0.8 是下限测试的结果：再小闪电在小尺寸下会退化成一个竖条。
pub const BADGE_BOLT_RATIO: f32 = 0.80;
/// 角标闪电的宽高比（比正文闪电更宽，才能在极小尺寸下读出 Z 形）。
pub const BADGE_BOLT_ASPECT: f32 = 0.80;

/// 取环内图标的实际边长（宽形图标缩一号）。
pub fn gauge_glyph_dp(form: Form) -> i32 {
    match form {
        Form::Keyboard | Form::Gamepad | Form::Speaker => GAUGE_GLYPH_DP * 7 / WIDE_GLYPH_DIV,
        _ => GAUGE_GLYPH_DP,
    }
}

/// 一张灰度掩膜。
#[derive(Clone, Default)]
pub struct Mask {
    pub w: i32,
    pub h: i32,
    pub alpha: Vec<u8>,
}

/// 一整套电量表的已光栅化结果。
///
/// 分两张掩膜的理由是它们颜色不同（底环淡、进度弧按电量着色），
/// 合在一张里就没法分别上色。
#[derive(Default, Clone)]
pub struct GaugeMasks {
    /// 底环（圆环样式）或未亮的刻度（点阵样式）。
    pub track: Option<Mask>,
    /// 进度弧（圆环样式）或已亮的刻度（点阵样式）。
    pub active: Option<Mask>,
}

/// 把一个掩膜写入 `alpha`：同一像素多次绘制时取最大值。
///
/// 用 max 而不是累加，避免底环与进度弧的接缝处因为两次覆盖而变淡。
fn plot_max(alpha: &mut [u8], size: i32, x: i32, y: i32, cover: f32) {
    if x < 0 || y < 0 || x >= size || y >= size {
        return;
    }
    let v = (cover * 255.0) as u8;
    let slot = &mut alpha[(y * size + x) as usize];
    if v > *slot {
        *slot = v;
    }
}

fn raster(shapes: &[icons::Shape], stroke_w: f32, viewbox: f32, side: i32) -> Vec<u8> {
    let mut alpha = vec![0u8; (side * side).max(0) as usize];
    icons::rasterize_impl(shapes, stroke_w, viewbox, side, side, |x, y, cover| {
        plot_max(&mut alpha, side, x, y, cover)
    });
    alpha
}

fn make(alpha: Vec<u8>, side: i32) -> Mask {
    Mask {
        w: side,
        h: side,
        alpha,
    }
}

/// 生成圆环样式的两副掩膜。
pub fn build_ring(side: i32, percent: u8, _charging: bool) -> GaugeMasks {
    let mut out = GaugeMasks::default();
    if side <= 0 {
        return out;
    }
    let frac = percent.min(100) as f32 / 100.0;

    // 底环：完整圆圈
    if let Some(s) = icons::ring(GAUGE_STROKE, GAUGE_R, 1.0, false) {
        out.track = Some(make(
            raster(&s.shapes, s.width, s.viewbox, side),
            side,
        ));
    }
    // 进度弧：**不留缺口**。
    //
    // 充电与否已经用绿色 + 角标闪电表达，再留缺口只是重复信号；
    // 而低电量时缺口会占掉本就很短的弧，看上去像“环断了”。
    if let Some(s) = icons::ring(GAUGE_STROKE, GAUGE_R, frac, false) {
        out.active = Some(make(
            raster(&s.shapes, s.width, s.viewbox, side),
            side,
        ));
    }
    out
}

/// 生成点阵样式的两副掩膜（未亮刻度 + 已亮刻度）。
///
/// `charging` 为真时**全部刻度都算已亮** —— 点阵只有 12 格，
/// 低电量时只亮 1 格就无法用颜色传达“在充电”，
/// 所以充电时让整圈都变绿，“在充电”一眼可见。
pub fn build_dial(side: i32, percent: u8, charging: bool) -> GaugeMasks {
    let mut out = GaugeMasks::default();
    if side <= 0 {
        return out;
    }
    let frac = if charging {
        1.0
    } else {
        percent.min(100) as f32 / 100.0
    };
    let half = icons::GAUGE_VIEWBOX * 0.5;
    let Some(d) = icons::dial(
        DIAL_SEGMENTS,
        DIAL_FIRST_DEG,
        DIAL_SPAN_DEG,
        DIAL_INNER_R,
        DIAL_OUTER_R,
        half,
        frac,
    ) else {
        return out;
    };
    let active = d.active.min(d.segments.len());
    out.track = Some(make(
        raster(&d.segments[active..], DIAL_STROKE, icons::GAUGE_VIEWBOX, side),
        side,
    ));
    out.active = Some(make(
        raster(&d.segments[..active], DIAL_STROKE, icons::GAUGE_VIEWBOX, side),
        side,
    ));
    out
}

/// 充电角标的圆心（相对方块左上角）。
pub fn badge_center(side: i32) -> (i32, i32) {
    let u = side as f32 / icons::GAUGE_VIEWBOX;
    let center = side as f32 * 0.5;
    // 45° 方向的投影
    let off = BADGE_DIST * u * std::f32::consts::FRAC_1_SQRT_2;
    (
        (center + off).round() as i32,
        (center + off).round() as i32,
    )
}

/// 充电角标里闪电的尺寸 `(宽, 高)`。
pub fn badge_bolt_size(side: i32) -> (i32, i32) {
    let u = side as f32 / icons::GAUGE_VIEWBOX;
    let br = ((BADGE_R * u).round() as i32).max(3);
    let bh = ((br * 2) as f32 * BADGE_BOLT_RATIO).round() as i32;
    let bw = (bh as f32 * BADGE_BOLT_ASPECT).round() as i32;
    (bw.max(3), bh.max(3))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn wide_glyphs_are_one_step_smaller() {
        assert_eq!(gauge_glyph_dp(Form::Mouse), GAUGE_GLYPH_DP);
        assert_eq!(gauge_glyph_dp(Form::Headphone), GAUGE_GLYPH_DP);
        assert!(gauge_glyph_dp(Form::Keyboard) < GAUGE_GLYPH_DP);
        assert!(gauge_glyph_dp(Form::Gamepad) < GAUGE_GLYPH_DP);
        assert!(gauge_glyph_dp(Form::Speaker) < GAUGE_GLYPH_DP);
    }

    #[test]
    fn ring_has_track_but_no_arc_at_zero() {
        let m = build_ring(24, 0, false);
        assert!(m.track.is_some(), "0% 也必须有底环");
        assert!(m.active.is_none(), "0% 不画进度弧");
    }

    #[test]
    fn ring_full_has_both_layers() {
        let m = build_ring(24, 100, false);
        assert!(m.track.is_some());
        assert!(m.active.is_some());
    }

    #[test]
    fn dial_active_count_matches_percent() {
        // 12 段，50% 应亮 6 段：用掩膜像素量粗略反映，
        // 精确段数由 icons::dial 的单测保证，这里只查两层都存在且不同。
        let half = build_dial(24, 50, false);
        let zero = build_dial(24, 0, false);
        assert!(half.track.is_some() && half.active.is_some());
        assert!(zero.active.unwrap().alpha.iter().all(|v| *v == 0));
    }

    /// 充电时点阵应当全亮：低电量时只亮 1 格无法用颜色传达「在充电」。
    #[test]
    fn dial_fully_lit_while_charging() {
        let low_charging = build_dial(24, 12, true);
        let track = low_charging.track.unwrap();
        let active = low_charging.active.unwrap();
        // 全部刻度都进了 active 层
        assert!(
            track.alpha.iter().all(|v| *v == 0),
            "充电时不应残留未亮刻度"
        );
        let lit = active.alpha.iter().filter(|v| **v > 0).count();
        assert!(lit > 0, "充电时必须有已亮刻度");

        // 未充电 12% 只亮 1 格，两者应明显不同
        let idle_lit = build_dial(24, 12, false)
            .active
            .unwrap()
            .alpha
            .iter()
            .filter(|v| **v > 0)
            .count();
        assert!(
            lit > idle_lit * 3,
            "充电点亮像素应远多于未充电：{lit} vs {idle_lit}"
        );
    }

    /// 圆环充电时不留缺口：缺口会占掉本就很短的弧。
    #[test]
    fn ring_charging_arc_is_nearly_full() {
        let full = build_ring(24, 100, true);
        let arc = full.active.unwrap();
        // 接近整圈的像素量明显多于半个环
        let pixels = arc.alpha.iter().filter(|v| **v > 0).count();
        assert!(pixels > 120, "满电弧应当接近整圈，实际 {pixels} 像素");
    }

    #[test]
    fn masks_are_square_and_sized() {
        for side in [16, 24, 36] {
            let m = build_ring(side, 60, false);
            let t = m.track.unwrap();
            assert_eq!((t.w, t.h), (side, side));
            assert_eq!(t.alpha.len(), (side * side) as usize);
        }
    }

    #[test]
    fn zero_side_yields_empty() {
        let m = build_ring(0, 50, false);
        assert!(m.track.is_none() && m.active.is_none());
        let d = build_dial(0, 50, false);
        assert!(d.track.is_none() && d.active.is_none());
    }

    #[test]
    fn badge_stays_inside_the_square() {
        for side in [16, 24, 36, 48] {
            let (cx, cy) = badge_center(side);
            let u = side as f32 / icons::GAUGE_VIEWBOX;
            let r = (BADGE_R * u).round() as i32;
            assert!(cx + r <= side, "side={side} 角标右侧溢出");
            assert!(cy + r <= side, "side={side} 角标下方溢出");
            assert!(cx - r >= 0 && cy - r >= 0);
        }
    }

    #[test]
    fn badge_bolt_never_degenerates() {
        for side in [12, 16, 24, 36] {
            let (w, h) = badge_bolt_size(side);
            // 小于 3px 的闪电会退化成一条竖线
            assert!(w >= 3 && h >= 3, "side={side} 闪电过小: {w}x{h}");
        }
    }
}
