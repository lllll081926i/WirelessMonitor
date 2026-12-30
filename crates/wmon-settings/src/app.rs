//! Apple macOS Sequoia 原生 GPUI 设置中心
//! （物理弹簧动效、120fps 精准防空滚平滑滚动、明暗渐变交叉溶解、自绘顶满无边框标题栏）。

use std::cell::Cell;
use std::collections::HashMap;
use std::rc::Rc;
use std::time::{Duration, Instant};

use gpui::{
    canvas, div, point, prelude::*, px, rgb, rgba, Bounds, BoxShadow, Context, FontWeight, Hsla,
    IntoElement, MouseButton, MouseDownEvent, MouseMoveEvent, Pixels, ScrollDelta,
    ScrollWheelEvent, SharedString, Window, WindowControlArea,
};
use wmon_core::config::DeviceRecord;
use wmon_core::ipc::{Command, StateSnapshot};
use wmon_core::{Anchor, Form, GaugeStyle, PerfProfile, ThemeMode};

use crate::ipc_client::IpcClient;
use crate::theme::{mix_hsla, AppleTheme};
use crate::vectors;

// ---------------------------------------------------------------------------
// 零依赖获取真实系统本地时间（用于任务栏实时预览的时钟与日期）
// ---------------------------------------------------------------------------

#[repr(C)]
struct WinSystemTime {
    year: u16,
    month: u16,
    day_of_week: u16,
    day: u16,
    hour: u16,
    minute: u16,
    second: u16,
    milliseconds: u16,
}

#[link(name = "kernel32")]
extern "system" {
    fn GetLocalTime(st: *mut WinSystemTime);
}

fn local_clock_strings() -> (String, String) {
    let mut st = WinSystemTime {
        year: 2026,
        month: 1,
        day_of_week: 0,
        day: 1,
        hour: 0,
        minute: 0,
        second: 0,
        milliseconds: 0,
    };
    unsafe { GetLocalTime(&mut st) };
    (
        format!("{:02}:{:02}", st.hour, st.minute),
        format!("{:04}/{:02}/{:02}", st.year, st.month, st.day),
    )
}

// ---------------------------------------------------------------------------
// 物理弹簧求解器与缓动原语（60Hz ~ 240Hz 帧率无关子步积分）
// ---------------------------------------------------------------------------

#[derive(Clone, Copy)]
struct Spring {
    value: f32,
    target: f32,
    vel: f32,
    stiffness: f32,
    damping: f32,
}

impl Spring {
    fn new(initial: f32, stiffness: f32, damping: f32) -> Self {
        Self {
            value: initial,
            target: initial,
            vel: 0.0,
            stiffness,
            damping,
        }
    }

    fn set_target(&mut self, target: f32) {
        self.target = target;
    }

    fn snap(&mut self, val: f32) {
        self.value = val;
        self.target = val;
        self.vel = 0.0;
    }

    fn settled(&self) -> bool {
        (self.target - self.value).abs() < 0.002 && self.vel.abs() < 0.015
    }

    fn step(&mut self, dt: f32) -> bool {
        if self.settled() {
            let changed = self.value != self.target;
            self.value = self.target;
            self.vel = 0.0;
            return changed;
        }
        // 子步拆分防止掉帧时弹簧发散
        let mut rem = dt.clamp(0.001, 0.04);
        while rem > 0.0 {
            let h = rem.min(0.008);
            let force = (self.target - self.value) * self.stiffness;
            let drag = self.vel * self.damping;
            self.vel += (force - drag) * h;
            self.value += self.vel * h;
            rem -= h;
        }
        if self.settled() {
            self.value = self.target;
            self.vel = 0.0;
        }
        true
    }
}

fn ease_out_cubic(t: f32) -> f32 {
    let t = t.clamp(0.0, 1.0);
    1.0 - (1.0 - t).powi(3)
}

fn ease_out_quint(t: f32) -> f32 {
    let t = t.clamp(0.0, 1.0);
    1.0 - (1.0 - t).powi(5)
}

fn lerp_f32(a: f32, b: f32, t: f32) -> f32 {
    a + (b - a) * t.clamp(0.0, 1.0)
}

struct Tween {
    from: f32,
    to: f32,
    started: Instant,
    dur_ms: f32,
}

impl Tween {
    fn new(from: f32, to: f32, dur_ms: f32) -> Self {
        Self {
            from,
            to,
            started: Instant::now(),
            dur_ms,
        }
    }

    fn value(&self, quint: bool) -> f32 {
        let p = (self.started.elapsed().as_secs_f32() * 1000.0 / self.dur_ms).clamp(0.0, 1.0);
        let e = if quint { ease_out_quint(p) } else { ease_out_cubic(p) };
        lerp_f32(self.from, self.to, e)
    }

    fn done(&self) -> bool {
        self.started.elapsed().as_secs_f32() * 1000.0 >= self.dur_ms
    }
}

// ---------------------------------------------------------------------------
// 视图模型
// ---------------------------------------------------------------------------

#[derive(Clone, Copy, PartialEq, Eq)]
enum Tab {
    Devices,
    Appearance,
    Performance,
    About,
}

impl Tab {
    const ALL: [Tab; 4] = [Tab::Devices, Tab::Appearance, Tab::Performance, Tab::About];

    fn index(self) -> usize {
        match self {
            Tab::Devices => 0,
            Tab::Appearance => 1,
            Tab::Performance => 2,
            Tab::About => 3,
        }
    }

    fn label(self) -> &'static str {
        match self {
            Tab::Devices => "设备",
            Tab::Appearance => "外观",
            Tab::Performance => "性能",
            Tab::About => "关于",
        }
    }

    fn icon_idx(self) -> u8 {
        self.index() as u8
    }
}

#[derive(Clone, Copy, PartialEq, Eq)]
enum DragAxis {
    HOffset,
    VOffset,
}

pub struct SettingsApp {
    ipc: IpcClient,
    snap: StateSnapshot,
    connected: bool,
    tab: Tab,
    expanded_device: Option<String>,
    expand_tween: Tween,
    ui_dark_override: Option<bool>,
    /// 明暗主题丝滑交叉溶解弹簧（0.0 = 浅色，1.0 = 深色）。
    theme_spring: Spring,
    /// 侧边栏高亮胶囊纵向滑行弹簧（0.0 ~ 3.0）。
    nav_spring: Spring,
    /// 所有分段选择器的滑动胶囊弹簧（按 prefix 索引）。
    seg_springs: HashMap<&'static str, Spring>,
    /// 水平/垂直偏移滑块平滑弹簧（点击轨道/微调/重置丝滑滑行，拖拽时 1:1 跟手）。
    h_slider_spring: Spring,
    v_slider_spring: Spring,
    /// 刷新按钮矢量图标平滑旋转弹簧（弧度）。
    refresh_spin: Spring,
    page_enter: Tween,
    toggles: HashMap<String, Tween>,
    pct_tweens: HashMap<String, Tween>,
    scanning_until: Option<Instant>,
    pulse_origin: Instant,
    last_anim_tick: Option<Instant>,
    /// 交互式滑块轨道屏幕边界（用于实时点击与拖拽）。
    h_track_bounds: Rc<Cell<Bounds<Pixels>>>,
    v_track_bounds: Rc<Cell<Bounds<Pixels>>>,
    dragging: Option<DragAxis>,
    /// 120fps 精准平滑滚动引擎（内容未超出时严格锁死 0 滚动，绝不产生空滚）。
    scroll_y: f32,
    scroll_target_y: f32,
    scroll_bar_until: Option<Instant>,
    viewport_h: Rc<Cell<f32>>,
    content_h: Rc<Cell<f32>>,
    anim_loop_running: bool,
    /// 自绘标题栏关闭键悬停状态（切换白色叉号 + Windows 原生红底）。
    close_hovered: bool,
}

impl SettingsApp {
    pub fn new(cx: &mut Context<Self>) -> Self {
        let ipc = IpcClient::connect();
        let snap = IpcClient::offline_fallback_snapshot();
        let connected = ipc.is_connected();

        let mut pct_tweens = HashMap::new();
        for d in &snap.devices {
            if let Some(p) = d.percent {
                pct_tweens.insert(d.key.clone(), Tween::new(0.0, p as f32, 460.0));
            }
        }

        let init_dark = if snap.effective_light { 0.0 } else { 1.0 };
        let init_h = snap.cfg.h_offset as f32;
        let init_v = snap.cfg.v_offset as f32;

        // 低频 IPC 状态同步循环（平时零重绘，仅在数据变化时唤醒 UI 与动画泵）
        cx.spawn(async move |this, cx| loop {
            cx.background_executor().timer(Duration::from_millis(95)).await;
            let ok = this.update(cx, |view, cx| {
                let mut need_redraw = false;
                let conn = view.ipc.is_connected();
                if view.connected != conn {
                    view.connected = conn;
                    need_redraw = true;
                }
                if let Some(new_snap) = view.ipc.drain_latest() {
                    if view.snap != new_snap {
                        view.sync_pct_tweens(&new_snap);
                        let h_changed = new_snap.cfg.h_offset != view.snap.cfg.h_offset;
                        let v_changed = new_snap.cfg.v_offset != view.snap.cfg.v_offset;
                        view.snap = new_snap;
                        if view.dragging != Some(DragAxis::HOffset) && h_changed {
                            view.h_slider_spring.set_target(view.snap.cfg.h_offset as f32);
                        }
                        if view.dragging != Some(DragAxis::VOffset) && v_changed {
                            view.v_slider_spring.set_target(view.snap.cfg.v_offset as f32);
                        }
                        view.sync_theme_target();
                        view.scanning_until = None;
                        need_redraw = true;
                    }
                }
                if let Some(until) = view.scanning_until {
                    if Instant::now() >= until {
                        view.scanning_until = None;
                        need_redraw = true;
                    }
                }
                if view.has_active_animation() {
                    view.ensure_anim_loop(cx);
                }
                if need_redraw {
                    cx.notify();
                }
            });
            if ok.is_err() {
                break;
            }
        })
        .detach();

        let mut this = Self {
            ipc,
            snap,
            connected,
            tab: Tab::Devices,
            expanded_device: None,
            expand_tween: Tween::new(1.0, 1.0, 1.0),
            ui_dark_override: None,
            theme_spring: Spring::new(init_dark, 220.0, 26.0),
            nav_spring: Spring::new(0.0, 420.0, 34.0),
            seg_springs: HashMap::new(),
            h_slider_spring: Spring::new(init_h, 480.0, 36.0),
            v_slider_spring: Spring::new(init_v, 480.0, 36.0),
            refresh_spin: Spring::new(0.0, 160.0, 22.0),
            page_enter: Tween::new(0.0, 1.0, 240.0),
            toggles: HashMap::new(),
            pct_tweens,
            scanning_until: None,
            pulse_origin: Instant::now(),
            last_anim_tick: None,
            h_track_bounds: Rc::new(Cell::new(Bounds::default())),
            v_track_bounds: Rc::new(Cell::new(Bounds::default())),
            dragging: None,
            scroll_y: 0.0,
            scroll_target_y: 0.0,
            scroll_bar_until: None,
            viewport_h: Rc::new(Cell::new(0.0)),
            content_h: Rc::new(Cell::new(0.0)),
            anim_loop_running: false,
            close_hovered: false,
        };
        this.ensure_anim_loop(cx);
        this
    }

    fn target_dark(&self) -> bool {
        self.ui_dark_override.unwrap_or(!self.snap.effective_light)
    }

    fn sync_theme_target(&mut self) {
        self.theme_spring
            .set_target(if self.target_dark() { 1.0 } else { 0.0 });
    }

    /// 0ms 零延迟启动的 120fps（8ms）按需物理弹簧与平滑滚动泵，静止后自动退出 0% 占用。
    fn ensure_anim_loop(&mut self, cx: &mut Context<Self>) {
        if self.anim_loop_running {
            return;
        }
        self.anim_loop_running = true;
        self.last_anim_tick = Some(Instant::now());
        cx.spawn(async move |this, cx| loop {
            cx.background_executor().timer(Duration::from_millis(8)).await;
            let keep_going = this
                .update(cx, |view, cx| {
                    let now = Instant::now();
                    let dt = view
                        .last_anim_tick
                        .map(|t| now.duration_since(t).as_secs_f32())
                        .unwrap_or(0.008)
                        .clamp(0.001, 0.04);
                    view.last_anim_tick = Some(now);

                    let mut moved = view.step_smooth_scroll(dt);
                    moved |= view.theme_spring.step(dt);
                    moved |= view.nav_spring.step(dt);
                    moved |= view.h_slider_spring.step(dt);
                    moved |= view.v_slider_spring.step(dt);
                    if view.scanning_until.is_some() {
                        view.refresh_spin.target += dt * std::f32::consts::TAU * 1.15;
                    }
                    moved |= view.refresh_spin.step(dt);
                    for sp in view.seg_springs.values_mut() {
                        moved |= sp.step(dt);
                    }
                    view.prune_finished_tweens();
                    if let Some(until) = view.scroll_bar_until {
                        if now >= until {
                            view.scroll_bar_until = None;
                            moved = true;
                        }
                    }
                    let active = view.has_active_animation();
                    if moved || active {
                        cx.notify();
                    }
                    if !active {
                        view.anim_loop_running = false;
                        view.last_anim_tick = None;
                    }
                    active
                })
                .unwrap_or(false);
            if !keep_going {
                break;
            }
        })
        .detach();
    }

    fn max_scroll(&self) -> f32 {
        let vp = self.viewport_h.get();
        let ct = self.content_h.get();
        if vp <= 1.0 || ct <= 1.0 {
            return 0.0;
        }
        // 内容容器上下留白 2 + 16 = 18px；若整页自然高度 <= 视口高度则严格返回 0
        let total = ct + 18.0;
        let overflow = total - vp;
        if overflow <= 1.5 { 0.0 } else { overflow }
    }

    fn step_smooth_scroll(&mut self, dt: f32) -> bool {
        let max_s = self.max_scroll();
        if max_s <= 0.0 {
            let changed = self.scroll_y != 0.0 || self.scroll_target_y != 0.0;
            self.scroll_y = 0.0;
            self.scroll_target_y = 0.0;
            return changed;
        }
        self.scroll_target_y = self.scroll_target_y.clamp(0.0, max_s);
        let diff = self.scroll_target_y - self.scroll_y;
        if diff.abs() < 0.35 {
            let changed = self.scroll_y != self.scroll_target_y;
            self.scroll_y = self.scroll_target_y;
            return changed;
        }
        let alpha = 1.0 - (-dt * 20.0).exp();
        self.scroll_y = (self.scroll_y + diff * alpha).clamp(0.0, max_s);
        true
    }

    fn on_wheel(&mut self, ev: &ScrollWheelEvent, cx: &mut Context<Self>) {
        let max_s = self.max_scroll();
        if max_s <= 0.0 {
            return;
        }
        let step = match ev.delta {
            ScrollDelta::Lines(p) => -p.y * 34.0,
            ScrollDelta::Pixels(p) => -f32::from(p.y),
        };
        if step.abs() < 0.01 {
            return;
        }
        let next_target = (self.scroll_target_y + step).clamp(0.0, max_s);
        if (next_target - self.scroll_target_y).abs() < 0.01
            && (self.scroll_y - next_target).abs() < 0.35
        {
            return;
        }
        self.scroll_target_y = next_target;
        if matches!(ev.delta, ScrollDelta::Pixels(_)) {
            self.scroll_y = (self.scroll_y + (next_target - self.scroll_y) * 0.55).clamp(0.0, max_s);
        }
        self.scroll_bar_until = Some(Instant::now() + Duration::from_millis(750));
        self.ensure_anim_loop(cx);
        cx.notify();
    }

    fn has_active_animation(&self) -> bool {
        let live_pulse = self.snap.devices.iter().any(|d| d.online && d.charging)
            || self.scanning_until.is_some();
        let scrolling = (self.scroll_target_y - self.scroll_y).abs() >= 0.35
            || self.scroll_bar_until.is_some();
        let springs_busy = !self.theme_spring.settled()
            || !self.nav_spring.settled()
            || !self.h_slider_spring.settled()
            || !self.v_slider_spring.settled()
            || !self.refresh_spin.settled()
            || self.seg_springs.values().any(|s| !s.settled());
        live_pulse
            || scrolling
            || springs_busy
            || !self.page_enter.done()
            || !self.expand_tween.done()
            || self.toggles.values().any(|t| !t.done())
            || self.pct_tweens.values().any(|t| !t.done())
    }

    fn prune_finished_tweens(&mut self) {
        self.toggles.retain(|_, t| !t.done());
        self.pct_tweens.retain(|_, t| !t.done());
    }

    fn sync_pct_tweens(&mut self, next: &StateSnapshot) {
        for d in &next.devices {
            if let Some(new_p) = d.percent {
                let old_p = self
                    .snap
                    .devices
                    .iter()
                    .find(|x| x.key == d.key)
                    .and_then(|x| x.percent)
                    .map(|p| p as f32)
                    .unwrap_or(0.0);
                if (old_p - new_p as f32).abs() > 0.5 {
                    self.pct_tweens
                        .insert(d.key.clone(), Tween::new(old_p, new_p as f32, 420.0));
                }
            }
        }
    }

    fn animated_pct(&self, d: &DeviceRecord) -> Option<u8> {
        if let Some(tw) = self.pct_tweens.get(&d.key) {
            return Some(tw.value(true).round().clamp(0.0, 100.0) as u8);
        }
        d.percent
    }

    fn toggle_progress(&self, id: &str, on: bool) -> f32 {
        if let Some(tw) = self.toggles.get(id) {
            tw.value(false)
        } else if on {
            1.0
        } else {
            0.0
        }
    }

    fn animate_toggle(&mut self, id: &str, from_on: bool, to_on: bool, cx: &mut Context<Self>) {
        let cur = self.toggle_progress(id, from_on);
        self.toggles
            .insert(id.to_string(), Tween::new(cur, if to_on { 1.0 } else { 0.0 }, 200.0));
        self.ensure_anim_loop(cx);
    }

    fn seg_position(&self, key: &'static str, active_idx: usize) -> f32 {
        self.seg_springs
            .get(key)
            .map(|s| s.value)
            .unwrap_or(active_idx as f32)
    }

    fn animate_segment(&mut self, key: &'static str, from_idx: usize, to_idx: usize, cx: &mut Context<Self>) {
        let sp = self
            .seg_springs
            .entry(key)
            .or_insert_with(|| Spring::new(from_idx as f32, 520.0, 36.0));
        sp.set_target(to_idx as f32);
        self.ensure_anim_loop(cx);
    }

    fn pulse_factor(&self) -> f32 {
        let s = self.pulse_origin.elapsed().as_secs_f32();
        (s * std::f32::consts::TAU / 1.8).sin() * 0.5 + 0.5
    }

    fn theme(&self) -> AppleTheme {
        AppleTheme::blended(self.theme_spring.value)
    }

    fn switch_tab(&mut self, tab: Tab, cx: &mut Context<Self>) {
        if self.tab != tab {
            self.tab = tab;
            self.nav_spring.set_target(tab.index() as f32);
            self.scroll_y = 0.0;
            self.scroll_target_y = 0.0;
            self.scroll_bar_until = None;
            self.content_h.set(0.0);
            self.page_enter = Tween::new(0.0, 1.0, 230.0);
            self.ensure_anim_loop(cx);
            cx.notify();
        }
    }

    fn dispatch(&mut self, cmd: Command, cx: &mut Context<Self>) {
        match &cmd {
            Command::SetAnchor(a) => self.snap.cfg.anchor = *a,
            Command::SetOffset(h, v) => {
                let hc = (*h).clamp(-100, 100);
                let vc = (*v).clamp(-16, 16);
                self.snap.cfg.h_offset = hc;
                self.snap.cfg.v_offset = vc;
                if self.dragging == Some(DragAxis::HOffset) {
                    self.h_slider_spring.snap(hc as f32);
                } else {
                    self.h_slider_spring.set_target(hc as f32);
                    self.ensure_anim_loop(cx);
                }
                if self.dragging == Some(DragAxis::VOffset) {
                    self.v_slider_spring.snap(vc as f32);
                } else {
                    self.v_slider_spring.set_target(vc as f32);
                    self.ensure_anim_loop(cx);
                }
            }
            Command::SetGauge(g) => self.snap.cfg.gauge = *g,
            Command::SetMaxShown(n) => self.snap.cfg.max_shown = *n,
            Command::SetTheme(t) => {
                self.snap.cfg.theme_mode = *t;
                match t {
                    ThemeMode::Light => self.snap.effective_light = true,
                    ThemeMode::Dark => self.snap.effective_light = false,
                    ThemeMode::Auto => {}
                }
                self.sync_theme_target();
                self.ensure_anim_loop(cx);
            }
            Command::SetPerf(p) => {
                self.snap.cfg.perf_profile = *p;
                if !(self.snap.cfg.auto_eco_battery && self.snap.on_battery) {
                    self.snap.effective_perf = *p;
                }
            }
            Command::SetAutoEco(b) => {
                self.snap.cfg.auto_eco_battery = *b;
                self.snap.effective_perf = if *b && self.snap.on_battery {
                    PerfProfile::Eco
                } else {
                    self.snap.cfg.perf_profile
                };
            }
            Command::SetInterval(m) => self.snap.cfg.interval_minutes = *m,
            Command::SetLowThreshold(t) => self.snap.cfg.low_threshold = *t,
            Command::SetShowPercentCharging(b) => self.snap.cfg.show_percent_charging = *b,
            Command::SetLowNotify(b) => self.snap.cfg.low_notify = *b,
            Command::SetAutostart(b) => self.snap.autostart = *b,
            Command::ToggleDevice { key, shown } => {
                if let Some(d) = self.snap.devices.iter_mut().find(|d| d.key == *key) {
                    d.shown = *shown;
                }
            }
            Command::SetDeviceIcon { key, icon } => {
                if let Some(d) = self.snap.devices.iter_mut().find(|d| d.key == *key) {
                    d.icon = *icon;
                }
            }
            Command::ForgetDevice { key } => {
                self.snap.devices.retain(|d| d.key != *key);
                if self.expanded_device.as_deref() == Some(key.as_str()) {
                    self.expanded_device = None;
                }
            }
            Command::PollNow => {
                self.scanning_until = Some(Instant::now() + Duration::from_millis(950));
                self.refresh_spin.target += std::f32::consts::TAU;
                self.ensure_anim_loop(cx);
            }
            Command::QuitDaemon => {}
        }
        self.ipc.send(cmd);
        cx.notify();
    }

    fn apply_slider_x(&mut self, axis: DragAxis, mouse_x: Pixels, cx: &mut Context<Self>) {
        let (bounds, min, max) = match axis {
            DragAxis::HOffset => (self.h_track_bounds.get(), -100, 100),
            DragAxis::VOffset => (self.v_track_bounds.get(), -16, 16),
        };
        let w: f32 = bounds.size.width.into();
        if w <= 1.0 {
            return;
        }
        let ox: f32 = bounds.origin.x.into();
        let mx: f32 = mouse_x.into();
        let frac = ((mx - ox) / w).clamp(0.0, 1.0);
        let val = (min as f32 + frac * (max - min) as f32).round() as i32;
        match axis {
            DragAxis::HOffset if val != self.snap.cfg.h_offset => {
                self.dispatch(Command::SetOffset(val, self.snap.cfg.v_offset), cx);
            }
            DragAxis::VOffset if val != self.snap.cfg.v_offset => {
                self.dispatch(Command::SetOffset(self.snap.cfg.h_offset, val), cx);
            }
            _ => {}
        }
    }

    // -----------------------------------------------------------------------
    // 统一极简 Apple HIG + 物理微交互组件
    // -----------------------------------------------------------------------

    /// 双层质感投影（贴底接触阴影 + 柔和漫反射环境光）
    fn card_shadow(t: AppleTheme) -> Vec<BoxShadow> {
        let contact = mix_hsla(rgba(0x0F172A0B).into(), rgba(0x00000038).into(), t.dark_blend);
        let ambient = mix_hsla(rgba(0x0F172A12).into(), rgba(0x00000055).into(), t.dark_blend);
        vec![
            BoxShadow {
                color: contact,
                offset: point(px(0.0), px(1.0)),
                blur_radius: px(2.0),
                spread_radius: px(0.0),
            },
            BoxShadow {
                color: ambient,
                offset: point(px(0.0), px(5.0)),
                blur_radius: px(16.0),
                spread_radius: px(-2.0),
            },
        ]
    }

    fn thumb_shadow() -> Vec<BoxShadow> {
        vec![
            BoxShadow {
                color: rgba(0x00000022).into(),
                offset: point(px(0.0), px(1.0)),
                blur_radius: px(2.0),
                spread_radius: px(0.0),
            },
            BoxShadow {
                color: rgba(0x0000001C).into(),
                offset: point(px(0.0), px(2.0)),
                blur_radius: px(5.0),
                spread_radius: px(0.0),
            },
        ]
    }

    fn card(&self, t: AppleTheme) -> gpui::Div {
        div()
            .w_full()
            .rounded(px(14.0))
            .bg(t.card_bg)
            .border_1()
            .border_color(t.card_border)
            .shadow(Self::card_shadow(t))
    }

    fn divider(&self, t: AppleTheme) -> impl IntoElement {
        div().w_full().h(px(1.0)).bg(t.divider)
    }

    fn page_title(&self, title: &str, t: AppleTheme) -> impl IntoElement {
        div()
            .text_size(px(22.0))
            .font_weight(FontWeight::BOLD)
            .text_color(t.text_primary)
            .child(title.to_string())
    }

    fn group_label(&self, text: &str, t: AppleTheme) -> impl IntoElement {
        div()
            .px(px(4.0))
            .pt(px(2.0))
            .text_size(px(11.5))
            .font_weight(FontWeight::SEMIBOLD)
            .text_color(t.text_secondary)
            .child(text.to_string())
    }

    /// iOS / macOS 质感胶囊开关：带轨迹平滑滑行 + 中途微微拉长形变手感
    fn render_toggle_body(&self, id: String, on: bool, t: AppleTheme) -> gpui::Stateful<gpui::Div> {
        let p = self.toggle_progress(&id, on);
        let track_col = mix_hsla(t.toggle_off, rgb(0x30D158).into(), p);
        // 中途形变拉伸（20px -> 23px -> 20px），模拟原生 Apple 开关弹性手感
        let stretch = (p * std::f32::consts::PI).sin() * 3.0;
        let thumb_w = 20.0 + stretch;
        let thumb_ml = (p * (38.0 - thumb_w)).clamp(0.0, 18.0);
        div()
            .id(SharedString::from(id))
            .w(px(42.0))
            .h(px(24.0))
            .rounded(px(12.0))
            .bg(track_col)
            .p(px(2.0))
            .flex()
            .items_center()
            .cursor_pointer()
            .child(
                div()
                    .ml(px(thumb_ml))
                    .w(px(thumb_w))
                    .h(px(20.0))
                    .rounded(px(10.0))
                    .bg(rgb(0xFFFFFF))
                    .shadow(Self::thumb_shadow()),
            )
    }

    fn pill_toggle(
        &self,
        id: &'static str,
        on: bool,
        t: AppleTheme,
        on_click: impl Fn(&mut Self, &mut Window, &mut Context<Self>) + 'static,
        cx: &mut Context<Self>,
    ) -> impl IntoElement {
        self.render_toggle_body(id.to_string(), on, t)
            .on_click(cx.listener(move |this, _, w, cx| {
                this.animate_toggle(id, on, !on, cx);
                on_click(this, w, cx);
            }))
    }

    fn dynamic_pill_toggle(
        &self,
        id: String,
        on: bool,
        t: AppleTheme,
        on_click: impl Fn(&mut Self, &mut Window, &mut Context<Self>) + 'static,
        cx: &mut Context<Self>,
    ) -> impl IntoElement {
        let id_anim = id.clone();
        self.render_toggle_body(id, on, t)
            .on_click(cx.listener(move |this, _, w, cx| {
                this.animate_toggle(&id_anim, on, !on, cx);
                on_click(this, w, cx);
            }))
    }

    fn setting_row(&self, title: &str, right: impl IntoElement, t: AppleTheme) -> impl IntoElement {
        div()
            .w_full()
            .px(px(16.0))
            .py(px(10.5))
            .flex()
            .items_center()
            .justify_between()
            .gap(px(16.0))
            .child(
                div()
                    .text_size(px(13.5))
                    .font_weight(FontWeight::MEDIUM)
                    .text_color(t.text_primary)
                    .child(title.to_string()),
            )
            .child(right)
    }

    /// Apple 滑动胶囊分段控件：等宽布局 + 物理弹簧实时滑行的高亮悬浮胶囊。
    #[allow(clippy::too_many_arguments)]
    fn segmented<T: Copy + PartialEq + 'static>(
        &self,
        prefix: &'static str,
        cell_w: f32,
        options: &[(T, &'static str)],
        current: T,
        t: AppleTheme,
        on_select: impl Fn(&mut Self, T, &mut Context<Self>) + Copy + 'static,
        cx: &mut Context<Self>,
    ) -> impl IntoElement {
        let count = options.len().max(1);
        let active_idx = options
            .iter()
            .position(|(v, _)| *v == current)
            .unwrap_or(0);
        let slide_idx = self.seg_position(prefix, active_idx).clamp(0.0, (count - 1) as f32);
        let total_w = cell_w * count as f32;

        let mut cells = div().relative().w(px(total_w)).h(px(26.0)).flex().items_center();

        // 底层绝对定位的物理滑行高亮胶囊
        cells = cells.child(
            div()
                .absolute()
                .top_0()
                .bottom_0()
                .left(px(slide_idx * cell_w))
                .w(px(cell_w))
                .rounded(px(6.5))
                .bg(t.segment_active)
                .border_1()
                .border_color(t.card_border)
                .shadow(Self::thumb_shadow()),
        );

        for (idx, (val, label)) in options.iter().enumerate() {
            let val = *val;
            let active = idx == active_idx;
            let dist = (slide_idx - idx as f32).abs().clamp(0.0, 1.0);
            let txt_col = mix_hsla(t.text_primary, t.text_secondary, dist);
            cells = cells.child(
                div()
                    .id(SharedString::from(format!("{prefix}-{idx}")))
                    .w(px(cell_w))
                    .h_full()
                    .rounded(px(6.5))
                    .flex()
                    .items_center()
                    .justify_center()
                    .text_size(px(12.0))
                    .font_weight(if active { FontWeight::SEMIBOLD } else { FontWeight::MEDIUM })
                    .text_color(txt_col)
                    .when(!active, |el| el.hover(move |s| s.text_color(t.text_primary)))
                    .cursor_pointer()
                    .on_click(cx.listener(move |this, _, _, cx| {
                        this.animate_segment(prefix, active_idx, idx, cx);
                        on_select(this, val, cx);
                    }))
                    .child(*label),
            );
        }

        div()
            .w(px(total_w + 6.0))
            .p(px(3.0))
            .rounded(px(9.5))
            .bg(t.segment_bg)
            .child(cells)
    }

    fn progress_bar(&self, frac: f32, fill: Hsla, height: f32, t: AppleTheme) -> impl IntoElement {
        let pct = (frac.clamp(0.0, 1.0) * 100.0).max(if frac > 0.0 { 4.0 } else { 0.0 });
        div()
            .w_full()
            .h(px(height))
            .rounded(px(height * 0.5))
            .bg(t.bar_track)
            .overflow_hidden()
            .child(
                div()
                    .h_full()
                    .w(gpui::relative(pct / 100.0))
                    .rounded(px(height * 0.5))
                    .bg(fill),
            )
    }

    /// 真实可点击 + 全窗口防脱手拖拽的 Apple 物理弹簧滑块（拖拽时亮起柔和蓝色光环 + 数值高亮）。
    #[allow(clippy::too_many_arguments)]
    fn interactive_slider(
        &self,
        prefix: &'static str,
        axis: DragAxis,
        value: i32,
        min: i32,
        max: i32,
        default_val: i32,
        t: AppleTheme,
        on_step: impl Fn(&mut Self, i32, &mut Context<Self>) + Copy + 'static,
        cx: &mut Context<Self>,
    ) -> impl IntoElement {
        const RAIL_W: f32 = 158.0;
        const THUMB: f32 = 16.0;
        let is_dragging = self.dragging == Some(axis);
        let anim_val = match axis {
            DragAxis::HOffset => self.h_slider_spring.value,
            DragAxis::VOffset => self.v_slider_spring.value,
        };
        let frac = ((anim_val - min as f32) / (max - min).max(1) as f32).clamp(0.0, 1.0);
        let fill_w = (frac * RAIL_W).max(0.0);
        let thumb_x = (frac * (RAIL_W - THUMB)).clamp(0.0, RAIL_W - THUMB);
        let bounds_cell = match axis {
            DragAxis::HOffset => Rc::clone(&self.h_track_bounds),
            DragAxis::VOffset => Rc::clone(&self.v_track_bounds),
        };

        let small_btn = |id: String, label: &'static str, target: i32| {
            div()
                .id(SharedString::from(id))
                .size(px(24.0))
                .rounded(px(7.0))
                .bg(t.chip_bg)
                .border_1()
                .border_color(rgba(0x00000000))
                .text_size(px(13.0))
                .font_weight(FontWeight::SEMIBOLD)
                .text_color(t.text_primary)
                .flex()
                .items_center()
                .justify_center()
                .cursor_pointer()
                .hover(move |s| s.bg(t.hover_bg).border_color(t.card_hover_border))
                .on_click(cx.listener(move |this, _, _, cx| {
                    on_step(this, target.clamp(min, max), cx);
                }))
                .child(label)
        };

        div()
            .flex()
            .items_center()
            .gap(px(8.0))
            .child(small_btn(format!("{prefix}-dec"), "−", value - 1))
            .child(
                div()
                    .id(SharedString::from(format!("{prefix}-rail")))
                    .relative()
                    .w(px(RAIL_W))
                    .h(px(26.0))
                    .flex()
                    .items_center()
                    .cursor_pointer()
                    .on_mouse_down(
                        MouseButton::Left,
                        cx.listener(move |this, ev: &MouseDownEvent, _, cx| {
                            this.dragging = Some(axis);
                            this.apply_slider_x(axis, ev.position.x, cx);
                            cx.notify();
                        }),
                    )
                    .child(
                        canvas(
                            move |bounds, _, _| {
                                bounds_cell.set(bounds);
                            },
                            |_, _, _, _| {},
                        )
                        .absolute()
                        .inset_0(),
                    )
                    // 轨道底槽
                    .child(
                        div()
                            .w(px(RAIL_W))
                            .h(px(5.0))
                            .rounded(px(2.5))
                            .bg(t.bar_track)
                            .overflow_hidden()
                            .child(
                                div()
                                    .h_full()
                                    .w(px(fill_w))
                                    .rounded(px(2.5))
                                    .bg(t.accent),
                            ),
                    )
                    // 拖拽激活时的柔和蓝色聚焦光晕
                    .when(is_dragging, |el| {
                        el.child(
                            div()
                                .absolute()
                                .left(px(thumb_x - 5.0))
                                .top(px(0.0))
                                .size(px(THUMB + 10.0))
                                .rounded(px((THUMB + 10.0) * 0.5))
                                .bg(t.accent_glow),
                        )
                    })
                    // 圆形白色带阴影滑块钮
                    .child(
                        div()
                            .absolute()
                            .left(px(thumb_x))
                            .top(px(5.0))
                            .size(px(THUMB))
                            .rounded(px(THUMB * 0.5))
                            .bg(rgb(0xFFFFFF))
                            .border_1()
                            .border_color(if is_dragging {
                                t.accent
                            } else if t.dark {
                                rgba(0x00000030).into()
                            } else {
                                rgba(0x00000018).into()
                            })
                            .shadow(Self::thumb_shadow()),
                    ),
            )
            .child(small_btn(format!("{prefix}-inc"), "+", value + 1))
            .child(
                div()
                    .w(px(38.0))
                    .text_size(px(12.0))
                    .font_weight(FontWeight::SEMIBOLD)
                    .text_color(if is_dragging { t.accent } else { t.text_secondary })
                    .flex()
                    .justify_end()
                    .child(format!("{value:+}")),
            )
            // 固定宽度重置槽，防止拖过默认值时轨道跳动
            .child(
                div()
                    .w(px(38.0))
                    .flex()
                    .justify_end()
                    .when(value != default_val, |el| {
                        el.child(
                            div()
                                .id(SharedString::from(format!("{prefix}-rst")))
                                .px(px(7.0))
                                .py(px(3.5))
                                .rounded(px(6.0))
                                .bg(t.accent_soft)
                                .text_size(px(11.0))
                                .font_weight(FontWeight::MEDIUM)
                                .text_color(t.accent)
                                .cursor_pointer()
                                .hover(move |s| s.bg(t.accent_glow))
                                .on_click(cx.listener(move |this, _, _, cx| {
                                    on_step(this, default_val, cx)
                                }))
                                .child("重置"),
                        )
                    }),
            )
    }

    // -----------------------------------------------------------------------
    // 自绘无边框标题栏（右上角三键完整顶满顶部与右边缘，0 空隙符合 Fitts 定律）
    // -----------------------------------------------------------------------

    fn render_titlebar(
        &self,
        window: &Window,
        t: AppleTheme,
        cx: &mut Context<Self>,
    ) -> impl IntoElement {
        let maximized = window.is_maximized();
        let cap_hover = mix_hsla(rgba(0x0000000E).into(), rgba(0xFFFFFF18).into(), t.dark_blend);
        let close_icon_col: Hsla = if self.close_hovered {
            rgb(0xFFFFFF).into()
        } else {
            t.text_primary
        };

        div()
            .w_full()
            .h(px(36.0))
            .flex_none()
            .flex()
            // 左侧可拖拽空白标题区（窗口化时顶部保留 4px 系统原生拉伸边）
            .child(
                div()
                    .flex_1()
                    .h_full()
                    .when(!maximized, |el| el.pt(px(4.0)))
                    .child(
                        div()
                            .size_full()
                            .window_control_area(WindowControlArea::Drag),
                    ),
            )
            // 右上角 3 枚窗口控制键：完整顶满 top=0 与 right=0，零外边距、零间隙
            .child(
                div()
                    .h_full()
                    .flex()
                    .child(
                        div()
                            .id("win-min")
                            .w(px(46.0))
                            .h_full()
                            .window_control_area(WindowControlArea::Min)
                            .flex()
                            .items_center()
                            .justify_center()
                            .hover(move |s| s.bg(cap_hover))
                            .child(vectors::window_caption_icon(0, t.text_primary)),
                    )
                    .child(
                        div()
                            .id("win-max")
                            .w(px(46.0))
                            .h_full()
                            .window_control_area(WindowControlArea::Max)
                            .flex()
                            .items_center()
                            .justify_center()
                            .hover(move |s| s.bg(cap_hover))
                            .child(vectors::window_caption_icon(
                                if maximized { 2 } else { 1 },
                                t.text_primary,
                            )),
                    )
                    .child(
                        div()
                            .id("win-close")
                            .w(px(46.0))
                            .h_full()
                            .window_control_area(WindowControlArea::Close)
                            .flex()
                            .items_center()
                            .justify_center()
                            .hover(|s| s.bg(rgb(0xE81123)))
                            .on_hover(cx.listener(|this, hovered: &bool, _, cx| {
                                if this.close_hovered != *hovered {
                                    this.close_hovered = *hovered;
                                    cx.notify();
                                }
                            }))
                            .child(vectors::window_caption_icon(3, close_icon_col)),
                    ),
            )
    }

    // -----------------------------------------------------------------------
    // 侧边栏（物理弹簧滑行指示胶囊 + 唯一品牌标头 + 可旋转纯图标刷新/日月按钮）
    // -----------------------------------------------------------------------

    fn render_sidebar(
        &self,
        window: &Window,
        t: AppleTheme,
        cx: &mut Context<Self>,
    ) -> impl IntoElement {
        const NAV_ROW_H: f32 = 38.0;
        const NAV_GAP: f32 = 4.0;
        const NAV_STRIDE: f32 = NAV_ROW_H + NAV_GAP;

        let maximized = window.is_maximized();
        let online_count = self.snap.devices.iter().filter(|d| d.online).count();
        let target_dark = self.target_dark();
        let scanning = self.scanning_until.is_some();
        let nav_pos = self.nav_spring.value.clamp(0.0, 3.0);

        let mut nav = div()
            .relative()
            .mx(px(12.0))
            .flex()
            .flex_col()
            .gap(px(NAV_GAP))
            // 物理弹簧滑行的磨砂选中高亮底板 + 左侧发光竖条
            .child(
                div()
                    .absolute()
                    .left_0()
                    .right_0()
                    .top(px(nav_pos * NAV_STRIDE))
                    .h(px(NAV_ROW_H))
                    .rounded(px(9.5))
                    .bg(t.nav_active_bg)
                    .border_1()
                    .border_color(t.nav_active_border)
                    .flex()
                    .items_center()
                    .child(
                        div()
                            .ml(px(3.0))
                            .w(px(3.0))
                            .h(px(16.0))
                            .rounded(px(1.5))
                            .bg(t.accent),
                    ),
            );

        for tab in Tab::ALL {
            let active = self.tab == tab;
            let dist = (nav_pos - tab.index() as f32).abs().clamp(0.0, 1.0);
            let icon_col = mix_hsla(t.accent, t.text_secondary, dist);
            let text_col = mix_hsla(t.accent, t.text_primary, dist);

            nav = nav.child(
                div()
                    .id(SharedString::from(format!("nav-{}", tab.icon_idx())))
                    .h(px(NAV_ROW_H))
                    .pl(px(14.0))
                    .pr(px(11.0))
                    .rounded(px(9.5))
                    .flex()
                    .items_center()
                    .justify_between()
                    .cursor_pointer()
                    .when(!active, |el| el.hover(move |s| s.bg(t.hover_bg)))
                    .on_click(cx.listener(move |this, _, _, cx| this.switch_tab(tab, cx)))
                    .child(
                        div()
                            .flex()
                            .items_center()
                            .gap(px(10.0))
                            .child(vectors::nav_icon(tab.icon_idx(), 16.0, icon_col))
                            .child(
                                div()
                                    .text_size(px(13.5))
                                    .font_weight(if active {
                                        FontWeight::SEMIBOLD
                                    } else {
                                        FontWeight::MEDIUM
                                    })
                                    .text_color(text_col)
                                    .child(tab.label()),
                            ),
                    )
                    .when(tab == Tab::Devices && online_count > 0, |el| {
                        el.child(
                            div()
                                .px(px(7.0))
                                .py(px(1.5))
                                .rounded(px(10.0))
                                .bg(mix_hsla(t.accent, t.chip_bg, dist))
                                .text_size(px(10.5))
                                .font_weight(FontWeight::SEMIBOLD)
                                .text_color(mix_hsla(rgb(0xFFFFFF).into(), t.text_secondary, dist))
                                .child(online_count.to_string()),
                        )
                    }),
            );
        }

        div()
            .w(px(210.0))
            .h_full()
            .bg(t.sidebar_bg)
            .border_r_1()
            .border_color(t.sidebar_border)
            .flex()
            .flex_col()
            .justify_between()
            .pb(px(16.0))
            .child(
                div()
                    .flex()
                    .flex_col()
                    .gap(px(16.0))
                    // 顶部唯一品牌标头（支持按住拖拽窗口，窗口化时保留顶部 4px 原生拉伸边）
                    .child(
                        div()
                            .when(!maximized, |el| el.pt(px(4.0)))
                            .child(
                                div()
                                    .window_control_area(WindowControlArea::Drag)
                                    .px(px(16.0))
                                    .pt(px(14.0))
                                    .pb(px(14.0))
                                    .border_b_1()
                                    .border_color(t.sidebar_border)
                                    .flex()
                                    .items_center()
                                    .gap(px(10.0))
                                    .child(vectors::brand_logo(30.0))
                                    .child(
                                        div()
                                            .text_size(px(14.5))
                                            .font_weight(FontWeight::BOLD)
                                            .text_color(t.text_primary)
                                            .child("Wireless Monitor"),
                                    ),
                            ),
                    )
                    .child(nav),
            )
            // 底部两枚极简纯图标按钮（可旋转刷新 + 日月交叉溶解明暗切换）
            .child(
                div()
                    .px(px(14.0))
                    .flex()
                    .items_center()
                    .gap(px(8.0))
                    .child(
                        div()
                            .id("btn-sidebar-refresh")
                            .flex_1()
                            .h(px(36.0))
                            .rounded(px(9.5))
                            .bg(if scanning { t.green_soft } else { t.card_bg })
                            .border_1()
                            .border_color(if scanning { t.green_bright } else { t.card_border })
                            .shadow(Self::thumb_shadow())
                            .flex()
                            .items_center()
                            .justify_center()
                            .cursor_pointer()
                            .hover(move |s| s.border_color(t.card_hover_border))
                            .on_click(cx.listener(|this, _, _, cx| {
                                if this.connected {
                                    this.dispatch(Command::PollNow, cx);
                                } else {
                                    this.refresh_spin.target += std::f32::consts::TAU;
                                    this.ensure_anim_loop(cx);
                                    IpcClient::launch_daemon();
                                    cx.notify();
                                }
                            }))
                            .child(vectors::refresh_icon_rot(
                                16.0,
                                if scanning { t.green } else { t.text_primary },
                                self.refresh_spin.value,
                            )),
                    )
                    .child(
                        div()
                            .id("btn-sidebar-theme")
                            .flex_1()
                            .h(px(36.0))
                            .rounded(px(9.5))
                            .bg(t.card_bg)
                            .border_1()
                            .border_color(t.card_border)
                            .shadow(Self::thumb_shadow())
                            .flex()
                            .items_center()
                            .justify_center()
                            .cursor_pointer()
                            .hover(move |s| s.border_color(t.card_hover_border))
                            .on_click(cx.listener(move |this, _, _, cx| {
                                this.ui_dark_override = Some(!target_dark);
                                this.sync_theme_target();
                                this.ensure_anim_loop(cx);
                                cx.notify();
                            }))
                            .child(vectors::theme_toggle_icon(
                                16.0,
                                t.dark_blend,
                                t.text_primary,
                                t.amber,
                            )),
                    ),
            )
    }

    // -----------------------------------------------------------------------
    // 任务栏实时预览（GPU Bloom 流体壁纸 + 真实本地时钟 + 弹簧偏移联动）
    // -----------------------------------------------------------------------

    fn render_live_stage(&self, show_style_bar: bool, t: AppleTheme, cx: &mut Context<Self>) -> impl IntoElement {
        let bar_light = self.snap.effective_light;
        let bar_bg: Hsla = if bar_light { rgba(0xF8FAFCDE).into() } else { rgba(0x161922DD).into() };
        let bar_border: Hsla = if bar_light { rgba(0xFFFFFFB8).into() } else { rgba(0xFFFFFF1E).into() };
        let bar_fg: Hsla = if bar_light { rgb(0x16181D).into() } else { rgb(0xF8FAFC).into() };
        let bar_charge: Hsla = if bar_light { rgb(0x1E8E3E).into() } else { rgb(0x30D158).into() };
        let bar_low: Hsla = if bar_light { rgb(0xD70015).into() } else { rgb(0xFF453A).into() };
        let pulse = self.pulse_factor();
        let (clock_hm, clock_ymd) = local_clock_strings();

        let sample_devices: Vec<(Form, Option<u8>, bool, bool)> = if self.snap.devices.is_empty() {
            vec![
                (Form::Mouse, Some(92), false, false),
                (Form::Keyboard, Some(68), false, false),
            ]
        } else {
            let max = if self.snap.cfg.max_shown == 0 {
                usize::MAX
            } else {
                self.snap.cfg.max_shown as usize
            };
            self.snap
                .devices
                .iter()
                .filter(|d| d.shown)
                .take(max)
                .map(|d| {
                    let pct = self.animated_pct(d);
                    let low = !d.charging && pct.map(|p| p <= self.snap.cfg.low_threshold).unwrap_or(false);
                    (d.effective_form(), pct, d.charging, low)
                })
                .collect()
        };

        // 使用弹簧实时位置映射预览胶囊位移，拖滑块或点重置都能丝滑移动
        let h_shift = (self.h_slider_spring.value * 0.45).clamp(-48.0, 48.0);
        let v_shift = (self.v_slider_spring.value * 0.4).clamp(-6.0, 6.0);

        let mut pill = div()
            .ml(px(h_shift.max(0.0)))
            .mr(px((-h_shift).max(0.0)))
            .mt(px(v_shift.max(0.0)))
            .mb(px((-v_shift).max(0.0)))
            .px(px(11.0))
            .py(px(6.0))
            .rounded(px(8.0))
            .bg(if bar_light { rgba(0x0F172A0D) } else { rgba(0xFFFFFF14) })
            .border_1()
            .border_color(if bar_light { rgba(0x0F172A16) } else { rgba(0xFFFFFF22) })
            .flex()
            .items_center()
            .gap(px(11.0));

        for (form, pct, chg, low) in sample_devices {
            let accent = if chg { bar_charge } else if low { bar_low } else { bar_fg };
            if self.snap.cfg.gauge == GaugeStyle::Text {
                let mut item = div().flex().items_center().gap(px(4.5));
                item = item.child(vectors::form_icon(form, 15.0, bar_fg));
                if chg {
                    let mut bolt_c = bar_charge;
                    bolt_c.a = 0.72 + 0.28 * pulse;
                    item = item.child(vectors::bolt_icon(7.5, 11.5, bolt_c));
                    if self.snap.cfg.show_percent_charging {
                        if let Some(p) = pct {
                            item = item.child(
                                div()
                                    .text_size(px(12.5))
                                    .font_weight(FontWeight::SEMIBOLD)
                                    .text_color(bar_charge)
                                    .child(format!("{p}%")),
                            );
                        }
                    }
                } else {
                    item = item.child(
                        div()
                            .text_size(px(12.5))
                            .font_weight(FontWeight::SEMIBOLD)
                            .text_color(accent)
                            .child(pct.map(|p| format!("{p}%")).unwrap_or_else(|| "?".into())),
                    );
                }
                pill = pill.child(item);
            } else {
                pill = pill.child(vectors::gauge_visual(
                    self.snap.cfg.gauge,
                    form,
                    pct,
                    chg,
                    low,
                    26.0,
                    bar_light,
                ));
            }
        }

        let align = match self.snap.cfg.anchor {
            Anchor::Left => div().justify_start(),
            Anchor::Center => div().justify_center(),
            Anchor::Tray => div().justify_end(),
        };

        self.card(t)
            .p(px(14.0))
            .flex()
            .flex_col()
            .gap(px(12.0))
            .when(show_style_bar, |el| {
                el.child(
                    div()
                        .flex()
                        .items_center()
                        .justify_between()
                        .child(
                            div()
                                .text_size(px(13.0))
                                .font_weight(FontWeight::SEMIBOLD)
                                .text_color(t.text_primary)
                                .child("任务栏预览"),
                        )
                        .child(self.segmented(
                            "stage-style",
                            48.0,
                            &[
                                (GaugeStyle::Text, "文字"),
                                (GaugeStyle::Ring, "圆环"),
                                (GaugeStyle::Dial, "点阵"),
                            ],
                            self.snap.cfg.gauge,
                            t,
                            |this, v, cx| this.dispatch(Command::SetGauge(v), cx),
                            cx,
                        )),
                )
            })
            .child(
                div()
                    .relative()
                    .w_full()
                    .rounded(px(10.0))
                    .overflow_hidden()
                    .bg(if bar_light { rgb(0xDCE8FA) } else { rgb(0x0D1426) })
                    .border_1()
                    .border_color(if bar_light { rgba(0x007AFF1A) } else { rgba(0xFFFFFF12) })
                    // GPU 过程式 Bloom 柔光流体壁纸层
                    .child(
                        div()
                            .absolute()
                            .inset_0()
                            .child(vectors::stage_backdrop(bar_light)),
                    )
                    // 悬浮毛玻璃任务栏模拟条
                    .child(
                        div()
                            .relative()
                            .w_full()
                            .pt(px(22.0))
                            .px(px(14.0))
                            .pb(px(14.0))
                            .child(
                                div()
                                    .w_full()
                                    .h(px(48.0))
                                    .px(px(14.0))
                                    .rounded(px(10.0))
                                    .bg(bar_bg)
                                    .border_1()
                                    .border_color(bar_border)
                                    .shadow(Self::card_shadow(t))
                                    .flex()
                                    .items_center()
                                    .justify_between()
                                    .child(
                                        div()
                                            .flex()
                                            .items_center()
                                            .gap(px(6.0))
                                            .child(div().size(px(16.0)).rounded(px(4.5)).bg(t.accent))
                                            .child(
                                                div()
                                                    .w(px(46.0))
                                                    .h(px(12.0))
                                                    .rounded(px(6.0))
                                                    .bg(if bar_light { rgba(0x0F172A12) } else { rgba(0xFFFFFF14) }),
                                            ),
                                    )
                                    .child(
                                        align
                                            .flex_1()
                                            .flex()
                                            .items_center()
                                            .px(px(12.0))
                                            .overflow_hidden()
                                            .child(pill),
                                    )
                                    .child(
                                        div()
                                            .pl(px(12.0))
                                            .border_l_1()
                                            .border_color(if bar_light { rgba(0x0F172A14) } else { rgba(0xFFFFFF18) })
                                            .flex()
                                            .flex_col()
                                            .items_end()
                                            .child(
                                                div()
                                                    .text_size(px(11.5))
                                                    .font_weight(FontWeight::SEMIBOLD)
                                                    .text_color(bar_fg)
                                                    .child(clock_hm),
                                            )
                                            .child(
                                                div()
                                                    .text_size(px(9.5))
                                                    .text_color(if bar_light { rgb(0x525B6B) } else { rgb(0x9CA3AF) })
                                                    .child(clock_ymd),
                                            ),
                                    ),
                            ),
                    ),
            )
    }

    // -----------------------------------------------------------------------
    // Tab 1: 设备
    // -----------------------------------------------------------------------

    fn render_devices_page(&self, t: AppleTheme, cx: &mut Context<Self>) -> impl IntoElement {
        let mut page = div()
            .flex()
            .flex_col()
            .gap(px(14.0))
            .child(self.page_title("设备", t))
            .child(self.render_live_stage(true, t, cx));

        if self.snap.devices.is_empty() {
            page = page.child(
                self.card(t)
                    .py(px(36.0))
                    .flex()
                    .flex_col()
                    .items_center()
                    .gap(px(8.0))
                    .child(vectors::form_icon(Form::Bluetooth, 30.0, t.text_muted))
                    .child(
                        div()
                            .text_size(px(14.0))
                            .font_weight(FontWeight::MEDIUM)
                            .text_color(t.text_secondary)
                            .child("未发现无线设备"),
                    ),
            );
        } else {
            let mut rows = div().flex().flex_col().gap(px(12.0));
            let mut idx = 0;
            while idx < self.snap.devices.len() {
                let first = &self.snap.devices[idx];
                let second = self.snap.devices.get(idx + 1);
                // items_start 确保展开某张卡片的图标抽屉时，绝不会把相邻卡片拉长出空白
                let mut pair = div().w_full().flex().items_start().gap(px(12.0));
                pair = pair.child(self.render_device_bento_card(first, idx, t, cx));
                if let Some(d2) = second {
                    pair = pair.child(self.render_device_bento_card(d2, idx + 1, t, cx));
                }
                rows = rows.child(pair);
                idx += 2;
            }
            page = page.child(rows);
        }

        let quick_row = div()
            .w_full()
            .flex()
            .gap(px(12.0))
            .child(
                self.card(t)
                    .flex_1()
                    .p(px(15.0))
                    .flex()
                    .flex_col()
                    .justify_between()
                    .gap(px(10.0))
                    .child(
                        div()
                            .text_size(px(13.0))
                            .font_weight(FontWeight::SEMIBOLD)
                            .text_color(t.text_primary)
                            .child("性能档位"),
                    )
                    .child(self.segmented(
                        "home-perf",
                        96.0,
                        &[
                            (PerfProfile::Eco, "极省电"),
                            (PerfProfile::Balanced, "平衡"),
                            (PerfProfile::Pro, "实时"),
                        ],
                        self.snap.cfg.perf_profile,
                        t,
                        |this, p, cx| this.dispatch(Command::SetPerf(p), cx),
                        cx,
                    )),
            )
            .child(
                self.card(t)
                    .flex_1()
                    .p(px(15.0))
                    .flex()
                    .flex_col()
                    .justify_between()
                    .gap(px(10.0))
                    .child(
                        div()
                            .flex()
                            .items_center()
                            .justify_between()
                            .child(
                                div()
                                    .text_size(px(13.0))
                                    .font_weight(FontWeight::MEDIUM)
                                    .text_color(t.text_primary)
                                    .child("开机自启"),
                            )
                            .child(self.pill_toggle(
                                "home-autostart",
                                self.snap.autostart,
                                t,
                                |this, _, cx| {
                                    let next = !this.snap.autostart;
                                    this.dispatch(Command::SetAutostart(next), cx);
                                },
                                cx,
                            )),
                    )
                    .child(self.divider(t))
                    .child(
                        div()
                            .flex()
                            .items_center()
                            .justify_between()
                            .child(
                                div()
                                    .text_size(px(13.0))
                                    .font_weight(FontWeight::MEDIUM)
                                    .text_color(t.text_primary)
                                    .child("低电量通知"),
                            )
                            .child(self.pill_toggle(
                                "home-notify",
                                self.snap.cfg.low_notify,
                                t,
                                |this, _, cx| {
                                    let next = !this.snap.cfg.low_notify;
                                    this.dispatch(Command::SetLowNotify(next), cx);
                                },
                                cx,
                            )),
                    ),
            );

        page.child(quick_row)
    }

    fn render_device_bento_card(
        &self,
        d: &DeviceRecord,
        idx: usize,
        t: AppleTheme,
        cx: &mut Context<Self>,
    ) -> impl IntoElement {
        let pct = self.animated_pct(d);
        let low = !d.charging && pct.is_some_and(|p| p <= self.snap.cfg.low_threshold);
        let ring_col = t.battery_tint(pct, d.charging, self.snap.cfg.low_threshold, d.online);
        let mut halo = ring_col;
        halo.a = if t.dark { 0.16 } else { 0.11 };
        let pct_text = pct.map(|p| format!("{p}%")).unwrap_or_else(|| "--".into());
        let bar_frac = pct.map(|p| p as f32 / 100.0).unwrap_or(0.0);

        let key = d.key.clone();
        let key_toggle = d.key.clone();
        let key_expand = d.key.clone();
        let next_shown = !d.shown;
        let is_expanded = self.expanded_device.as_deref() == Some(d.key.as_str());
        let expand_p = self.expand_tween.value(false);

        let status_chip = if d.charging {
            ("充电中", t.green, t.green_soft)
        } else if !d.online {
            ("离线", t.text_muted, t.chip_bg)
        } else if d.asleep {
            ("休眠", t.amber, t.amber_soft)
        } else if low {
            ("低电量", t.red, t.red_soft)
        } else {
            ("在线", t.accent, t.accent_soft)
        };

        let mut card = self
            .card(t)
            .flex_1()
            .p(px(16.0))
            .hover(move |s| s.border_color(t.card_hover_border))
            .flex()
            .flex_col()
            .gap(px(12.0))
            .child(
                div()
                    .flex()
                    .items_center()
                    .justify_between()
                    .child(
                        div()
                            .flex()
                            .items_center()
                            .gap(px(12.0))
                            .child(vectors::device_hero_ring(
                                d.effective_form(),
                                pct,
                                d.charging,
                                ring_col,
                                t.text_primary,
                                halo,
                                t.card_bg,
                                50.0,
                            ))
                            .child(
                                div()
                                    .flex()
                                    .flex_col()
                                    .child(
                                        div()
                                            .text_size(px(26.0))
                                            .font_weight(FontWeight::BOLD)
                                            .text_color(if d.charging {
                                                t.green
                                            } else if low {
                                                t.red
                                            } else {
                                                t.text_primary
                                            })
                                            .child(pct_text),
                                    )
                                    .child(
                                        div()
                                            .text_size(px(11.0))
                                            .text_color(t.text_secondary)
                                            .child(d.kind.label()),
                                    ),
                            ),
                    )
                    .child(self.dynamic_pill_toggle(
                        format!("dev-toggle-{idx}"),
                        d.shown,
                        t,
                        move |this, _, cx| {
                            this.dispatch(
                                Command::ToggleDevice {
                                    key: key_toggle.clone(),
                                    shown: next_shown,
                                },
                                cx,
                            );
                        },
                        cx,
                    )),
            )
            .child(
                div()
                    .flex()
                    .items_center()
                    .justify_between()
                    .gap(px(8.0))
                    .child(
                        div()
                            .flex_1()
                            .overflow_hidden()
                            .flex()
                            .flex_col()
                            .gap(px(5.0))
                            .child(
                                div()
                                    .text_size(px(14.0))
                                    .font_weight(FontWeight::SEMIBOLD)
                                    .text_color(t.text_primary)
                                    .truncate()
                                    .child(d.name.clone()),
                            )
                            .child(
                                div()
                                    .flex()
                                    .items_center()
                                    .gap(px(6.0))
                                    .child(
                                        div()
                                            .px(px(7.0))
                                            .py(px(1.5))
                                            .rounded(px(6.0))
                                            .bg(t.chip_bg)
                                            .text_size(px(10.5))
                                            .font_weight(FontWeight::MEDIUM)
                                            .text_color(t.text_secondary)
                                            .child(d.link.label()),
                                    )
                                    .child(
                                        div()
                                            .px(px(7.0))
                                            .py(px(1.5))
                                            .rounded(px(6.0))
                                            .bg(status_chip.2)
                                            .text_size(px(10.5))
                                            .font_weight(FontWeight::SEMIBOLD)
                                            .text_color(status_chip.1)
                                            .child(status_chip.0),
                                    ),
                            ),
                    )
                    .child(
                        div()
                            .id(SharedString::from(format!("dev-icon-btn-{idx}")))
                            .flex_none()
                            .px(px(9.5))
                            .py(px(4.5))
                            .rounded(px(7.5))
                            .bg(if is_expanded { t.accent_soft } else { t.chip_bg })
                            .border_1()
                            .border_color(if is_expanded { t.nav_active_border } else { rgba(0x00000000).into() })
                            .text_size(px(11.5))
                            .font_weight(FontWeight::MEDIUM)
                            .text_color(if is_expanded { t.accent } else { t.text_secondary })
                            .cursor_pointer()
                            .hover(move |s| s.border_color(t.card_hover_border))
                            .on_click(cx.listener(move |this, _, _, cx| {
                                if this.expanded_device.as_deref() == Some(key_expand.as_str()) {
                                    this.expanded_device = None;
                                } else {
                                    this.expanded_device = Some(key_expand.clone());
                                    this.expand_tween = Tween::new(0.0, 1.0, 200.0);
                                    this.ensure_anim_loop(cx);
                                }
                                cx.notify();
                            }))
                            .child(if is_expanded { "收起" } else { "图标" }),
                    ),
            )
            .child(self.progress_bar(bar_frac, ring_col, 7.0, t));

        if is_expanded {
            let mut grid = div().flex().flex_wrap().gap(px(5.0));
            let k_auto = key.clone();
            let auto_on = d.icon.is_none();
            grid = grid.child(
                div()
                    .id(SharedString::from(format!("icon-auto-{idx}")))
                    .px(px(8.0))
                    .py(px(4.5))
                    .rounded(px(7.0))
                    .bg(if auto_on { t.accent_soft } else { t.window_bg })
                    .border_1()
                    .border_color(if auto_on { t.accent } else { t.card_border })
                    .text_size(px(11.0))
                    .font_weight(FontWeight::MEDIUM)
                    .text_color(if auto_on { t.accent } else { t.text_primary })
                    .cursor_pointer()
                    .hover(move |s| s.border_color(t.accent))
                    .on_click(cx.listener(move |this, _, _, cx| {
                        this.dispatch(Command::SetDeviceIcon { key: k_auto.clone(), icon: None }, cx);
                    }))
                    .child("自动"),
            );
            for (fi, form) in Form::ALL.iter().enumerate() {
                let form = *form;
                let active = d.icon == Some(form);
                let kf = key.clone();
                grid = grid.child(
                    div()
                        .id(SharedString::from(format!("icon-{idx}-{fi}")))
                        .px(px(7.5))
                        .py(px(4.5))
                        .rounded(px(7.0))
                        .bg(if active { t.accent_soft } else { t.window_bg })
                        .border_1()
                        .border_color(if active { t.accent } else { t.card_border })
                        .flex()
                        .items_center()
                        .gap(px(4.0))
                        .cursor_pointer()
                        .hover(move |s| s.border_color(t.accent))
                        .on_click(cx.listener(move |this, _, _, cx| {
                            this.dispatch(
                                Command::SetDeviceIcon { key: kf.clone(), icon: Some(form) },
                                cx,
                            );
                        }))
                        .child(vectors::form_icon(
                            form,
                            13.0,
                            if active { t.accent } else { t.text_primary },
                        ))
                        .child(
                            div()
                                .text_size(px(10.5))
                                .text_color(if active { t.accent } else { t.text_secondary })
                                .child(form.label()),
                        ),
                );
            }

            let k_forget = key.clone();
            card = card.child(
                div()
                    .pt(px(10.0 + (1.0 - expand_p) * 6.0))
                    .opacity(0.2 + 0.8 * expand_p)
                    .border_t_1()
                    .border_color(t.divider)
                    .flex()
                    .flex_col()
                    .gap(px(8.0))
                    .child(grid)
                    .child(
                        div()
                            .flex()
                            .justify_end()
                            .child(
                                div()
                                    .id(SharedString::from(format!("dev-forget-{idx}")))
                                    .px(px(8.5))
                                    .py(px(3.5))
                                    .rounded(px(6.5))
                                    .bg(t.red_soft)
                                    .text_size(px(11.0))
                                    .font_weight(FontWeight::MEDIUM)
                                    .text_color(t.red)
                                    .cursor_pointer()
                                    .on_click(cx.listener(move |this, _, _, cx| {
                                        this.dispatch(
                                            Command::ForgetDevice { key: k_forget.clone() },
                                            cx,
                                        );
                                    }))
                                    .child("移除"),
                            ),
                    ),
            );
        }

        card
    }

    // -----------------------------------------------------------------------
    // Tab 2: 外观
    // -----------------------------------------------------------------------

    fn render_appearance_page(&self, t: AppleTheme, cx: &mut Context<Self>) -> impl IntoElement {
        let cfg = &self.snap.cfg;
        let (h_off, v_off) = (cfg.h_offset, cfg.v_offset);

        let mut style_cards = div().flex().gap(px(12.0));
        for st in GaugeStyle::ALL {
            let active = cfg.gauge == st;
            let preview_el = if st == GaugeStyle::Text {
                div()
                    .flex()
                    .items_center()
                    .gap(px(5.0))
                    .child(vectors::form_icon(Form::Mouse, 19.0, t.text_primary))
                    .child(
                        div()
                            .text_size(px(15.0))
                            .font_weight(FontWeight::BOLD)
                            .text_color(t.text_primary)
                            .child("85%"),
                    )
                    .into_any_element()
            } else {
                vectors::gauge_visual(st, Form::Mouse, Some(85), false, false, 36.0, !t.dark)
                    .into_any_element()
            };

            style_cards = style_cards.child(
                div()
                    .id(SharedString::from(format!("style-card-{}", st.code())))
                    .flex_1()
                    .py(px(11.0))
                    .px(px(12.0))
                    .rounded(px(14.0))
                    .bg(if active {
                        mix_hsla(t.card_bg, t.accent, if t.dark { 0.14 } else { 0.06 })
                    } else {
                        t.card_bg
                    })
                    .border_2()
                    .border_color(if active { t.accent } else { t.card_border })
                    .shadow(Self::card_shadow(t))
                    .when(!active, |el| el.hover(move |s| s.border_color(t.card_hover_border)))
                    .flex()
                    .flex_col()
                    .items_center()
                    .gap(px(8.0))
                    .cursor_pointer()
                    .on_click(cx.listener(move |this, _, _, cx| {
                        this.dispatch(Command::SetGauge(st), cx);
                    }))
                    .child(div().h(px(38.0)).flex().items_center().justify_center().child(preview_el))
                    .child(
                        div()
                            .text_size(px(13.0))
                            .font_weight(FontWeight::SEMIBOLD)
                            .text_color(if active { t.accent } else { t.text_primary })
                            .child(st.label()),
                    ),
            );
        }

        let settings_card = self
            .card(t)
            .flex()
            .flex_col()
            .child(self.setting_row(
                "任务栏主题",
                self.segmented(
                    "theme",
                    66.0,
                    &[
                        (ThemeMode::Auto, "跟随系统"),
                        (ThemeMode::Light, "浅色"),
                        (ThemeMode::Dark, "深色"),
                    ],
                    cfg.theme_mode,
                    t,
                    |this, v, cx| this.dispatch(Command::SetTheme(v), cx),
                    cx,
                ),
                t,
            ))
            .child(self.divider(t))
            .child(self.setting_row(
                "停靠位置",
                self.segmented(
                    "anchor",
                    60.0,
                    &[
                        (Anchor::Tray, "右下角"),
                        (Anchor::Left, "最左端"),
                        (Anchor::Center, "居中"),
                    ],
                    cfg.anchor,
                    t,
                    |this, v, cx| this.dispatch(Command::SetAnchor(v), cx),
                    cx,
                ),
                t,
            ))
            .child(self.divider(t))
            .child(self.setting_row(
                "充电显示数字",
                self.pill_toggle(
                    "toggle-pct-chg",
                    cfg.show_percent_charging,
                    t,
                    |this, _, cx| {
                        let next = !this.snap.cfg.show_percent_charging;
                        this.dispatch(Command::SetShowPercentCharging(next), cx);
                    },
                    cx,
                ),
                t,
            ))
            .child(self.divider(t))
            .child(self.setting_row(
                "低电量阈值",
                self.segmented(
                    "low-th",
                    46.0,
                    &[(10u8, "10%"), (15, "15%"), (20, "20%"), (25, "25%"), (30, "30%")],
                    cfg.low_threshold,
                    t,
                    |this, v, cx| this.dispatch(Command::SetLowThreshold(v), cx),
                    cx,
                ),
                t,
            ))
            .child(self.divider(t))
            .child(self.setting_row(
                "最多显示",
                self.segmented(
                    "max-shown",
                    38.0,
                    &[(1u32, "1"), (2, "2"), (3, "3"), (4, "4"), (5, "5"), (0, "全部")],
                    cfg.max_shown,
                    t,
                    |this, v, cx| this.dispatch(Command::SetMaxShown(v), cx),
                    cx,
                ),
                t,
            ))
            .child(self.divider(t))
            .child(self.setting_row(
                "水平偏移",
                self.interactive_slider(
                    "h-off",
                    DragAxis::HOffset,
                    h_off,
                    -100,
                    100,
                    8,
                    t,
                    move |this, next, cx| this.dispatch(Command::SetOffset(next, v_off), cx),
                    cx,
                ),
                t,
            ))
            .child(self.divider(t))
            .child(self.setting_row(
                "垂直偏移",
                self.interactive_slider(
                    "v-off",
                    DragAxis::VOffset,
                    v_off,
                    -16,
                    16,
                    0,
                    t,
                    move |this, next, cx| this.dispatch(Command::SetOffset(h_off, next), cx),
                    cx,
                ),
                t,
            ));

        div()
            .flex()
            .flex_col()
            .gap(px(12.0))
            .child(self.page_title("外观", t))
            .child(self.render_live_stage(false, t, cx))
            .child(style_cards)
            .child(settings_card)
    }

    // -----------------------------------------------------------------------
    // Tab 3: 性能
    // -----------------------------------------------------------------------

    fn render_performance_page(&self, t: AppleTheme, cx: &mut Context<Self>) -> impl IntoElement {
        let cfg = &self.snap.cfg;
        let auto_eco_active = cfg.auto_eco_battery && self.snap.on_battery;

        let mut tier_cards = div().flex().gap(px(12.0));
        for (prof, speed_f, eco_f) in [
            (PerfProfile::Eco, 0.35f32, 1.0f32),
            (PerfProfile::Balanced, 0.72, 0.85),
            (PerfProfile::Pro, 1.0, 0.62),
        ] {
            let selected = cfg.perf_profile == prof;
            let effective = self.snap.effective_perf == prof;
            tier_cards = tier_cards.child(
                div()
                    .id(SharedString::from(format!("perf-{}", prof.code())))
                    .flex_1()
                    .p(px(15.0))
                    .rounded(px(14.0))
                    .bg(if selected {
                        mix_hsla(t.card_bg, t.accent, if t.dark { 0.14 } else { 0.06 })
                    } else {
                        t.card_bg
                    })
                    .border_2()
                    .border_color(if selected { t.accent } else { t.card_border })
                    .shadow(Self::card_shadow(t))
                    .when(!selected, |el| el.hover(move |s| s.border_color(t.card_hover_border)))
                    .flex()
                    .flex_col()
                    .gap(px(10.0))
                    .cursor_pointer()
                    .on_click(cx.listener(move |this, _, _, cx| {
                        this.dispatch(Command::SetPerf(prof), cx);
                    }))
                    .child(
                        div()
                            .flex()
                            .items_center()
                            .justify_between()
                            .child(
                                div()
                                    .text_size(px(14.5))
                                    .font_weight(FontWeight::BOLD)
                                    .text_color(if selected { t.accent } else { t.text_primary })
                                    .child(prof.label()),
                            )
                            .when(effective, |el| {
                                el.child(div().size(px(8.0)).rounded(px(4.0)).bg(t.green_bright))
                            }),
                    )
                    .child(
                        div()
                            .flex()
                            .flex_col()
                            .gap(px(6.0))
                            .child(
                                div()
                                    .flex()
                                    .items_center()
                                    .gap(px(8.0))
                                    .child(div().w(px(36.0)).text_size(px(10.5)).text_color(t.text_muted).child("灵敏度"))
                                    .child(div().flex_1().child(self.progress_bar(speed_f, t.accent, 5.0, t))),
                            )
                            .child(
                                div()
                                    .flex()
                                    .items_center()
                                    .gap(px(8.0))
                                    .child(div().w(px(36.0)).text_size(px(10.5)).text_color(t.text_muted).child("省电性"))
                                    .child(div().flex_1().child(self.progress_bar(eco_f, t.green_bright, 5.0, t))),
                            ),
                    ),
            );
        }

        let power_card = self
            .card(t)
            .flex()
            .flex_col()
            .child(self.setting_row(
                "离电自动省电",
                self.pill_toggle(
                    "toggle-auto-eco",
                    cfg.auto_eco_battery,
                    t,
                    |this, _, cx| {
                        let next = !this.snap.cfg.auto_eco_battery;
                        this.dispatch(Command::SetAutoEco(next), cx);
                    },
                    cx,
                ),
                t,
            ))
            .child(self.divider(t))
            .child(self.setting_row(
                "刷新周期",
                self.segmented(
                    "interval",
                    52.0,
                    &[(0u32, "仅事件"), (5, "5分"), (15, "15分"), (30, "30分"), (60, "1小时")],
                    cfg.interval_minutes,
                    t,
                    |this, v, cx| this.dispatch(Command::SetInterval(v), cx),
                    cx,
                ),
                t,
            ))
            .child(self.divider(t))
            .child(self.setting_row(
                "低电量通知",
                self.pill_toggle(
                    "toggle-notify",
                    cfg.low_notify,
                    t,
                    |this, _, cx| {
                        let next = !this.snap.cfg.low_notify;
                        this.dispatch(Command::SetLowNotify(next), cx);
                    },
                    cx,
                ),
                t,
            ))
            .child(self.divider(t))
            .child(self.setting_row(
                "开机自启",
                self.pill_toggle(
                    "toggle-autostart",
                    self.snap.autostart,
                    t,
                    |this, _, cx| {
                        let next = !this.snap.autostart;
                        this.dispatch(Command::SetAutostart(next), cx);
                    },
                    cx,
                ),
                t,
            ));

        div()
            .flex()
            .flex_col()
            .gap(px(14.0))
            .child(self.page_title("性能", t))
            .when(auto_eco_active, |el| {
                el.child(
                    div()
                        .px(px(14.0))
                        .py(px(9.0))
                        .rounded(px(10.0))
                        .bg(t.amber_soft)
                        .text_size(px(12.0))
                        .font_weight(FontWeight::MEDIUM)
                        .text_color(t.amber)
                        .child("电池供电中 · 已自动切换极省电"),
                )
            })
            .child(tier_cards)
            .child(power_card)
    }

    // -----------------------------------------------------------------------
    // Tab 4: 关于
    // -----------------------------------------------------------------------

    fn render_about_page(&self, t: AppleTheme, cx: &mut Context<Self>) -> impl IntoElement {
        let mem = if self.snap.daemon_mem_kb > 0 {
            format!("{:.1} MB", self.snap.daemon_mem_kb as f32 / 1024.0)
        } else {
            "—".into()
        };
        let poll_ms = if self.snap.last_poll_ms > 0 {
            format!("{} ms", self.snap.last_poll_ms)
        } else {
            "—".into()
        };

        let stat_card = |label: &'static str, val: String, col: Hsla| {
            self.card(t)
                .flex_1()
                .px(px(14.0))
                .py(px(13.0))
                .flex()
                .flex_col()
                .gap(px(4.0))
                .child(div().text_size(px(11.0)).text_color(t.text_secondary).child(label))
                .child(div().text_size(px(18.0)).font_weight(FontWeight::BOLD).text_color(col).child(val))
        };

        let mut table = self.card(t).flex().flex_col();
        if self.snap.devices.is_empty() {
            table = table.child(
                div().p(px(16.0)).text_size(px(12.5)).text_color(t.text_secondary).child("暂无设备"),
            );
        } else {
            for (i, d) in self.snap.devices.iter().enumerate() {
                if i > 0 {
                    table = table.child(self.divider(t));
                }
                table = table.child(
                    div()
                        .px(px(16.0))
                        .py(px(11.0))
                        .flex()
                        .items_center()
                        .justify_between()
                        .child(
                            div()
                                .flex()
                                .items_center()
                                .gap(px(10.0))
                                .child(vectors::form_icon(d.effective_form(), 16.0, t.text_secondary))
                                .child(
                                    div()
                                        .text_size(px(13.5))
                                        .font_weight(FontWeight::MEDIUM)
                                        .text_color(t.text_primary)
                                        .child(d.name.clone()),
                                )
                                .child(
                                    div()
                                        .px(px(6.5))
                                        .py(px(1.5))
                                        .rounded(px(5.0))
                                        .bg(t.chip_bg)
                                        .text_size(px(10.5))
                                        .text_color(t.text_secondary)
                                        .child(d.link.label()),
                                ),
                        )
                        .child(
                            div()
                                .text_size(px(13.5))
                                .font_weight(FontWeight::SEMIBOLD)
                                .text_color(if d.charging { t.green } else { t.text_primary })
                                .child(
                                    d.percent
                                        .map(|p| format!("{p}%"))
                                        .unwrap_or_else(|| "—".into()),
                                ),
                        ),
                );
            }
        }

        div()
            .flex()
            .flex_col()
            .gap(px(14.0))
            .child(self.page_title("关于", t))
            .child(
                div()
                    .flex()
                    .gap(px(10.0))
                    .child(stat_card("内存", mem, t.green))
                    .child(stat_card("轮询", poll_ms, t.accent))
                    .child(stat_card("档位", self.snap.effective_perf.label().into(), t.text_primary))
                    .child(stat_card("版本", format!("v{}", self.snap.version), t.text_primary)),
            )
            .child(self.group_label("设备列表", t))
            .child(table)
            .child(
                div()
                    .pt(px(2.0))
                    .flex()
                    .items_center()
                    .gap(px(10.0))
                    .child(
                        div()
                            .id("btn-about-poll")
                            .px(px(16.0))
                            .py(px(8.0))
                            .rounded(px(9.0))
                            .bg(t.accent)
                            .shadow(Self::thumb_shadow())
                            .text_size(px(12.5))
                            .font_weight(FontWeight::SEMIBOLD)
                            .text_color(rgb(0xFFFFFF))
                            .cursor_pointer()
                            .hover(|s| s.opacity(0.9))
                            .on_click(cx.listener(|this, _, _, cx| this.dispatch(Command::PollNow, cx)))
                            .child("立即扫描"),
                    )
                    .child(
                        div()
                            .id("btn-about-quit")
                            .px(px(16.0))
                            .py(px(8.0))
                            .rounded(px(9.0))
                            .bg(t.red_soft)
                            .border_1()
                            .border_color(rgba(0x00000000))
                            .text_size(px(12.5))
                            .font_weight(FontWeight::SEMIBOLD)
                            .text_color(t.red)
                            .cursor_pointer()
                            .hover(move |s| s.border_color(t.red))
                            .on_click(cx.listener(|this, _, _, cx| this.dispatch(Command::QuitDaemon, cx)))
                            .child("退出后台"),
                    ),
            )
    }
}

impl Render for SettingsApp {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let t = self.theme();
        let enter_p = self.page_enter.value(true);
        let slide_y = (1.0 - enter_p) * 10.0;

        let max_s = self.max_scroll();
        if max_s <= 0.0 {
            self.scroll_y = 0.0;
            self.scroll_target_y = 0.0;
        } else {
            self.scroll_target_y = self.scroll_target_y.clamp(0.0, max_s);
            self.scroll_y = self.scroll_y.clamp(0.0, max_s);
        }
        let scroll_y = self.scroll_y;
        let vp_h = self.viewport_h.get();
        let ct_h = self.content_h.get() + 18.0;
        let show_scrollbar = max_s > 1.0 && vp_h > 40.0;
        let thumb_h = if show_scrollbar {
            ((vp_h / ct_h.max(vp_h)) * (vp_h - 12.0)).clamp(28.0, vp_h - 12.0)
        } else {
            0.0
        };
        let thumb_top = if show_scrollbar {
            6.0 + (scroll_y / max_s) * ((vp_h - 12.0 - thumb_h).max(0.0))
        } else {
            0.0
        };
        let bar_active = self.scroll_bar_until.is_some();
        let bar_col = if t.dark {
            if bar_active { rgba(0xFFFFFF58) } else { rgba(0xFFFFFF22) }
        } else if bar_active {
            rgba(0x00000048)
        } else {
            rgba(0x00000018)
        };

        let vp_probe = Rc::clone(&self.viewport_h);
        let ct_probe = Rc::clone(&self.content_h);

        let body = match self.tab {
            Tab::Devices => self.render_devices_page(t, cx).into_any_element(),
            Tab::Appearance => self.render_appearance_page(t, cx).into_any_element(),
            Tab::Performance => self.render_performance_page(t, cx).into_any_element(),
            Tab::About => self.render_about_page(t, cx).into_any_element(),
        };

        div()
            .size_full()
            .bg(t.window_bg)
            .font_family("Segoe UI Variable Text")
            .flex()
            .on_mouse_move(cx.listener(|this, ev: &MouseMoveEvent, _, cx| {
                if let Some(axis) = this.dragging {
                    if ev.pressed_button == Some(MouseButton::Left) {
                        this.apply_slider_x(axis, ev.position.x, cx);
                    } else {
                        this.dragging = None;
                        cx.notify();
                    }
                }
            }))
            .on_mouse_up(
                MouseButton::Left,
                cx.listener(|this, _, _, cx| {
                    if this.dragging.take().is_some() {
                        cx.notify();
                    }
                }),
            )
            .child(self.render_sidebar(window, t, cx))
            .child(
                div()
                    .flex_1()
                    .h_full()
                    .flex()
                    .flex_col()
                    .overflow_hidden()
                    .child(self.render_titlebar(window, t, cx))
                    .child(
                        div()
                            .id("main-viewport")
                            .relative()
                            .flex_1()
                            .w_full()
                            .overflow_hidden()
                            .flex()
                            .flex_col()
                            .on_scroll_wheel(cx.listener(|this, ev: &ScrollWheelEvent, _, cx| {
                                this.on_wheel(ev, cx);
                            }))
                            .child(
                                canvas(
                                    move |b, _, _| {
                                        vp_probe.set(f32::from(b.size.height));
                                    },
                                    |_, _, _, _| {},
                                )
                                .absolute()
                                .inset_0(),
                            )
                            .child(
                                div()
                                    .flex_none()
                                    .w_full()
                                    .mt(px(-scroll_y))
                                    .px(px(26.0))
                                    .pt(px(2.0 + slide_y))
                                    .pb(px(16.0))
                                    .child(
                                        div()
                                            .relative()
                                            .w_full()
                                            .max_w(px(690.0))
                                            .opacity(0.22 + 0.78 * enter_p)
                                            .child(
                                                canvas(
                                                    move |b, _, _| {
                                                        ct_probe.set(f32::from(b.size.height));
                                                    },
                                                    |_, _, _, _| {},
                                                )
                                                .absolute()
                                                .inset_0(),
                                            )
                                            .child(body),
                                    ),
                            )
                            .when(show_scrollbar, |el| {
                                el.child(
                                    div()
                                        .absolute()
                                        .right(px(5.0))
                                        .top(px(thumb_top))
                                        .w(px(5.0))
                                        .h(px(thumb_h))
                                        .rounded(px(2.5))
                                        .bg(bar_col),
                                )
                            }),
                    ),
            )
    }
}
