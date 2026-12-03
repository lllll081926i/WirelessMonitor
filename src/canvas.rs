//! 离屏像素画布与基础颜色类型。
//!
//! 任务栏挂件的绘制全程在内存像素缓冲上完成，最后一次性
//! `UpdateLayeredWindow` 提交。这里只做纯计算，不碰任何 Windows 句柄 ——
//! 因此在任意平台都能编译和测试。

use crate::gauge::Mask;

/// 一个不透明颜色（0..255）。
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Rgb(pub u8, pub u8, pub u8);

/// 与 DIB 布局一致的像素缓冲（`0xAARRGGBB`，小端即 BGRA）。
pub struct Canvas {
    pub w: i32,
    pub h: i32,
    pub px: Vec<u32>,
}

impl Canvas {
    pub fn new(w: i32, h: i32) -> Self {
        Canvas {
            w,
            h,
            px: vec![0u32; (w * h).max(0) as usize],
        }
    }

    /// 把一个颜色按 alpha 源覆盖混合到画布上。
    ///
    /// 用整数运算（`*a/255`），避免浮点在像素循环里累积误差；
    /// 混合结果与 GDI 的 `AC_SRC_OVER` 语义一致。
    pub fn blend(&mut self, x: i32, y: i32, c: Rgb, a: i32) {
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

    /// 填充一个实心圆（带 1px 抗锯齿）。充电角标的底座用。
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

    /// 把整块缓冲铺成指定 alpha 的黑色。
    ///
    /// 分层窗口对完全透明的像素做点击穿透，不铺底的话鼠标点不中挂件、
    /// 右键菜单也弹不出来。所以哪怕什么都不画也必须留一点 alpha。
    pub fn fill_alpha_base(&mut self, alpha: u8) {
        let v = (alpha as u32) << 24;
        for p in self.px.iter_mut() {
            *p = v;
        }
    }

    /// 把一个灰度掩膜按 alpha 混合上去。
    pub fn draw(&mut self, m: &Mask, x: i32, y: i32, c: Rgb, alpha: i32) {
        for j in 0..m.h {
            for i in 0..m.w {
                let a = m.alpha[(j * m.w + i) as usize] as i32 * alpha / 255;
                self.blend(x + i, y + j, c, a);
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn blend_out_of_bounds_is_noop() {
        let mut cv = Canvas::new(4, 4);
        cv.blend(-1, 0, Rgb(255, 0, 0), 255);
        cv.blend(4, 0, Rgb(255, 0, 0), 255);
        cv.blend(0, 99, Rgb(255, 0, 0), 255);
        assert!(cv.px.iter().all(|p| *p == 0));
    }

    #[test]
    fn opaque_blend_replaces_color() {
        let mut cv = Canvas::new(2, 2);
        cv.blend(0, 0, Rgb(10, 20, 30), 255);
        let p = cv.px[0];
        assert_eq!((p >> 24) & 255, 255);
        assert_eq!((p >> 16) & 255, 10);
        assert_eq!((p >> 8) & 255, 20);
        assert_eq!(p & 255, 30);
    }

    #[test]
    fn blend_clamps_alpha_above_255() {
        let mut cv = Canvas::new(1, 1);
        cv.blend(0, 0, Rgb(255, 255, 255), 1000);
        assert_eq!((cv.px[0] >> 24) & 255, 255);
    }

    #[test]
    fn alpha_base_is_not_fully_transparent() {
        let mut cv = Canvas::new(8, 8);
        cv.fill_alpha_base(1);
        assert!(cv.px.iter().all(|p| (p >> 24) & 255 == 1));
        assert!(cv.px.iter().all(|p| p & 0x00FF_FFFF == 0));
    }

    #[test]
    fn fill_circle_stays_in_bounds_and_marks_center() {
        let mut cv = Canvas::new(16, 16);
        cv.fill_circle(8, 8, 4, Rgb(255, 255, 255), 255);
        assert!((cv.px[(8 * 16 + 8) as usize] >> 24) & 255 > 0, "圆心应被填充");
        assert_eq!(cv.px[0], 0, "角落不应被触碰");
    }
}
