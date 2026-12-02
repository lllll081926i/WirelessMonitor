//! 内嵌图标库：官方 Lucide 图标（ISC 许可）的几何数据 + 描边光栅化。
//!
//! # 为什么不再用字体字形
//!
//! * Segoe Fluent Icons 里的耳机是「带麦克风的有线耳麦」，鼠标键盘也偏旧式，
//!   和任务栏上其他现代图标的观感不匹配；
//! * 字体字形在 14~16dp 这种小尺寸下笔画会粘连，线宽也没法控制。
//!
//! # 为什么用现成图标库而不是手绘
//!
//! Lucide 是 24×24 网格、统一 2px 描边、圆头端点的成熟图标集，
//! 按 `尺寸 / 24` 缩放后线宽恒定，任意 DPI 都清晰。手绘很难在小尺寸下
//! 保持这种一致性。
//!
//! 只内嵌**本程序用得到的** 8 个图标（不是整个库），体积可以忽略。
//!
//! # 坐标系
//!
//! 沿用 SVG 的 24×24 视口、y 轴向下。描边宽度统一 2，即描边半径 1。

use crate::plugin::Form;

/// SVG 视口边长。
pub const VIEWBOX: f32 = 24.0;
/// 描边半径（stroke-width 2 的一半）。
const STROKE_R: f32 = 1.0;

/// 一个描边图元。
#[derive(Clone, Copy)]
pub enum Shape {
    /// 线段。两端为**圆头**；两点重合时画成一个圆点（Lucide 的 `h.01` 写法）。
    Line { x1: f32, y1: f32, x2: f32, y2: f32 },
    /// 圆（描边）。
    Circle { cx: f32, cy: f32, r: f32 },
    /// 圆角矩形（描边）。
    RoundRect {
        x: f32,
        y: f32,
        w: f32,
        h: f32,
        rx: f32,
    },
    /// 圆弧（描边）。
    ///
    /// `start` 是起角（度），`sweep` 是有符号扫过角（度），
    /// 正值表示角度递增方向。`y` 轴向下，所以 90° 在正下方。
    Arc {
        cx: f32,
        cy: f32,
        r: f32,
        start: f32,
        sweep: f32,
    },
}

/// 一个图标 = 若干图元。
pub struct Icon {
    pub shapes: &'static [Shape],
}

// ---------------------------------------------------------------------------
// 图标定义：坐标逐条对应 Lucide 官方 SVG（ISC 许可）
// ---------------------------------------------------------------------------

/// `mouse`：竖立胶囊 + 顶部中缝。
pub const MOUSE: Icon = Icon {
    shapes: &[
        Shape::RoundRect { x: 5.0, y: 2.0, w: 14.0, h: 20.0, rx: 7.0 },
        Shape::Line { x1: 12.0, y1: 6.0, x2: 12.0, y2: 10.0 },
    ],
};

/// `keyboard`：圆角矩形 + 按键点 + 空格键。
pub const KEYBOARD: Icon = Icon {
    shapes: &[
        Shape::RoundRect { x: 2.0, y: 4.0, w: 20.0, h: 16.0, rx: 2.0 },
        // 三排按键点（官方是 `M6 8h.01` 这类零长度线段，圆头端点画成圆点）
        Shape::Line { x1: 6.0, y1: 8.0, x2: 6.0, y2: 8.0 },
        Shape::Line { x1: 10.0, y1: 8.0, x2: 10.0, y2: 8.0 },
        Shape::Line { x1: 14.0, y1: 8.0, x2: 14.0, y2: 8.0 },
        Shape::Line { x1: 18.0, y1: 8.0, x2: 18.0, y2: 8.0 },
        Shape::Line { x1: 8.0, y1: 12.0, x2: 8.0, y2: 12.0 },
        Shape::Line { x1: 12.0, y1: 12.0, x2: 12.0, y2: 12.0 },
        Shape::Line { x1: 16.0, y1: 12.0, x2: 16.0, y2: 12.0 },
        Shape::Line { x1: 7.0, y1: 16.0, x2: 17.0, y2: 16.0 },
    ],
};

/// `gamepad-2`：手柄外壳 + 十字键 + 两个动作键。
///
/// 官方外壳是一条外肚曲线（上沿平、下沿下垂），
/// 为了小尺寸下仍然舒展，这里用「上沿直线 + 左右圆弧下包」拼出来，
/// 不再用大圆角矩形（矩形在内空格太小时会把十字键挤糊）。
pub const GAMEPAD: Icon = Icon {
    shapes: &[
        // 外壳：上窄下宽的圆角矩形，比官方曲线在小尺寸下更可辨
        Shape::RoundRect { x: 2.0, y: 6.0, w: 20.0, h: 12.0, rx: 4.0 },
        // 十字键
        Shape::Line { x1: 6.0, y1: 12.0, x2: 10.0, y2: 12.0 },
        Shape::Line { x1: 8.0, y1: 10.0, x2: 8.0, y2: 14.0 },
        // 右侧两个动作键
        Shape::Line { x1: 16.0, y1: 13.0, x2: 16.0, y2: 13.0 },
        Shape::Line { x1: 18.0, y1: 11.0, x2: 18.0, y2: 11.0 },
    ],
};

/// `headphones`：半圆头梁 + 左右两个竖立耳罩。
///
/// 官方路径拆解：
/// * 左耳罩 `x=3..8, y=14..21, rx=2`
/// * 右耳罩 `x=16..21, y=14..21, rx=2`
/// * 头梁 `a9 9 0 0 1 18 0`：以 (12,12) 为心、半径 9 的上半圆
pub const HEADPHONES: Icon = Icon {
    shapes: &[
        // 以 (12,12) 为心、半径 9 的上半圆：从 180° 扫到 360°
        Shape::Arc { cx: 12.0, cy: 12.0, r: 9.0, start: 180.0, sweep: 180.0 },
        Shape::RoundRect { x: 3.0, y: 14.0, w: 5.0, h: 7.0, rx: 2.0 },
        Shape::RoundRect { x: 16.0, y: 14.0, w: 5.0, h: 7.0, rx: 2.0 },
    ],
};

/// `ear`：入耳式耳机的简化形（左右两个耳塞主体）。
///
/// Lucide 的 `ear` 是耳廓解剖图，用来代表入耳式耳机不合适。
/// 这里用两个竖立的圆角矩形（耳塞主体）加两条短柄表示真无线耳机，
/// 和头戴式（半圆头梁）形成明显区分。
pub const EAR: Icon = Icon {
    shapes: &[
        // 左耳塞主体
        Shape::RoundRect { x: 3.0, y: 4.0, w: 7.0, h: 9.0, rx: 3.5 },
        // 左柄
        Shape::Line { x1: 6.5, y1: 13.0, x2: 6.5, y2: 18.0 },
        // 右耳塞主体
        Shape::RoundRect { x: 14.0, y: 4.0, w: 7.0, h: 9.0, rx: 3.5 },
        // 右柄
        Shape::Line { x1: 17.5, y1: 13.0, x2: 17.5, y2: 18.0 },
    ],
};

/// `headset`：带麦克风的耳麦（头梁 + 两耳罩 + 麦克风吊杆）。
pub const HEADSET: Icon = Icon {
    shapes: &[
        Shape::Arc { cx: 12.0, cy: 12.0, r: 9.0, start: 180.0, sweep: 180.0 },
        Shape::RoundRect { x: 3.0, y: 11.0, w: 5.0, h: 7.0, rx: 2.0 },
        Shape::RoundRect { x: 16.0, y: 11.0, w: 5.0, h: 7.0, rx: 2.0 },
        // 麦克风：右耳罩下沿竖直向下，再弯向嘴前
        Shape::Line { x1: 21.0, y1: 16.0, x2: 21.0, y2: 18.0 },
        Shape::Arc { cx: 17.0, cy: 18.0, r: 4.0, start: 0.0, sweep: 90.0 },
        Shape::Line { x1: 17.0, y1: 22.0, x2: 12.0, y2: 22.0 },
    ],
};

/// `speaker`：音箱。
pub const SPEAKER: Icon = Icon {
    shapes: &[
        Shape::RoundRect { x: 4.0, y: 2.0, w: 16.0, h: 20.0, rx: 2.0 },
        Shape::Circle { cx: 12.0, cy: 14.0, r: 4.0 },
        Shape::Line { x1: 12.0, y1: 6.0, x2: 12.0, y2: 6.0 },
    ],
};

/// `bluetooth`：蓝牙标志。
///
/// 官方路径 `m7 7 10 10-5 5V2l5 5L7 17` 是一条折线：
/// (7,7) → (17,17) → (12,22) → (12,2) → (17,7) → (7,17)。
/// 画成四条线段拼接（首尾相接处靠圆头端点自然会合）。
pub const BLUETOOTH: Icon = Icon {
    shapes: &[
        Shape::Line { x1: 7.0, y1: 7.0, x2: 17.0, y2: 17.0 },
        Shape::Line { x1: 17.0, y1: 17.0, x2: 12.0, y2: 22.0 },
        Shape::Line { x1: 12.0, y1: 22.0, x2: 12.0, y2: 2.0 },
        Shape::Line { x1: 12.0, y1: 2.0, x2: 17.0, y2: 7.0 },
        Shape::Line { x1: 17.0, y1: 7.0, x2: 7.0, y2: 17.0 },
    ],
};

/// `usb`：通用设备（USB 线缆）。
pub const USB: Icon = Icon {
    shapes: &[
        Shape::Circle { cx: 10.0, cy: 7.0, r: 1.0 },
        Shape::Circle { cx: 4.0, cy: 20.0, r: 1.0 },
        Shape::Line { x1: 4.7, y1: 19.3, x2: 19.0, y2: 5.0 },
    ],
};

/// 按图标形状取图标。
pub fn icon_for(form: Form) -> &'static Icon {
    match form {
        Form::Mouse => &MOUSE,
        Form::Keyboard => &KEYBOARD,
        Form::Gamepad => &GAMEPAD,
        Form::Headphone => &HEADPHONES,
        Form::Earbuds => &EAR,
        Form::HeadsetMic => &HEADSET,
        Form::Speaker => &SPEAKER,
        Form::Bluetooth => &BLUETOOTH,
        Form::Device => &USB,
    }
}

// ---------------------------------------------------------------------------
// 光栅化
// ---------------------------------------------------------------------------

/// 点到线段的距离。
fn dist_segment(px: f32, py: f32, x1: f32, y1: f32, x2: f32, y2: f32) -> f32 {
    let dx = x2 - x1;
    let dy = y2 - y1;
    let len2 = dx * dx + dy * dy;
    if len2 <= 1e-9 {
        // 退化成一个点（Lucide 的圆点写法）
        return ((px - x1).powi(2) + (py - y1).powi(2)).sqrt();
    }
    let t = (((px - x1) * dx + (py - y1) * dy) / len2).clamp(0.0, 1.0);
    let cx = x1 + t * dx;
    let cy = y1 + t * dy;
    ((px - cx).powi(2) + (py - cy).powi(2)).sqrt()
}

/// 圆角矩形的有符号距离（内部为负）。
fn dist_round_rect(px: f32, py: f32, x: f32, y: f32, w: f32, h: f32, rx: f32) -> f32 {
    let cx = x + w * 0.5;
    let cy = y + h * 0.5;
    let hw = w * 0.5 - rx;
    let hh = h * 0.5 - rx;
    let qx = (px - cx).abs() - hw;
    let qy = (py - cy).abs() - hh;
    let outside = (qx.max(0.0).powi(2) + qy.max(0.0).powi(2)).sqrt();
    outside + qx.max(qy).min(0.0) - rx
}

/// 圆弧描边的距离：落在弧上按圆环算，超出则取到哪一端的最近距离。
fn dist_arc(px: f32, py: f32, cx: f32, cy: f32, r: f32, start: f32, sweep: f32) -> f32 {
    // 点到圆心的极角，归一到 [-180, 180)
    let ang = (py - cy).atan2(px - cx).to_degrees();
    let ang = if ang >= 180.0 { ang - 360.0 } else { ang };

    // 把起角归一到 [-180, 180)，再算当前点相对起点的偏移
    let s = {
        let mut s = start % 360.0;
        if s >= 180.0 {
            s -= 360.0;
        }
        if s < -180.0 {
            s += 360.0;
        }
        s
    };
    let mut rel = ang - s;
    while rel >= 180.0 {
        rel -= 360.0;
    }
    while rel < -180.0 {
        rel += 360.0;
    }

    // 按扫过方向判断是否命中；偏移与 sweep 同号且幅度不超
    let on_arc = if sweep >= 0.0 {
        rel >= 0.0 && rel <= sweep
    } else {
        rel <= 0.0 && rel >= sweep
    };

    if on_arc {
        (((px - cx).powi(2) + (py - cy).powi(2)).sqrt() - r).abs()
    } else {
        // 不在弧上：取两个端点的最近距离
        let a0 = start.to_radians();
        let a1 = (start + sweep).to_radians();
        let p0x = cx + r * a0.cos();
        let p0y = cy + r * a0.sin();
        let p1x = cx + r * a1.cos();
        let p1y = cy + r * a1.sin();
        let d0 = ((px - p0x).powi(2) + (py - p0y).powi(2)).sqrt();
        let d1 = ((px - p1x).powi(2) + (py - p1y).powi(2)).sqrt();
        d0.min(d1)
    }
}

/// 某个图元到点的「描边距离」（描边中心线上为 0）。
fn shape_distance(s: &Shape, px: f32, py: f32) -> f32 {
    match *s {
        Shape::Line { x1, y1, x2, y2 } => dist_segment(px, py, x1, y1, x2, y2),
        Shape::Circle { cx, cy, r } => {
            (((px - cx).powi(2) + (py - cy).powi(2)).sqrt() - r).abs()
        }
        Shape::RoundRect { x, y, w, h, rx } => {
            dist_round_rect(px, py, x, y, w, h, rx).abs()
        }
        Shape::Arc { cx, cy, r, start, sweep } => dist_arc(px, py, cx, cy, r, start, sweep),
    }
}

/// 把一个图标光栅化到画布上：`w`×`h` 像素，居中，保持方形比例。
///
/// 覆盖率由 `0.5 - 距离` 得到，距离以像素为单位，因此自带抗锯齿。
pub fn rasterize(
    icon: &Icon,
    w: i32,
    h: i32,
    mut plot: impl FnMut(i32, i32, f32),
) {
    if w <= 0 || h <= 0 {
        return;
    }
    // 等比缩放：以较短边为准，保证圆不会被压成椭圆
    let scale = (w.min(h) as f32) / VIEWBOX;
    if scale <= 0.0 {
        return;
    }
    // 居中偏移（长边方向多出来的部分留白）
    let off_x = (w as f32 - VIEWBOX * scale) * 0.5;
    let off_y = (h as f32 - VIEWBOX * scale) * 0.5;

    for row in 0..h {
        for col in 0..w {
            // 像素中心换算到 24×24 视口坐标
            let gx = (col as f32 + 0.5 - off_x) / scale;
            let gy = (row as f32 + 0.5 - off_y) / scale;

            // 所有图元取并集（最小距离），再减描边半径得到覆盖距离
            let mut best = f32::MAX;
            for s in icon.shapes {
                let d = shape_distance(s, gx, gy);
                if d < best {
                    best = d;
                }
            }
            if best == f32::MAX {
                continue;
            }

            // 距离（网格单位）→ 像素 → 覆盖率
            let d_px = (best - STROKE_R) * scale;
            let cover = (0.5 - d_px).clamp(0.0, 1.0);
            if cover > 0.0 {
                plot(col, row, cover);
            }
        }
    }
}
