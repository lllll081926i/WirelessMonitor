//! Apple macOS Sequoia 原生 GPUI 设置中心
//! （独立「风格」画廊页 + 6 套标志性 120fps 动态圆环与专属精密图标 + 物理弹簧动效 + 精准防空滚）。

use std::cell::Cell;
use std::collections::HashMap;
use std::rc::Rc;
use std::time::{Duration, Instant, SystemTime, UNIX_EPOCH};

use gpui::{
    canvas, div, point, prelude::*, px, rgb, rgba, Bounds, BoxShadow, Context, FocusHandle,
    FontWeight, Hsla, IntoElement, KeyDownEvent, MouseButton, MouseDownEvent, MouseMoveEvent,
    Pixels, ScrollDelta, ScrollWheelEvent, SharedString, Window, WindowControlArea,
};
use wmon_core::config::DeviceRecord;
use wmon_core::history::{self, Sample};
use wmon_core::ipc::{Command, StateSnapshot};
use wmon_core::{Anchor, Form, GaugeStyle, PerfProfile, ThemeMode};

use crate::ipc_client::IpcClient;
use crate::theme::{mix_hsla, AppleTheme};
use crate::vectors::{self, GaugeRender};

// ---------------------------------------------------------------------------
// 零依赖获取真实系统本地时间（用于任务栏实时预览时钟）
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
// 5 页导航模型（独立摘出「风格」页承载 6 款美学画廊，「外观」页专注布局与偏移）
// ---------------------------------------------------------------------------

#[derive(Clone, Copy, PartialEq, Eq)]
enum Tab {
    Devices,
    Styles,
    Appearance,
    Performance,
    About,
}

impl Tab {
    const ALL: [Tab; 5] = [
        Tab::Devices,
        Tab::Styles,
        Tab::Appearance,
        Tab::Performance,
        Tab::About,
    ];

    fn index(self) -> usize {
        match self {
            Tab::Devices => 0,
            Tab::Styles => 1,
            Tab::Appearance => 2,
            Tab::Performance => 3,
            Tab::About => 4,
        }
    }

    fn label(self) -> &'static str {
        match self {
            Tab::Devices => "设备",
            Tab::Styles => "风格",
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
    /// 侧边栏高亮胶囊纵向滑行弹簧（0.0 ~ 4.0）。
    nav_spring: Spring,
    /// 所有分段选择器的滑动胶囊弹簧。
    seg_springs: HashMap<&'static str, Spring>,
    /// 水平/垂直偏移滑块平滑弹簧。
    h_slider_spring: Spring,
    v_slider_spring: Spring,
    /// 刷新按钮矢量图标平滑旋转弹簧。
    refresh_spin: Spring,
    /// 风格画廊页专属状态：切换选中时的接入冲击衰减。
    gallery_shock: f32,
    page_enter: Tween,
    toggles: HashMap<String, Tween>,
    pct_tweens: HashMap<String, Tween>,
    scanning_until: Option<Instant>,
    pulse_origin: Instant,
    last_anim_tick: Option<Instant>,
    h_track_bounds: Rc<Cell<Bounds<Pixels>>>,
    v_track_bounds: Rc<Cell<Bounds<Pixels>>>,
    dragging: Option<DragAxis>,
    /// 120fps 精准防空滚平滑滚动引擎。
    scroll_y: f32,
    scroll_target_y: f32,
    scroll_bar_until: Option<Instant>,
    viewport_h: Rc<Cell<f32>>,
    content_h: Rc<Cell<f32>>,
    anim_loop_running: bool,
    close_hovered: bool,
    /// 本地电量历史缓存 + 24h/7d 视图切换 + 设备内联重命名 + 诊断导出提示。
    history: HashMap<String, Vec<Sample>>,
    history_7d: bool,
    renaming_device: Option<String>,
    rename_buf: String,
    focus_handle: FocusHandle,
    diag_notice: Option<String>,
}

impl SettingsApp {
    pub fn new(cx: &mut Context<Self>) -> Self {
        let (ipc, snap_rx) = IpcClient::connect();
        let snap = IpcClient::offline_fallback_snapshot();
        let connected = false;

        let mut pct_tweens = HashMap::new();
        for d in &snap.devices {
            if let Some(p) = d.percent {
                pct_tweens.insert(d.key.clone(), Tween::new(0.0, p as f32, 460.0));
            }
        }

        let init_dark = if snap.effective_light { 0.0 } else { 1.0 };
        let init_h = snap.cfg.h_offset as f32;
        let init_v = snap.cfg.v_offset as f32;

        // 事件驱动异步 IPC 状态订阅（零轮询、0% 空闲唤醒、0ms 瞬时响应）
        cx.spawn(async move |this, cx| {
            while let Ok(msg) = snap_rx.recv().await {
                let ok = this.update(cx, |view, cx| {
                    match msg {
                        Some(new_snap) => {
                            view.connected = true;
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
                            }
                            if view.has_active_animation() {
                                view.ensure_anim_loop(cx);
                            }
                            cx.notify();
                        }
                        None => {
                            if view.connected {
                                view.connected = false;
                                cx.notify();
                            }
                        }
                    }
                });
                if ok.is_err() {
                    break;
                }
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
            gallery_shock: 0.0,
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
            history: history::load_all(),
            history_7d: false,
            renaming_device: None,
            rename_buf: String::new(),
            focus_handle: cx.focus_handle(),
            diag_notice: None,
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

    fn anim_time_s(&self) -> f32 {
        self.pulse_origin.elapsed().as_secs_f32()
    }

    /// 0ms 零延迟启动的 120fps（8ms）物理弹簧与平滑滚动泵，静止后自动停泵 0% 占用。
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
                    if view.gallery_shock > 0.003 {
                        view.gallery_shock = (view.gallery_shock - dt * 1.35).max(0.0);
                        moved = true;
                    } else if view.gallery_shock != 0.0 {
                        view.gallery_shock = 0.0;
                        moved = true;
                    }
                    if let Some(until) = view.scanning_until {
                        if now >= until {
                            view.scanning_until = None;
                            moved = true;
                        } else {
                            view.refresh_spin.target += dt * std::f32::consts::TAU * 1.15;
                        }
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
        let real_charging = self.snap.devices.iter().any(|d| d.online && d.charging);
        // 仅在真实设备充电中、扫描中或切换冲击时保持 120fps，平时完全静止 0% 占用
        let live_pulse = real_charging || self.scanning_until.is_some() || self.gallery_shock > 0.005;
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

    fn select_style(&mut self, st: GaugeStyle, cx: &mut Context<Self>) {
        self.gallery_shock = 1.0;
        self.dispatch(Command::SetGauge(st), cx);
        self.ensure_anim_loop(cx);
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
            Command::SetFullNotify(b) => self.snap.cfg.full_notify = *b,
            Command::SetAutoDetect(b) => self.snap.cfg.auto_detect = *b,
            Command::SetMultiMonitor(b) => self.snap.cfg.multi_monitor = *b,
            Command::SetRecordHistory(b) => self.snap.cfg.record_history = *b,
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
            Command::SetDeviceAlias { key, alias } => {
                if let Some(d) = self.snap.devices.iter_mut().find(|d| d.key == *key) {
                    d.alias = alias.trim().chars().take(48).collect();
                }
            }
            Command::SetDeviceLowOverride { key, threshold } => {
                if let Some(d) = self.snap.devices.iter_mut().find(|d| d.key == *key) {
                    d.low_override = *threshold;
                }
            }
            Command::ForgetDevice { key } => {
                self.snap.devices.retain(|d| d.key != *key);
                if self.expanded_device.as_deref() == Some(key.as_str()) {
                    self.expanded_device = None;
                }
            }
            Command::ClearHistory => {
                self.history.clear();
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

    fn render_toggle_body(&self, id: String, on: bool, t: AppleTheme) -> gpui::Stateful<gpui::Div> {
        let p = self.toggle_progress(&id, on);
        let track_col = mix_hsla(t.toggle_off, rgb(0x30D158).into(), p);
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
            .py(px(11.0))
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
    // 自绘无边框标题栏（右上角 3 键完整顶满 top=0 与 right=0）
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
    // 侧边栏（5 页导航 + 物理弹簧滑行胶囊 + 纯图标底部按钮）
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
        let nav_pos = self.nav_spring.value.clamp(0.0, (Tab::ALL.len() - 1) as f32);

        let mut nav = div()
            .relative()
            .mx(px(12.0))
            .flex()
            .flex_col()
            .gap(px(NAV_GAP))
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
    // 任务栏实时预览（直接渲染当前 6 款标志性风格 + 专属精密图标 + 实时时钟）
    // -----------------------------------------------------------------------

    fn render_live_stage(
        &self,
        show_style_shortcut: bool,
        force_charge_blend: Option<f32>,
        t: AppleTheme,
        cx: &mut Context<Self>,
    ) -> impl IntoElement {
        let bar_light = self.snap.effective_light;
        let bar_bg: Hsla = if bar_light { rgba(0xF8FAFCDE).into() } else { rgba(0x161922DD).into() };
        let bar_cutout: Hsla = if bar_light { rgb(0xF3F5F9).into() } else { rgb(0x1A1D26).into() };
        let bar_border: Hsla = if bar_light { rgba(0xFFFFFFB8).into() } else { rgba(0xFFFFFF1E).into() };
        let bar_fg: Hsla = if bar_light { rgb(0x16181D).into() } else { rgb(0xF8FAFC).into() };
        let bar_charge: Hsla = if bar_light { rgb(0x1E8E3E).into() } else { rgb(0x30D158).into() };
        let bar_low: Hsla = if bar_light { rgb(0xD70015).into() } else { rgb(0xFF453A).into() };
        let pulse = self.pulse_factor();
        let time_s = self.anim_time_s();
        let (clock_hm, clock_ymd) = local_clock_strings();

        let sample_devices: Vec<(Form, Option<u8>, bool, bool)> = if self.snap.devices.is_empty() {
            vec![
                (Form::Mouse, Some(84), false, false),
                (Form::Keyboard, Some(64), false, false),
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

        let h_shift = (self.h_slider_spring.value * 0.45).clamp(-48.0, 48.0);
        let v_shift = (self.v_slider_spring.value * 0.4).clamp(-6.0, 6.0);

        let mut pill = div()
            .ml(px(h_shift.max(0.0)))
            .mr(px((-h_shift).max(0.0)))
            .mt(px(v_shift.max(0.0)))
            .mb(px((-v_shift).max(0.0)))
            .px(px(11.0))
            .py(px(5.0))
            .rounded(px(8.0))
            .bg(if bar_light { rgba(0x0F172A0D) } else { rgba(0xFFFFFF14) })
            .border_1()
            .border_color(if bar_light { rgba(0x0F172A16) } else { rgba(0xFFFFFF22) })
            .flex()
            .items_center()
            .gap(px(10.0));

        for (form, pct, chg, low) in sample_devices {
            let cb = force_charge_blend.unwrap_or(if chg { 1.0 } else { 0.0 });
            let eff_chg = cb > 0.45;
            let accent = if eff_chg { bar_charge } else if low { bar_low } else { bar_fg };
            if self.snap.cfg.gauge == GaugeStyle::Text {
                let mut item = div().flex().items_center().gap(px(4.5));
                item = item.child(vectors::form_icon(form, 15.0, bar_fg));
                if eff_chg {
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
                pill = pill.child(vectors::styled_gauge(GaugeRender {
                    style: self.snap.cfg.gauge,
                    form,
                    percent: pct.map(|v| v as f32),
                    charge_blend: cb,
                    plug_shock: self.gallery_shock,
                    low_threshold: self.snap.cfg.low_threshold,
                    time_s,
                    size: 32.0,
                    light_surface: bar_light,
                    cutout_bg: bar_cutout,
                }));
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
            .gap(px(11.0))
            .when(show_style_shortcut, |el| {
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
                        .child(
                            div()
                                .id("btn-jump-styles")
                                .px(px(10.0))
                                .py(px(4.5))
                                .rounded(px(8.0))
                                .bg(t.accent_soft)
                                .border_1()
                                .border_color(t.nav_active_border)
                                .text_size(px(11.5))
                                .font_weight(FontWeight::SEMIBOLD)
                                .text_color(t.accent)
                                .cursor_pointer()
                                .hover(move |s| s.bg(t.accent_glow))
                                .on_click(cx.listener(|this, _, _, cx| this.switch_tab(Tab::Styles, cx)))
                                .child(format!("{} ›", self.snap.cfg.gauge.label())),
                        ),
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
                    .child(
                        div()
                            .absolute()
                            .inset_0()
                            .child(vectors::stage_backdrop(bar_light)),
                    )
                    .child(
                        div()
                            .relative()
                            .w_full()
                            .pt(px(20.0))
                            .px(px(14.0))
                            .pb(px(13.0))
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
            .child(self.render_live_stage(true, None, t, cx));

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
        let pct_text = pct.map(|p| format!("{p}%")).unwrap_or_else(|| "--".into());
        let bar_frac = pct.map(|p| p as f32 / 100.0).unwrap_or(0.0);
        let hero_style = if self.snap.cfg.gauge == GaugeStyle::Text {
            GaugeStyle::Apple
        } else {
            self.snap.cfg.gauge
        };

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
                            .child(vectors::styled_gauge(GaugeRender {
                                style: hero_style,
                                form: d.effective_form(),
                                percent: pct.map(|v| v as f32),
                                charge_blend: if d.charging { 1.0 } else { 0.0 },
                                plug_shock: 0.0,
                                low_threshold: self.snap.cfg.low_threshold,
                                time_s: self.anim_time_s(),
                                size: 60.0,
                                light_surface: !t.dark,
                                cutout_bg: t.card_bg,
                            }))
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
                                    .child(d.display_name().to_string()),
                            )
                            .when(!d.sub_cells.is_empty(), |el| {
                                el.child(
                                    div()
                                        .text_size(px(11.0))
                                        .font_weight(FontWeight::MEDIUM)
                                        .text_color(t.text_secondary)
                                        .child(d.sub_cells.clone()),
                                )
                            })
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
                                    this.renaming_device = None;
                                } else {
                                    this.expanded_device = Some(key_expand.clone());
                                    this.renaming_device = None;
                                    this.history = history::load_all();
                                    this.expand_tween = Tween::new(0.0, 1.0, 200.0);
                                    this.ensure_anim_loop(cx);
                                }
                                cx.notify();
                            }))
                            .child(if is_expanded { "收起" } else { "管理" }),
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

            let now_unix = SystemTime::now()
                .duration_since(UNIX_EPOCH)
                .map(|dur| dur.as_secs())
                .unwrap_or(0);
            let win_secs = if self.history_7d { 7 * 24 * 3600 } else { 24 * 3600 };
            let hist_pts = self.history.get(&d.key).map(|v| v.as_slice()).unwrap_or(&[]);
            let sum = history::summarize(hist_pts, now_unix, win_secs, d.charging);
            let est_label = sum.est_hours_left.map(|hrs| {
                if hrs >= 24.0 {
                    format!("预计续航 {:.0} 天 {:.0} 时", (hrs / 24.0).floor(), hrs % 24.0)
                } else {
                    format!("预计续航 {:.1} 小时", hrs)
                }
            });

            // 1. 迷你 24h / 7d 矢量电量趋势图 + 续航估算
            let hist_box = div()
                .w_full()
                .p(px(10.0))
                .rounded(px(10.0))
                .bg(t.window_bg)
                .border_1()
                .border_color(t.divider)
                .flex()
                .flex_col()
                .gap(px(6.0))
                .child(
                    div()
                        .flex()
                        .items_center()
                        .justify_between()
                        .child(
                            div()
                                .flex()
                                .items_center()
                                .gap(px(8.0))
                                .child(
                                    div()
                                        .text_size(px(11.0))
                                        .font_weight(FontWeight::SEMIBOLD)
                                        .text_color(t.text_secondary)
                                        .child(if sum.points.is_empty() {
                                            "电量趋势 · 采集中".to_string()
                                        } else if let (Some(mn), Some(mx)) = (sum.min_pct, sum.max_pct) {
                                            format!("电量趋势 · {mn}%–{mx}%")
                                        } else {
                                            "电量趋势".to_string()
                                        }),
                                )
                                .when_some(est_label, |el, s| {
                                    el.child(
                                        div()
                                            .px(px(6.0))
                                            .py(px(1.0))
                                            .rounded(px(5.0))
                                            .bg(t.accent_soft)
                                            .text_size(px(10.0))
                                            .font_weight(FontWeight::MEDIUM)
                                            .text_color(t.accent)
                                            .child(s),
                                    )
                                }),
                        )
                        .child(
                            div()
                                .flex()
                                .items_center()
                                .gap(px(4.0))
                                .child(
                                    div()
                                        .id(SharedString::from(format!("hist-24h-{idx}")))
                                        .px(px(6.0))
                                        .py(px(1.5))
                                        .rounded(px(5.0))
                                        .bg(if !self.history_7d { t.accent_soft } else { t.chip_bg })
                                        .text_size(px(10.0))
                                        .font_weight(FontWeight::MEDIUM)
                                        .text_color(if !self.history_7d { t.accent } else { t.text_secondary })
                                        .cursor_pointer()
                                        .on_click(cx.listener(|this, _, _, cx| {
                                            this.history_7d = false;
                                            cx.notify();
                                        }))
                                        .child("24h"),
                                )
                                .child(
                                    div()
                                        .id(SharedString::from(format!("hist-7d-{idx}")))
                                        .px(px(6.0))
                                        .py(px(1.5))
                                        .rounded(px(5.0))
                                        .bg(if self.history_7d { t.accent_soft } else { t.chip_bg })
                                        .text_size(px(10.0))
                                        .font_weight(FontWeight::MEDIUM)
                                        .text_color(if self.history_7d { t.accent } else { t.text_secondary })
                                        .cursor_pointer()
                                        .on_click(cx.listener(|this, _, _, cx| {
                                            this.history_7d = true;
                                            cx.notify();
                                        }))
                                        .child("7天"),
                                ),
                        ),
                )
                .child(vectors::battery_sparkline(
                    sum.points,
                    now_unix,
                    win_secs,
                    t.accent,
                    t.green_bright,
                    t.divider,
                ));

            // 2. 自定义设备名称（内联键盘重命名 + 重置）
            let is_renaming = self.renaming_device.as_deref() == Some(key.as_str());
            let k_ren_start = key.clone();
            let k_ren_save = key.clone();
            let k_ren_reset = key.clone();
            let init_alias = d.display_name().to_string();
            let has_alias = !d.alias.trim().is_empty();
            let rename_row = div()
                .flex()
                .items_center()
                .justify_between()
                .gap(px(6.0))
                .child(
                    div()
                        .text_size(px(11.0))
                        .font_weight(FontWeight::MEDIUM)
                        .text_color(t.text_secondary)
                        .child("名称"),
                )
                .child(if is_renaming {
                    div()
                        .flex_1()
                        .flex()
                        .items_center()
                        .justify_end()
                        .gap(px(6.0))
                        .child(
                            div()
                                .flex_1()
                                .px(px(8.0))
                                .py(px(3.5))
                                .rounded(px(6.0))
                                .bg(t.window_bg)
                                .border_1()
                                .border_color(t.accent)
                                .text_size(px(11.5))
                                .text_color(t.text_primary)
                                .child(format!("{}|", self.rename_buf)),
                        )
                        .child(
                            div()
                                .id(SharedString::from(format!("ren-ok-{idx}")))
                                .px(px(8.0))
                                .py(px(3.5))
                                .rounded(px(6.0))
                                .bg(t.accent)
                                .text_size(px(11.0))
                                .font_weight(FontWeight::MEDIUM)
                                .text_color(rgb(0xFFFFFF))
                                .cursor_pointer()
                                .on_click(cx.listener(move |this, _, _, cx| {
                                    let next = this.rename_buf.trim().to_string();
                                    this.renaming_device = None;
                                    this.dispatch(
                                        Command::SetDeviceAlias { key: k_ren_save.clone(), alias: next },
                                        cx,
                                    );
                                }))
                                .child("保存"),
                        )
                        .into_any_element()
                } else {
                    div()
                        .flex()
                        .items_center()
                        .gap(px(6.0))
                        .child(
                            div()
                                .id(SharedString::from(format!("ren-edit-{idx}")))
                                .px(px(8.0))
                                .py(px(3.5))
                                .rounded(px(6.0))
                                .bg(t.chip_bg)
                                .text_size(px(11.0))
                                .font_weight(FontWeight::MEDIUM)
                                .text_color(t.text_primary)
                                .cursor_pointer()
                                .hover(move |s| s.bg(t.hover_bg))
                                .on_click(cx.listener(move |this, _, window, cx| {
                                    this.renaming_device = Some(k_ren_start.clone());
                                    this.rename_buf = init_alias.clone();
                                    this.focus_handle.focus(window);
                                    cx.notify();
                                }))
                                .child("重命名"),
                        )
                        .when(has_alias, |el| {
                            el.child(
                                div()
                                    .id(SharedString::from(format!("ren-rst-{idx}")))
                                    .px(px(7.0))
                                    .py(px(3.5))
                                    .rounded(px(6.0))
                                    .bg(t.accent_soft)
                                    .text_size(px(11.0))
                                    .text_color(t.accent)
                                    .cursor_pointer()
                                    .on_click(cx.listener(move |this, _, _, cx| {
                                        this.dispatch(
                                            Command::SetDeviceAlias {
                                                key: k_ren_reset.clone(),
                                                alias: String::new(),
                                            },
                                            cx,
                                        );
                                    }))
                                    .child("恢复"),
                            )
                        })
                        .into_any_element()
                });

            // 3. 单设备独立低电量阈值（默认 / 关 / 10% / 15% / 20% / 30%）
            let mut low_pills = div().flex().items_center().flex_wrap().gap(px(4.0));
            for (opt, lbl) in [
                (None, "默认"),
                (Some(0u8), "关闭"),
                (Some(10), "10%"),
                (Some(15), "15%"),
                (Some(20), "20%"),
                (Some(30), "30%"),
            ] {
                let active = d.low_override == opt;
                let k_low = key.clone();
                low_pills = low_pills.child(
                    div()
                        .id(SharedString::from(format!("dev-low-{idx}-{lbl}")))
                        .px(px(6.5))
                        .py(px(2.5))
                        .rounded(px(6.0))
                        .bg(if active { t.accent_soft } else { t.window_bg })
                        .border_1()
                        .border_color(if active { t.accent } else { t.card_border })
                        .text_size(px(10.5))
                        .font_weight(FontWeight::MEDIUM)
                        .text_color(if active { t.accent } else { t.text_secondary })
                        .cursor_pointer()
                        .on_click(cx.listener(move |this, _, _, cx| {
                            this.dispatch(
                                Command::SetDeviceLowOverride { key: k_low.clone(), threshold: opt },
                                cx,
                            );
                        }))
                        .child(lbl),
                );
            }
            let low_row = div()
                .flex()
                .items_center()
                .justify_between()
                .gap(px(6.0))
                .child(
                    div()
                        .text_size(px(11.0))
                        .font_weight(FontWeight::MEDIUM)
                        .text_color(t.text_secondary)
                        .child("低电提醒"),
                )
                .child(low_pills);

            let k_forget = key.clone();
            card = card.child(
                div()
                    .pt(px(10.0 + (1.0 - expand_p) * 6.0))
                    .opacity(0.2 + 0.8 * expand_p)
                    .border_t_1()
                    .border_color(t.divider)
                    .flex()
                    .flex_col()
                    .gap(px(9.0))
                    .when(self.snap.cfg.record_history, |el| el.child(hist_box))
                    .child(rename_row)
                    .child(low_row)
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
    // Tab 2: 风格（纯净独立画廊页 — 直接真实反映当前已连接设备状态，平时静止 · 充电即动）
    // -----------------------------------------------------------------------

    /// 获取风格画廊要展示的真实设备列表（最多 2 台；优先已显示设备，无设备时回退为两台非充电示意）。
    fn gallery_preview_devices(&self) -> Vec<(Form, Option<u8>, bool)> {
        let mut real: Vec<(Form, Option<u8>, bool)> = self
            .snap
            .devices
            .iter()
            .filter(|d| d.shown)
            .take(2)
            .map(|d| (d.effective_form(), self.animated_pct(d), d.charging))
            .collect();
        if real.is_empty() {
            real = self
                .snap
                .devices
                .iter()
                .take(2)
                .map(|d| (d.effective_form(), self.animated_pct(d), d.charging))
                .collect();
        }
        if real.is_empty() {
            vec![
                (Form::Mouse, Some(84), false),
                (Form::Keyboard, Some(64), false),
            ]
        } else {
            real
        }
    }

    fn render_styles_page(&self, t: AppleTheme, cx: &mut Context<Self>) -> impl IntoElement {
        let current = self.snap.cfg.gauge;
        let time_s = self.anim_time_s();
        let preview_devs = self.gallery_preview_devices();

        // 2 列 × 3 行 6 款标志性风格画廊卡片（直接呈现当前真实设备的电量与充电状态）
        let mut grid = div().flex().flex_col().gap(px(12.0));
        for pair in GaugeStyle::RINGS.chunks(2) {
            let mut row = div().w_full().flex().gap(px(12.0));
            for &st in pair {
                row = row.child(self.render_style_gallery_card(
                    st,
                    current == st,
                    &preview_devs,
                    time_s,
                    t,
                    cx,
                ));
            }
            grid = grid.child(row);
        }

        // 底部紧凑「文字条」模式切换卡（同步展示当前真实设备状态）
        let text_active = current == GaugeStyle::Text;
        let mut text_items = div().flex().items_center().gap(px(14.0));
        for &(form, pct, chg) in &preview_devs {
            let low = !chg && pct.is_some_and(|p| p <= self.snap.cfg.low_threshold);
            let txt_col = if chg {
                t.green
            } else if low {
                t.red
            } else {
                t.text_primary
            };
            text_items = text_items.child(
                div()
                    .flex()
                    .items_center()
                    .gap(px(4.5))
                    .child(vectors::form_icon(form, 16.0, t.text_primary))
                    .when(chg, |el| el.child(vectors::bolt_icon(7.5, 11.5, t.green)))
                    .child(
                        div()
                            .text_size(px(13.0))
                            .font_weight(FontWeight::BOLD)
                            .text_color(txt_col)
                            .child(pct.map(|p| format!("{p}%")).unwrap_or_else(|| "--".into())),
                    ),
            );
        }
        let text_card = div()
            .id("style-card-text")
            .w_full()
            .px(px(16.0))
            .py(px(12.0))
            .rounded(px(14.0))
            .bg(if text_active {
                mix_hsla(t.card_bg, t.accent, if t.dark { 0.14 } else { 0.06 })
            } else {
                t.card_bg
            })
            .border_2()
            .border_color(if text_active { t.accent } else { t.card_border })
            .shadow(Self::card_shadow(t))
            .when(!text_active, |el| el.hover(move |s| s.border_color(t.card_hover_border)))
            .flex()
            .items_center()
            .justify_between()
            .cursor_pointer()
            .on_click(cx.listener(|this, _, _, cx| this.select_style(GaugeStyle::Text, cx)))
            .child(
                div()
                    .flex()
                    .items_center()
                    .gap(px(10.0))
                    .child(div().size(px(8.0)).rounded(px(4.0)).bg(t.text_secondary))
                    .child(
                        div()
                            .text_size(px(13.5))
                            .font_weight(FontWeight::SEMIBOLD)
                            .text_color(if text_active { t.accent } else { t.text_primary })
                            .child("文字条"),
                    ),
            )
            .child(text_items);

        div()
            .flex()
            .flex_col()
            .gap(px(12.0))
            .child(self.page_title("风格", t))
            .child(self.render_live_stage(false, None, t, cx))
            .child(grid)
            .child(text_card)
    }

    fn render_style_gallery_card(
        &self,
        st: GaugeStyle,
        active: bool,
        devices: &[(Form, Option<u8>, bool)],
        time_s: f32,
        t: AppleTheme,
        cx: &mut Context<Self>,
    ) -> impl IntoElement {
        let card_shock = if active { self.gallery_shock } else { 0.0 };

        // 全部 6 套风格舞台均自然适配浅/深主题（Nothing 浅色为清爽透明灰白舞台，深色为深炭黑舞台）
        let (dot_col, stage_bg, cutout_bg): (Hsla, Hsla, Hsla) = match st {
            GaugeStyle::Optical => (
                rgb(0x38BDF8).into(),
                if t.dark { rgb(0x161923).into() } else { rgb(0xEEF3FA).into() },
                if t.dark { rgb(0x161923).into() } else { rgb(0xEEF3FA).into() },
            ),
            GaugeStyle::Apple => (
                if t.dark { rgb(0xF5F5F7).into() } else { rgb(0x1D1D1F).into() },
                if t.dark { rgb(0x181B24).into() } else { rgb(0xF3F6FA).into() },
                if t.dark { rgb(0x252834).into() } else { rgb(0xFFFFFF).into() },
            ),
            GaugeStyle::Google => (
                if t.dark { rgb(0xE2E5EC).into() } else { rgb(0x262930).into() },
                if t.dark { rgb(0x181A20).into() } else { rgb(0xF1F3F6).into() },
                if t.dark { rgb(0x181A20).into() } else { rgb(0xF1F3F6).into() },
            ),
            GaugeStyle::Nothing => (
                rgb(0xD71921).into(),
                if t.dark { rgb(0x14151A).into() } else { rgb(0xF2F3F7).into() },
                if t.dark { rgb(0x14151A).into() } else { rgb(0xF2F3F7).into() },
            ),
            GaugeStyle::Fluent => (
                rgb(0x0078D4).into(),
                if t.dark { rgb(0x191C26).into() } else { rgb(0xF3F6FB).into() },
                if t.dark { rgb(0x20242F).into() } else { rgb(0xFFFFFF).into() },
            ),
            GaugeStyle::Linear | GaugeStyle::Text => (
                rgb(0x818CF8).into(),
                if t.dark { rgb(0x111216).into() } else { rgb(0xFAFAFC).into() },
                if t.dark { rgb(0x111216).into() } else { rgb(0xFAFAFC).into() },
            ),
        };

        let make_ring = |form: Form, pct: Option<u8>, charging: bool| {
            let ring = vectors::styled_gauge(GaugeRender {
                style: st,
                form,
                percent: pct.map(|v| v as f32),
                charge_blend: if charging { 1.0 } else { 0.0 },
                plug_shock: if charging { card_shock } else { 0.0 },
                low_threshold: self.snap.cfg.low_threshold,
                time_s: if charging { time_s } else { 0.0 },
                size: 88.0,
                light_surface: !t.dark,
                cutout_bg,
            });
            if st == GaugeStyle::Apple {
                div()
                    .p(px(7.0))
                    .rounded(px(23.0))
                    .bg(if t.dark { rgba(0x2C2C36BB) } else { rgba(0xFFFFFFE6) })
                    .border_1()
                    .border_color(if t.dark { rgba(0xFFFFFF22) } else { rgba(0xFFFFFFF5) })
                    .shadow(Self::thumb_shadow())
                    .child(ring)
                    .into_any_element()
            } else {
                ring.into_any_element()
            }
        };

        let card_bg: Hsla = if active {
            mix_hsla(t.card_bg, t.accent, if t.dark { 0.12 } else { 0.05 })
        } else {
            t.card_bg
        };

        let mut rings_row = div()
            .relative()
            .w_full()
            .flex()
            .items_center()
            .justify_around();
        for &(form, pct, chg) in devices {
            rings_row = rings_row.child(make_ring(form, pct, chg));
        }

        div()
            .id(SharedString::from(format!("gallery-{}", st.code())))
            .flex_1()
            .p(px(13.0))
            .rounded(px(16.0))
            .bg(card_bg)
            .border_2()
            .border_color(if active { t.accent } else { t.card_border })
            .shadow(Self::card_shadow(t))
            .when(!active, |el| el.hover(move |s| s.border_color(t.card_hover_border)))
            .cursor_pointer()
            .on_click(cx.listener(move |this, _, _, cx| {
                this.select_style(st, cx);
            }))
            .flex()
            .flex_col()
            .gap(px(10.0))
            .child(
                div()
                    .flex()
                    .items_center()
                    .justify_between()
                    .child(
                        div()
                            .flex()
                            .items_center()
                            .gap(px(7.0))
                            .child(div().size(px(8.0)).rounded(px(4.0)).bg(dot_col))
                            .child(
                                div()
                                    .text_size(px(13.5))
                                    .font_weight(FontWeight::BOLD)
                                    .text_color(if active { t.accent } else { t.text_primary })
                                    .child(st.label()),
                            )
                            .child(
                                div()
                                    .text_size(px(11.0))
                                    .text_color(t.text_muted)
                                    .child(st.brand()),
                            ),
                    )
                    .when(active, |el| {
                        el.child(div().size(px(8.0)).rounded(px(4.0)).bg(t.accent))
                    }),
            )
            .child(
                div()
                    .relative()
                    .w_full()
                    .py(px(13.0))
                    .px(px(10.0))
                    .rounded(px(12.0))
                    .overflow_hidden()
                    .bg(stage_bg)
                    .border_1()
                    .border_color(t.divider)
                    .child(
                        div()
                            .absolute()
                            .inset_0()
                            .child(vectors::style_stage_backdrop(st, t.dark)),
                    )
                    .child(rings_row),
            )
    }

    // -----------------------------------------------------------------------
    // Tab 3: 外观（专注任务栏主题、停靠位置、阈值与可拖拽偏移滑块，一屏完整呈现）
    // -----------------------------------------------------------------------

    fn render_appearance_page(&self, t: AppleTheme, cx: &mut Context<Self>) -> impl IntoElement {
        let cfg = &self.snap.cfg;
        let (h_off, v_off) = (cfg.h_offset, cfg.v_offset);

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
                "多显示器任务栏",
                self.pill_toggle(
                    "toggle-multi-mon",
                    cfg.multi_monitor,
                    t,
                    |this, _, cx| {
                        let next = !this.snap.cfg.multi_monitor;
                        this.dispatch(Command::SetMultiMonitor(next), cx);
                    },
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
            .gap(px(14.0))
            .child(self.page_title("外观", t))
            .child(self.render_live_stage(false, None, t, cx))
            .child(settings_card)
    }

    // -----------------------------------------------------------------------
    // Tab 4: 性能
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
                "充满电提醒",
                self.pill_toggle(
                    "toggle-full-notify",
                    cfg.full_notify,
                    t,
                    |this, _, cx| {
                        let next = !this.snap.cfg.full_notify;
                        this.dispatch(Command::SetFullNotify(next), cx);
                    },
                    cx,
                ),
                t,
            ))
            .child(self.divider(t))
            .child(self.setting_row(
                "未知设备自动识别",
                self.pill_toggle(
                    "toggle-auto-detect",
                    cfg.auto_detect,
                    t,
                    |this, _, cx| {
                        let next = !this.snap.cfg.auto_detect;
                        this.dispatch(Command::SetAutoDetect(next), cx);
                    },
                    cx,
                ),
                t,
            ))
            .child(self.divider(t))
            .child(self.setting_row(
                "本地电量历史",
                self.pill_toggle(
                    "toggle-rec-hist",
                    cfg.record_history,
                    t,
                    |this, _, cx| {
                        let next = !this.snap.cfg.record_history;
                        this.dispatch(Command::SetRecordHistory(next), cx);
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
    // Tab 5: 关于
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
                                        .child(d.display_name().to_string()),
                                )
                                .when(!d.sub_cells.is_empty(), |el| {
                                    el.child(
                                        div()
                                            .px(px(6.5))
                                            .py(px(1.5))
                                            .rounded(px(5.0))
                                            .bg(t.accent_soft)
                                            .text_size(px(10.5))
                                            .text_color(t.accent)
                                            .child(d.sub_cells.clone()),
                                    )
                                })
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
                            .id("btn-about-dump")
                            .px(px(14.0))
                            .py(px(8.0))
                            .rounded(px(9.0))
                            .bg(t.card_bg)
                            .border_1()
                            .border_color(t.card_border)
                            .shadow(Self::thumb_shadow())
                            .text_size(px(12.5))
                            .font_weight(FontWeight::MEDIUM)
                            .text_color(t.text_primary)
                            .cursor_pointer()
                            .hover(move |s| s.border_color(t.accent))
                            .on_click(cx.listener(|this, _, _, cx| {
                                this.export_diagnostics();
                                cx.notify();
                            }))
                            .child("导出诊断"),
                    )
                    .child(
                        div()
                            .id("btn-about-clear-hist")
                            .px(px(14.0))
                            .py(px(8.0))
                            .rounded(px(9.0))
                            .bg(t.card_bg)
                            .border_1()
                            .border_color(t.card_border)
                            .shadow(Self::thumb_shadow())
                            .text_size(px(12.5))
                            .font_weight(FontWeight::MEDIUM)
                            .text_color(t.text_secondary)
                            .cursor_pointer()
                            .hover(move |s| s.border_color(t.card_hover_border))
                            .on_click(cx.listener(|this, _, _, cx| {
                                this.dispatch(Command::ClearHistory, cx);
                                this.diag_notice = Some("已清空本地电量历史".into());
                            }))
                            .child("清空历史"),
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
            .when_some(self.diag_notice.clone(), |el, note| {
                el.child(
                    div()
                        .px(px(12.0))
                        .py(px(7.0))
                        .rounded(px(8.0))
                        .bg(t.green_soft)
                        .text_size(px(11.5))
                        .font_weight(FontWeight::MEDIUM)
                        .text_color(t.green)
                        .child(note),
                )
            })
    }

    fn export_diagnostics(&mut self) {
        use std::os::windows::process::CommandExt;
        const CREATE_NO_WINDOW: u32 = 0x0800_0000;
        let Ok(exe) = std::env::current_exe() else {
            self.diag_notice = Some("无法定位程序目录".into());
            return;
        };
        let daemon = exe.with_file_name("WirelessMonitor.exe");
        let out = exe.with_file_name("WirelessMonitor-diag.txt");
        let status = std::process::Command::new(&daemon)
            .args(["--dump", &out.to_string_lossy()])
            .creation_flags(CREATE_NO_WINDOW)
            .status();
        self.diag_notice = match status {
            Ok(s) if s.success() => Some(format!("已导出至 {}", out.display())),
            _ => Some("导出失败，请确认 WirelessMonitor.exe 在同目录".into()),
        };
    }

    fn handle_rename_key(&mut self, ev: &KeyDownEvent, cx: &mut Context<Self>) {
        let Some(key) = self.renaming_device.clone() else {
            return;
        };
        match ev.keystroke.key.as_str() {
            "enter" => {
                let next = self.rename_buf.trim().to_string();
                self.renaming_device = None;
                self.dispatch(Command::SetDeviceAlias { key, alias: next }, cx);
            }
            "escape" => {
                self.renaming_device = None;
                cx.notify();
            }
            "backspace" => {
                self.rename_buf.pop();
                cx.notify();
            }
            _ => {
                if let Some(ch) = &ev.keystroke.key_char {
                    if !ch.chars().any(char::is_control) && self.rename_buf.chars().count() < 48 {
                        self.rename_buf.push_str(ch);
                        cx.notify();
                    }
                }
            }
        }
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
            Tab::Styles => self.render_styles_page(t, cx).into_any_element(),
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
                            .track_focus(&self.focus_handle)
                            .on_key_down(cx.listener(|this, ev: &KeyDownEvent, _, cx| {
                                this.handle_rename_key(ev, cx);
                            }))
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
