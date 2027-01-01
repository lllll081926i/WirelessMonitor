//! WirelessMonitor 守护进程：极轻后台 + 任务栏挂件 + 事件驱动调度 + IPC 服务端。
//!
//! - 平时只运行本进程（~3–5 MB RAM，0 GPU / 0 显存，接近 0% CPU）；
//! - 右键点击任务栏挂件 → 按需拉起原生 GPUI 设置中心（`WirelessMonitorSettings.exe`）；
//! - 左键点击任务栏挂件 → 极简 3 项快捷菜单（打开设置中心 / 立即刷新 / 退出）。

#![windows_subsystem = "windows"]

mod discovery;
mod drivers;
mod hid;
mod ipc_server;
mod plugins;
mod poller;
mod proto;
mod render;
mod sys;
mod tray;
mod widget;

use std::collections::HashMap;
use std::ffi::c_void;
use std::sync::Arc;
use std::time::{Duration, Instant, SystemTime, UNIX_EPOCH};

use windows_sys::Win32::Devices::Bluetooth::{
    GUID_BLUETOOTHLE_DEVICE_INTERFACE, GUID_BTHPORT_DEVICE_INTERFACE,
};
use windows_sys::Win32::Devices::HumanInterfaceDevice::GUID_DEVINTERFACE_HID;
use windows_sys::Win32::Foundation::{
    GetLastError, ERROR_ALREADY_EXISTS, HWND, LPARAM, WPARAM,
};
use windows_sys::Win32::System::LibraryLoader::GetModuleHandleW;
use windows_sys::Win32::System::Power::{
    RegisterSuspendResumeNotification, UnregisterSuspendResumeNotification,
};
use windows_sys::Win32::System::Threading::CreateMutexW;
use windows_sys::Win32::UI::HiDpi::{
    SetProcessDpiAwarenessContext, DPI_AWARENESS_CONTEXT_PER_MONITOR_AWARE_V2,
};
use windows_sys::Win32::UI::Input::Ime::ImmDisableIME;
use windows_sys::Win32::UI::WindowsAndMessaging::{
    CreateWindowExW, DefWindowProcW, DestroyWindow, DispatchMessageW, FindWindowW, GetMessageW,
    GetWindowLongPtrW, KillTimer, PostMessageW, PostQuitMessage, RegisterClassExW,
    RegisterDeviceNotificationW, RegisterWindowMessageW, SetTimer, SetWindowLongPtrW,
    TranslateMessage, UnregisterDeviceNotification, DBT_DEVICEARRIVAL, DBT_DEVICEREMOVECOMPLETE,
    DBT_DEVNODES_CHANGED, DBT_DEVTYP_DEVICEINTERFACE, DEVICE_NOTIFY_WINDOW_HANDLE,
    DEV_BROADCAST_DEVICEINTERFACE_W, GWL_USERDATA, MSG, PBT_APMPOWERSTATUSCHANGE,
    PBT_APMRESUMEAUTOMATIC, WM_APP, WM_CLOSE, WM_DESTROY, WM_DEVICECHANGE, WM_DISPLAYCHANGE,
    WM_INPUT, WM_POWERBROADCAST, WM_SETTINGCHANGE, WM_TIMER, WNDCLASSEXW, WS_EX_TOOLWINDOW,
    WS_POPUP,
};

use wmon_core::config::{DeviceRecord, Store, MAX_SHOWN_LIMIT};
use wmon_core::history::HistoryRecorder;
use wmon_core::ipc::{Command, StateSnapshot};
use wmon_core::{Kind, Link, PerfProfile};

use discovery::PolledDevice;
use ipc_server::IpcHub;
use poller::{Poller, Request, Scope};
use sys::wide;
use tray::{QuickAction, Tray};
use widget::{CreateParams, TaskbarInfo, WidgetItem};

const WM_TRAY_CALLBACK: u32 = WM_APP + 1;
const WM_WIDGET_LEFT: u32 = WM_APP + 2;
const WM_WIDGET_RIGHT: u32 = WM_APP + 3;
const WM_POLL_DONE: u32 = WM_APP + 4;
const WM_IPC_CMD: u32 = WM_APP + 5;
const WM_SHELL_EVENT: u32 = WM_APP + 6;

const TIMER_SCHED: usize = 1;
const TIMER_SAVE_OFFSET: usize = 6;
const TIMER_HOTPLUG_FAST: usize = 2;
const TIMER_HOTPLUG_SLOW: usize = 3;
const TIMER_INPUT: usize = 4;
const TIMER_SHELL_SYNC: usize = 5;

const WND_CLASS: &str = "WirelessMonitorDaemonWnd";

struct App {
    hwnd: HWND,
    poller: Poller,
    ipc: Arc<IpcHub>,
    store: Store,
    history: HistoryRecorder,
    tray: Tray,
    taskbar: TaskbarInfo,
    taskbar_created_msg: u32,
    light: bool,
    on_battery: bool,
    has_gamepads: bool,
    last_full_poll: Instant,
    last_vendor_poll: Instant,
    last_gamepad_poll: Instant,
    last_bt_poll: Instant,
    last_poll_ms: u32,
    last_wake_poll: Option<Instant>,
    wake_wanted: u8,
    wake_registered: u8,
    wake_activity: u8,
    hotplug_armed: bool,
    menu_open: bool,
    low_stage: HashMap<String, usize>,
    /// 记录充电设备是否已发过「充满提醒」（启动时已满电不误报）。
    full_notified: HashMap<String, bool>,
    seen_initial_poll: bool,
}

impl App {
    fn effective_perf(&self) -> PerfProfile {
        if self.store.cfg.auto_eco_battery && self.on_battery {
            PerfProfile::Eco
        } else {
            self.store.cfg.perf_profile
        }
    }

    fn sort_devices(&mut self) {
        self.store.devices.sort_by(|a, b| {
            (!a.online)
                .cmp(&(!b.online))
                .then_with(|| a.kind.order().cmp(&b.kind.order()))
                .then_with(|| a.name.cmp(&b.name))
        });
    }

    /// 供任务栏显示的设备切片（在线/缓存的非手柄已勾选设备 + 在线已勾选手柄，遵守 `max_shown`）。
    fn visible_devices(&self) -> Vec<&DeviceRecord> {
        wmon_core::config::visible_devices(&self.store.devices, self.store.cfg.max_shown).collect()
    }

    fn make_tooltip(&self) -> String {
        let vis = self.visible_devices();
        if self.store.devices.is_empty() {
            return "未发现无线设备 · 左键打开快捷菜单，右键打开设置中心".into();
        }
        if vis.is_empty() {
            return "暂无显示设备 · 右键打开设置中心".into();
        }
        let mut lines = Vec::with_capacity(vis.len());
        for d in vis {
            let pct = d.percent.map(|p| format!("{p}%")).unwrap_or_else(|| "未读到".into());
            let mut line = format!("{}：{}", d.display_name(), pct);
            if !d.sub_cells.is_empty() {
                line.push_str(&format!(" ({})", d.sub_cells));
            }
            if d.charging {
                line.push_str(if d.percent == Some(100) { " · 已充满" } else { " · 充电中" });
            }
            if d.asleep || !d.online {
                line.push_str("（休眠缓存）");
            }
            line.push_str(&format!(" [{}]", d.link.label()));
            lines.push(line);
        }
        lines.join("\n")
    }

    fn snapshot(&self) -> StateSnapshot {
        StateSnapshot {
            cfg: self.store.cfg.clone(),
            autostart: sys::autostart_enabled(),
            effective_light: self.light,
            effective_perf: self.effective_perf(),
            on_battery: self.on_battery,
            last_poll_ms: self.last_poll_ms,
            daemon_mem_kb: sys::current_memory_kb(),
            version: env!("CARGO_PKG_VERSION").to_string(),
            devices: self.store.devices.clone(),
        }
    }

    fn push_ipc(&self) {
        self.ipc.broadcast(&self.snapshot());
    }

    fn redraw(&mut self) {
        let tip = self.make_tooltip();
        let thresh = self.store.cfg.low_threshold;
        let vis = self.visible_devices();

        if widget::alive() {
            let items: Vec<WidgetItem> = vis
                .iter()
                .map(|d| WidgetItem {
                    form: d.effective_form(),
                    percent: d.percent,
                    charging: d.charging,
                    asleep: d.asleep || !d.online,
                    low: d.is_low(thresh),
                })
                .collect();
            if items.is_empty() {
                widget::set_items(Vec::new(), tip.clone());
                self.tray.update(&[(
                    stable_id("no-device"),
                    tip,
                    None,
                    false,
                    false,
                    true,
                )]);
            } else {
                widget::set_items(items, tip);
                self.tray.clear();
            }
        } else {
            let mut list: Vec<(u32, String, Option<u8>, bool, bool, bool)> = vis
                .iter()
                .map(|d| {
                    (
                        stable_id(&d.key),
                        format!(
                            "{}：{}",
                            d.display_name(),
                            d.percent.map(|p| format!("{p}%")).unwrap_or_else(|| "?".into())
                        ),
                        d.percent,
                        d.charging,
                        d.is_low(thresh),
                        d.asleep || !d.online,
                    )
                })
                .collect();
            if list.is_empty() {
                list.push((stable_id("no-device"), tip, None, false, false, true));
            }
            self.tray.update(&list);
        }
    }

    fn ensure_widget(&mut self) {
        if !widget::alive() {
            let ok = widget::create(CreateParams {
                notify: self.hwnd,
                left_click_msg: WM_WIDGET_LEFT,
                right_click_msg: WM_WIDGET_RIGHT,
                shell_event_msg: WM_SHELL_EVENT,
                light: self.light,
                anchor: self.store.cfg.anchor,
                h_offset: self.store.cfg.h_offset,
                v_offset: self.store.cfg.v_offset,
                gauge: self.store.cfg.gauge,
                show_percent_charging: self.store.cfg.show_percent_charging,
                multi_monitor: self.store.cfg.multi_monitor,
            });
            if ok {
                self.redraw();
            }
        } else {
            widget::sync_position_and_zorder(false);
        }
    }

    fn apply_config_visuals(&mut self) {
        let new_light = sys::effective_light(self.store.cfg.theme_mode);
        if self.light != new_light {
            self.light = new_light;
            self.tray.set_theme(new_light);
        }
        widget::apply_style(
            self.light,
            self.store.cfg.anchor,
            self.store.cfg.h_offset,
            self.store.cfg.v_offset,
            self.store.cfg.gauge,
            self.store.cfg.show_percent_charging,
            self.store.cfg.multi_monitor,
        );
        self.redraw();
    }

    fn poll_full(&mut self) {
        let now = Instant::now();
        self.last_full_poll = now;
        self.last_vendor_poll = now;
        self.last_gamepad_poll = now;
        self.last_bt_poll = now;
        self.poller.request(Request::Poll(Scope::Full));
    }

    /// 吸收轮询快照：核心抗抖动充电状态机所在。
    ///
    /// 关键修复：
    /// - 鼠标/键盘单次休眠或超时**保留**原有的 `percent` 与 `charging`，绝不把充电态冲成 `false`；
    /// - 仅当收到真实有效读数 `Some(p)` 或物理从有线切回 2.4G（无充电位协议）时才更新 `charging`。
    fn accept_snapshot(&mut self, snap: poller::Snapshot) {
        self.has_gamepads = snap.has_gamepads;
        self.last_poll_ms = snap.elapsed.as_millis().min(u32::MAX as u128) as u32;
        let now_unix = SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .map(|d| d.as_secs())
            .unwrap_or(0);

        let seen = |key: &str| snap.states.iter().any(|s| s.key == key);
        let mut dirty = false;

        // 定向补读只涉及个别插件，不据此判断其他设备是否离线。
        for d in &mut self.store.devices {
            let covered = match snap.scope {
                Scope::Full => true,
                Scope::Gamepads | Scope::ActiveVendors => {
                    d.kind == Kind::Gamepad && !discovery::is_fallback(&d.plugin_id)
                }
                Scope::Bluetooth => d.plugin_id == discovery::BT_ID,
                Scope::Plugins => false,
            };
            if covered && !seen(&d.key) {
                dirty |= d.online || d.charging;
                d.online = false;
                d.charging = false;
            }
        }

        for st in snap.states {
            dirty |= self.merge_device(st, now_unix);
        }

        self.sort_devices();
        self.sync_wake_watch();
        self.check_notifications();
        self.seen_initial_poll = true;
        if dirty {
            self.store.save();
        }
        self.redraw();
        self.push_ipc();
    }

    fn merge_device(&mut self, st: PolledDevice, now_unix: u64) -> bool {
        let fresh_pct = st.reading.as_ref().and_then(|r| r.percent);
        let reading_online = st.reading.as_ref().and_then(|r| r.online);
        let asleep = reading_online == Some(false) || fresh_pct.is_none();
        let note = st
            .reading
            .as_ref()
            .and_then(|r| r.note.clone())
            .unwrap_or_default();
        let sub_cells = st
            .reading
            .as_ref()
            .and_then(|r| r.sub_cells.clone())
            .unwrap_or_default();
        let record_hist = self.store.cfg.record_history;
        let global_low_th = self.store.cfg.low_threshold;

        // 手柄没读到电量 = 已关机离线
        if st.kind == Kind::Gamepad && fresh_pct.is_none() {
            if let Some(d) = self.store.device_mut(&st.key) {
                let changed = d.online || d.charging;
                d.online = false;
                d.charging = false;
                d.asleep = true;
                return changed;
            }
            return false;
        }

        match self.store.device_mut(&st.key) {
            Some(d) => {
                let prev_pct = d.percent;
                let prev_charging = d.charging;
                let prev_online = d.online;
                let prev_link = d.link;

                if let Some(p) = fresh_pct {
                    d.percent = Some(p);
                    if let Some(r) = &st.reading {
                        // 只有拿到真实读数时才更新 charging，彻底杜绝休眠/超时冲掉绿色充电态！
                        d.charging = r.charging;
                    }
                    d.last_seen = now_unix;
                    if record_hist {
                        self.history.record(&d.key, now_unix, p, d.charging);
                    }
                    if let Some(eff_th) = d.effective_low_threshold(global_low_th) {
                        if p >= eff_th.saturating_add(10) {
                            self.low_stage.insert(d.key.clone(), 0);
                        }
                    }
                } else if prev_link == Link::Wired && st.link != Link::Wired {
                    // 拔掉 USB 线退回 2.4G 时立刻清除有线充电态
                    d.charging = false;
                }

                // 若产品名更清晰则更新（避免有线/无线切换丢名字）
                let renamed = !st.name.is_empty() && d.name != st.name;
                let kind_changed = d.kind != st.kind;
                if renamed {
                    d.name = st.name;
                }
                d.kind = st.kind;
                d.link = st.link;
                d.online = !asleep || fresh_pct.is_some();
                d.asleep = asleep;
                d.note = note;
                if !sub_cells.is_empty() {
                    d.sub_cells = sub_cells;
                }

                renamed || kind_changed || d.percent != prev_pct
                    || d.charging != prev_charging
                    || d.online != prev_online
                    || d.link != prev_link
            }
            None => {
                let charging = st.reading.as_ref().map(|r| r.charging).unwrap_or(false);
                if record_hist {
                    if let Some(p) = fresh_pct {
                        self.history.record(&st.key, now_unix, p, charging);
                    }
                }
                self.store.devices.push(DeviceRecord {
                    key: st.key,
                    plugin_id: st.plugin_id,
                    name: st.name,
                    kind: st.kind,
                    link: st.link,
                    percent: fresh_pct,
                    charging,
                    shown: true,
                    last_seen: now_unix,
                    icon: None,
                    online: !asleep || fresh_pct.is_some(),
                    asleep,
                    note,
                    alias: String::new(),
                    low_override: None,
                    sub_cells,
                });
                true
            }
        }
    }

    fn sync_wake_watch(&mut self) {
        let mut wanted = 0u8;
        for d in self.visible_devices() {
            if d.asleep || !d.online {
                wanted |= match d.kind {
                    Kind::Mouse => sys::WAKE_MOUSE,
                    Kind::Keyboard => sys::WAKE_KEYBOARD,
                    _ => 0,
                };
            }
        }
        self.wake_wanted = wanted;
        self.wake_registered = sys::update_wake_watch(self.hwnd, self.wake_registered, wanted);
        self.wake_activity &= wanted;
    }

    fn retry_woken(&mut self) {
        let act = std::mem::take(&mut self.wake_activity);
        let mut ids = Vec::new();
        for d in self.visible_devices() {
            let mask = match d.kind {
                Kind::Mouse => sys::WAKE_MOUSE,
                Kind::Keyboard => sys::WAKE_KEYBOARD,
                _ => 0,
            };
            if (d.asleep || !d.online) && (act & mask != 0) && !ids.contains(&d.plugin_id) {
                ids.push(d.plugin_id.clone());
            }
        }
        if !ids.is_empty() {
            self.last_wake_poll = Some(Instant::now());
            self.poller.request(Request::PollPlugins(ids));
        }
    }

    fn check_notifications(&mut self) {
        let mut low_alerts = Vec::new();
        let mut full_alerts = Vec::new();
        let global_th = self.store.cfg.low_threshold;

        for d in &self.store.devices {
            let Some(p) = d.percent else { continue };
            if !d.shown || !d.online || d.asleep {
                continue;
            }
            // 1. 充满电通知（仅在充电达到 100% 时弹一次，启动即 100% 不误报）
            if d.charging {
                self.low_stage.insert(d.key.clone(), 0);
                if p >= 100 {
                    let already = *self.full_notified.get(&d.key).unwrap_or(&false);
                    if !already {
                        self.full_notified.insert(d.key.clone(), true);
                        if self.store.cfg.full_notify && self.seen_initial_poll {
                            full_alerts.push(d.display_name().to_string());
                        }
                    }
                } else if p <= 95 {
                    self.full_notified.insert(d.key.clone(), false);
                }
                continue;
            } else {
                self.full_notified.insert(d.key.clone(), false);
            }

            // 2. 智能低电量阶梯提醒（支持单设备自定义阈值 + 10% / 5% 紧急追加 + 滞回防抖）
            if !self.store.cfg.low_notify {
                continue;
            }
            let Some(thresh) = d.effective_low_threshold(global_th) else {
                continue;
            };
            let mut stages = vec![thresh];
            if thresh > 10 {
                stages.push(10);
            }
            if thresh > 5 {
                stages.push(5);
            }
            let cur = *self.low_stage.get(&d.key).unwrap_or(&0);
            let mut next = cur;
            while next < stages.len() && p <= stages[next] {
                next += 1;
            }
            if next > cur {
                self.low_stage.insert(d.key.clone(), next);
                low_alerts.push((d.display_name().to_string(), p));
            }
        }
        for (name, pct) in low_alerts {
            self.tray.notify("无线设备电量低", &format!("{name} 剩余 {pct}%，请及时充电。"));
        }
        for name in full_alerts {
            self.tray.notify("设备已充满电", &format!("{name} 电量已达 100%，可以拔下充电线。"));
        }
    }

    /// 性能分级智能调度：按当前档位 + 设备充电/活跃状态动态决定是否下发探测。
    fn scheduler_tick(&mut self) {
        let perf = self.effective_perf();
        let any_charging = self.store.devices.iter().any(|d| d.online && d.charging && !discovery::is_fallback(&d.plugin_id));
        let any_active_vendor = self.store.devices.iter().any(|d| d.online && !d.asleep && !discovery::is_fallback(&d.plugin_id));

        // 1. 用户配置的全量兜底周期
        let full_mins = self.store.cfg.interval_minutes;
        if full_mins > 0 && self.last_full_poll.elapsed() >= Duration::from_secs(full_mins as u64 * 60) {
            self.poll_full();
            return;
        }

        // 2. 活跃/充电中厂商外设轻量刷新（不重枚举 USB，毫秒级确认充电变化）
        if any_charging || any_active_vendor {
            let secs = if any_charging {
                perf.charging_poll_secs()
            } else {
                perf.active_poll_secs()
            };
            if self.last_vendor_poll.elapsed() >= Duration::from_secs(secs) {
                self.last_vendor_poll = Instant::now();
                self.last_gamepad_poll = self.last_vendor_poll;
                self.poller.request(Request::Poll(Scope::ActiveVendors));
            }
        }

        // 3. 手柄探测（仅当检测到手柄 dongle 时执行，平时 0 开销）
        if self.has_gamepads && self.last_gamepad_poll.elapsed() >= Duration::from_secs(perf.gamepad_poll_secs()) {
            self.last_gamepad_poll = Instant::now();
            self.poller.request(Request::Poll(Scope::Gamepads));
        }

        // 4. 蓝牙探测
        let has_bt = self.store.devices.iter().any(|d| d.plugin_id == discovery::BT_ID);
        let bt_secs = if has_bt {
            perf.bt_poll_secs()
        } else {
            perf.bt_poll_secs().max(20)
        };
        if self.last_bt_poll.elapsed() >= Duration::from_secs(bt_secs) {
            self.last_bt_poll = Instant::now();
            self.poller.request(Request::Poll(Scope::Bluetooth));
        }

        // 5. 任务栏健康守护（防 Explorer 重启 / 极端情况掉挂）
        let tb = widget::taskbar_info();
        if tb.hwnd != self.taskbar.hwnd {
            self.taskbar = tb;
            widget::destroy();
            self.tray.clear();
            self.ensure_widget();
        } else if tb != self.taskbar {
            self.taskbar = tb;
            widget::sync_position_and_zorder(true);
        }
    }

    fn handle_command(&mut self, cmd: Command) {
        let mut save = true;
        match cmd {
            Command::SetAnchor(a) => self.store.cfg.anchor = a,
            Command::SetOffset(h, v) => {
                self.store.cfg.h_offset = h.clamp(-200, 200);
                self.store.cfg.v_offset = v.clamp(-32, 32);
                // 拖动期间即时定位，停止 250 ms 后写盘。定时器失败则立即保存。
                save = unsafe { SetTimer(self.hwnd, TIMER_SAVE_OFFSET, 250, None) == 0 };
            }
            Command::SetGauge(g) => self.store.cfg.gauge = g,
            Command::SetMaxShown(n) => {
                self.store.cfg.max_shown = if n == 0 { 0 } else { n.min(MAX_SHOWN_LIMIT) };
            }
            Command::SetTheme(t) => self.store.cfg.theme_mode = t,
            Command::SetPerf(p) => self.store.cfg.perf_profile = p,
            Command::SetAutoEco(b) => self.store.cfg.auto_eco_battery = b,
            Command::SetInterval(m) => self.store.cfg.interval_minutes = m,
            Command::SetLowThreshold(t) => self.store.cfg.low_threshold = t.clamp(5, 40),
            Command::SetShowPercentCharging(b) => self.store.cfg.show_percent_charging = b,
            Command::SetLowNotify(b) => self.store.cfg.low_notify = b,
            Command::SetFullNotify(b) => self.store.cfg.full_notify = b,
            Command::SetAutoDetect(b) => {
                self.store.cfg.auto_detect = b;
                self.poller.request(Request::SetAutoDetect(b));
                if b {
                    self.poll_full();
                }
            }
            Command::SetMultiMonitor(b) => self.store.cfg.multi_monitor = b,
            Command::SetRecordHistory(b) => self.store.cfg.record_history = b,
            Command::SetAutostart(b) => {
                sys::set_autostart(b);
                save = false;
            }
            Command::ToggleDevice { key, shown } => {
                if let Some(d) = self.store.device_mut(&key) {
                    d.shown = shown;
                }
            }
            Command::SetDeviceIcon { key, icon } => {
                if let Some(d) = self.store.device_mut(&key) {
                    d.icon = icon;
                }
            }
            Command::SetDeviceAlias { key, alias } => {
                if let Some(d) = self.store.device_mut(&key) {
                    d.alias = alias.trim().chars().take(48).collect();
                }
            }
            Command::SetDeviceLowOverride { key, threshold } => {
                if let Some(d) = self.store.device_mut(&key) {
                    d.low_override = threshold.map(|v| if v == 0 { 0 } else { v.clamp(5, 40) });
                }
                self.low_stage.remove(&key);
            }
            Command::ForgetDevice { key } => {
                self.store.devices.retain(|d| d.key != key);
            }
            Command::ClearHistory => {
                self.history.clear();
                save = false;
            }
            Command::PollNow => {
                save = false;
                self.poll_full();
            }
            Command::QuitDaemon => {
                unsafe { DestroyWindow(self.hwnd) };
                return;
            }
        }
        if save {
            self.store.save();
        }
        self.apply_config_visuals();
        self.sync_wake_watch();
        self.push_ipc();
    }

    fn show_quick_menu(&mut self) {
        if self.menu_open {
            return;
        }
        self.menu_open = true;
        let anchor = widget::screen_rect().map(|(l, t, r, _)| (l + (r - l) / 2 - 70, t));
        let action = tray::show_quick_menu(anchor);
        self.menu_open = false;
        widget::sync_position_and_zorder(false);
        match action {
            QuickAction::None => {}
            QuickAction::OpenSettings => ipc_server::open_settings_window(),
            QuickAction::Refresh => self.poll_full(),
            QuickAction::Exit => unsafe {
                DestroyWindow(self.hwnd);
            },
        }
    }
}

fn stable_id(key: &str) -> u32 {
    let mut h: u32 = 2166136261;
    for b in key.encode_utf16() {
        h ^= b as u32;
        h = h.wrapping_mul(16777619);
    }
    (h & 0x7FFF_FFFF) | 0x100
}

unsafe fn app_mut(hwnd: HWND) -> Option<&'static mut App> {
    let raw = GetWindowLongPtrW(hwnd, GWL_USERDATA) as *mut App;
    (!raw.is_null()).then(|| &mut *raw)
}

unsafe extern "system" fn wnd_proc(hwnd: HWND, msg: u32, wp: WPARAM, lp: LPARAM) -> isize {
    if let Some(app) = app_mut(hwnd) {
        if msg != 0 && msg == app.taskbar_created_msg {
            widget::destroy();
            app.tray.clear();
            app.taskbar = widget::taskbar_info();
            app.ensure_widget();
            return 0;
        }
    }
    match msg {
        WM_POLL_DONE => {
            let snap = Box::from_raw(lp as *mut poller::Snapshot);
            if let Some(app) = app_mut(hwnd) {
                app.accept_snapshot(*snap);
            }
            0
        }
        WM_IPC_CMD => {
            let cmd = Box::from_raw(lp as *mut Command);
            if let Some(app) = app_mut(hwnd) {
                app.handle_command(*cmd);
            }
            0
        }
        WM_WIDGET_LEFT => {
            if let Some(app) = app_mut(hwnd) {
                app.show_quick_menu();
            }
            0
        }
        WM_WIDGET_RIGHT => {
            ipc_server::open_settings_window();
            0
        }
        WM_TRAY_CALLBACK => {
            let ev = (lp as usize) & 0xFFFF;
            if ev == 0x0202 || ev == 0x0400 {
                // 左键单击托盘图标 -> 极简快捷菜单
                if let Some(app) = app_mut(hwnd) {
                    app.show_quick_menu();
                }
            } else if ev == 0x0205 || ev == 0x007B {
                // 右键托盘图标 -> 直接打开原生 GPUI 设置中心
                ipc_server::open_settings_window();
            }
            0
        }
        WM_SHELL_EVENT => {
            // 16ms 合并防抖，把连续任务栏动画帧压成一次丝滑同步
            SetTimer(hwnd, TIMER_SHELL_SYNC, 16, None);
            0
        }
        WM_SETTINGCHANGE | WM_DISPLAYCHANGE => {
            if let Some(app) = app_mut(hwnd) {
                app.apply_config_visuals();
                widget::sync_position_and_zorder(true);
                app.push_ipc();
            }
            0
        }
        WM_DEVICECHANGE => {
            let ev = wp as u32;
            if ev == DBT_DEVICEARRIVAL || ev == DBT_DEVICEREMOVECOMPLETE {
                // 两段式热插拔扫描：450ms 快扫 + 1600ms 兜底扫（不再被 DEVNODES_CHANGED 截断）
                if let Some(app) = app_mut(hwnd) {
                    app.hotplug_armed = true;
                }
                SetTimer(hwnd, TIMER_HOTPLUG_FAST, 450, None);
                SetTimer(hwnd, TIMER_HOTPLUG_SLOW, 1600, None);
            } else if ev == DBT_DEVNODES_CHANGED {
                if let Some(app) = app_mut(hwnd) {
                    if !app.hotplug_armed {
                        SetTimer(hwnd, TIMER_HOTPLUG_FAST, 700, None);
                    }
                }
            }
            1
        }
        WM_POWERBROADCAST => {
            let ev = wp as u32;
            if ev == PBT_APMRESUMEAUTOMATIC {
                SetTimer(hwnd, TIMER_HOTPLUG_SLOW, 2500, None);
            } else if ev == PBT_APMPOWERSTATUSCHANGE {
                if let Some(app) = app_mut(hwnd) {
                    app.on_battery = sys::on_battery_power();
                    app.push_ipc();
                }
            }
            1
        }
        WM_TIMER => {
            match wp {
                TIMER_SAVE_OFFSET => {
                    KillTimer(hwnd, TIMER_SAVE_OFFSET);
                    if let Some(app) = app_mut(hwnd) {
                        app.store.save();
                    }
                }
                TIMER_SHELL_SYNC => {
                    KillTimer(hwnd, TIMER_SHELL_SYNC);
                    widget::sync_position_and_zorder(false);
                }
                TIMER_HOTPLUG_FAST => {
                    KillTimer(hwnd, TIMER_HOTPLUG_FAST);
                    if let Some(app) = app_mut(hwnd) {
                        app.poll_full();
                    }
                }
                TIMER_HOTPLUG_SLOW => {
                    KillTimer(hwnd, TIMER_HOTPLUG_SLOW);
                    if let Some(app) = app_mut(hwnd) {
                        app.hotplug_armed = false;
                        app.poll_full();
                    }
                }
                TIMER_INPUT => {
                    KillTimer(hwnd, TIMER_INPUT);
                    if let Some(app) = app_mut(hwnd) {
                        app.retry_woken();
                    }
                }
                TIMER_SCHED => {
                    if let Some(app) = app_mut(hwnd) {
                        app.scheduler_tick();
                    }
                }
                _ => {}
            }
            0
        }
        WM_INPUT => {
            if let Some(app) = app_mut(hwnd) {
                let wanted = app.wake_wanted & !app.wake_activity;
                if wanted != 0 {
                    let act = sys::on_raw_input(lp, wanted);
                    if act != 0 && app.wake_activity == 0 {
                        let delay = app.last_wake_poll.map_or(140, |last| {
                            1000u32
                                .saturating_sub(last.elapsed().as_millis().min(1000) as u32)
                                .max(140)
                        });
                        SetTimer(hwnd, TIMER_INPUT, delay, None);
                    }
                    app.wake_activity |= act;
                }
            }
            DefWindowProcW(hwnd, msg, wp, lp)
        }
        WM_CLOSE => {
            DestroyWindow(hwnd);
            0
        }
        WM_DESTROY => {
            if let Some(app) = app_mut(hwnd) {
                sys::update_wake_watch(hwnd, app.wake_registered, 0);
                app.tray.clear();
                app.store.save();
            }
            widget::destroy();
            PostQuitMessage(0);
            0
        }
        _ => DefWindowProcW(hwnd, msg, wp, lp),
    }
}

fn quit_running() {
    unsafe {
        let cls = wide(WND_CLASS);
        let w = FindWindowW(cls.as_ptr(), std::ptr::null());
        if !w.is_null() {
            PostMessageW(w, WM_CLOSE, 0, 0);
        }
    }
}

fn cli_list() {
    let mut inv = discovery::Inventory::default();
    inv.refresh(true);
    let mut all = inv.poll_all_vendors();
    all.extend(inv.poll_fallbacks(&all));
    if all.is_empty() {
        println!("未找到无线设备。");
        return;
    }
    for d in all {
        let pct = d
            .reading
            .as_ref()
            .and_then(|r| r.percent)
            .map(|p| format!("{p}%"))
            .unwrap_or_else(|| "未读到".into());
        let chg = if d.reading.as_ref().is_some_and(|r| r.charging) {
            " 充电中"
        } else {
            ""
        };
        println!("{} [{} / {}] {}{}", d.name, d.kind.label(), d.link.label(), pct, chg);
    }
}

fn main() {
    let args: Vec<String> = std::env::args().skip(1).collect();
    if args.iter().any(|a| a == "--quit") {
        quit_running();
        return;
    }
    if args.iter().any(|a| a == "--plugins") {
        let registry = plugins::Registry::load();
        for spec in registry.specs() {
            let channels = spec.pids.iter().map(|p| {
                let pid = if p.pid == 0 { "*".into() } else { format!("{:04X}", p.pid) };
                format!("{} {:04X}:{pid}", p.link.label(), p.vid)
            }).collect::<Vec<_>>().join("  ");
            println!("{}  {}  {:?}  {channels}", spec.id, spec.fallback_name, spec.proto);
        }
        for error in &registry.errors {
            eprintln!("跳过插件  {error}");
        }
        if !registry.errors.is_empty() {
            std::process::exit(1);
        }
        return;
    }
    if let Some(pos) = args.iter().position(|a| a == "--dump") {
        let report = discovery::dump_diagnostics();
        if let Some(out_file) = args.get(pos + 1) {
            if let Err(e) = std::fs::write(out_file, &report) {
                eprintln!("写入诊断文件失败: {e}");
                std::process::exit(1);
            }
        } else {
            print!("{report}");
        }
        return;
    }
    if args.iter().any(|a| a == "--list") {
        cli_list();
        return;
    }

    unsafe {
        ImmDisableIME(u32::MAX);
        SetProcessDpiAwarenessContext(DPI_AWARENESS_CONTEXT_PER_MONITOR_AWARE_V2);
    }

    let mutex_name = wide("Local\\WirelessMonitorTray");
    let _mutex = unsafe { CreateMutexW(std::ptr::null(), 1, mutex_name.as_ptr()) };
    if unsafe { GetLastError() } == ERROR_ALREADY_EXISTS {
        // 再次双击 exe 直接打开设置中心，提升易用性
        ipc_server::open_settings_window();
        return;
    }

    let store = Store::load();
    let light = sys::effective_light(store.cfg.theme_mode);
    let on_battery = sys::on_battery_power();
    let class_name = wide(WND_CLASS);
    let hinst = unsafe { GetModuleHandleW(std::ptr::null()) };

    unsafe {
        let mut wc: WNDCLASSEXW = std::mem::zeroed();
        wc.cbSize = std::mem::size_of::<WNDCLASSEXW>() as u32;
        wc.lpfnWndProc = Some(wnd_proc);
        wc.hInstance = hinst;
        wc.lpszClassName = class_name.as_ptr();
        if RegisterClassExW(&wc) == 0 {
            return;
        }
        // 使用隐藏顶层窗口而非 HWND_MESSAGE：才能原生接收 WM_SETTINGCHANGE / WM_DISPLAYCHANGE / TaskbarCreated！
        let hwnd = CreateWindowExW(
            WS_EX_TOOLWINDOW,
            class_name.as_ptr(),
            wide("WirelessMonitorDaemon").as_ptr(),
            WS_POPUP,
            0, 0, 0, 0,
            std::ptr::null_mut(),
            std::ptr::null_mut(),
            hinst,
            std::ptr::null(),
        );
        if hwnd.is_null() {
            return;
        }

        let mut filter: DEV_BROADCAST_DEVICEINTERFACE_W = std::mem::zeroed();
        filter.dbcc_size = std::mem::size_of_val(&filter) as u32;
        filter.dbcc_devicetype = DBT_DEVTYP_DEVICEINTERFACE;
        let mut notifies: Vec<*mut c_void> = Vec::new();
        for guid in [
            GUID_DEVINTERFACE_HID,
            GUID_BTHPORT_DEVICE_INTERFACE,
            GUID_BLUETOOTHLE_DEVICE_INTERFACE,
        ] {
            filter.dbcc_classguid = guid;
            let h = RegisterDeviceNotificationW(
                hwnd,
                (&filter as *const DEV_BROADCAST_DEVICEINTERFACE_W).cast(),
                DEVICE_NOTIFY_WINDOW_HANDLE,
            );
            if !h.is_null() {
                notifies.push(h);
            }
        }
        let power_notify = RegisterSuspendResumeNotification(hwnd, DEVICE_NOTIFY_WINDOW_HANDLE);
        let taskbar_created_msg = RegisterWindowMessageW(wide("TaskbarCreated").as_ptr());

        let poll_target = hwnd as usize;
        let poller = Poller::spawn(move |snap| {
            let boxed = Box::into_raw(Box::new(snap)) as isize;
            if PostMessageW(poll_target as HWND, WM_POLL_DONE, 0, boxed) == 0 {
                drop(Box::from_raw(boxed as *mut poller::Snapshot));
            }
        });
        let ipc = IpcHub::spawn(hwnd, WM_IPC_CMD);

        let auto_detect = store.cfg.auto_detect;
        let app = Box::new(App {
            hwnd,
            poller,
            ipc,
            store,
            history: HistoryRecorder::default(),
            tray: Tray::new(hwnd, WM_TRAY_CALLBACK, light),
            taskbar: widget::taskbar_info(),
            taskbar_created_msg,
            light,
            on_battery,
            has_gamepads: false,
            last_full_poll: Instant::now(),
            last_vendor_poll: Instant::now(),
            last_gamepad_poll: Instant::now(),
            last_bt_poll: Instant::now(),
            last_poll_ms: 0,
            last_wake_poll: None,
            wake_wanted: 0,
            wake_registered: 0,
            wake_activity: 0,
            hotplug_armed: false,
            menu_open: false,
            low_stage: HashMap::new(),
            full_notified: HashMap::new(),
            seen_initial_poll: false,
        });
        let app_ptr = Box::into_raw(app);
        SetWindowLongPtrW(hwnd, GWL_USERDATA, app_ptr as isize);

        if auto_detect {
            (*app_ptr).poller.request(Request::SetAutoDetect(true));
        }
        (*app_ptr).ensure_widget();
        (*app_ptr).redraw();
        (*app_ptr).push_ipc();
        (*app_ptr).poll_full();

        // 调度心跳降为 2 秒一次（任务栏跟随已全权交给 WinEventHook，无需 1 秒忙等）
        SetTimer(hwnd, TIMER_SCHED, 2000, None);

        let mut msg: MSG = std::mem::zeroed();
        while GetMessageW(&mut msg, std::ptr::null_mut(), 0, 0) > 0 {
            TranslateMessage(&msg);
            DispatchMessageW(&msg);
        }
        for h in notifies {
            UnregisterDeviceNotification(h);
        }
        if power_notify != 0 {
            UnregisterSuspendResumeNotification(power_notify);
        }
        drop(Box::from_raw(app_ptr));
    }
}
