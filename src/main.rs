//! 无线设备电量监视器：任务栏右下角显示键盘 / 鼠标 / 手柄电量。
//!
//! 结构参照原 C++ 项目 `Wireless-Device-Battery-Monitor`（Win32 + 任务栏挂件），
//! 设备侧改成插件化：每个型号一个独立模块，只做只读电量查询。
//!
//! 本地状态（设置 + 设备缓存）写在程序同目录的 `WirelessMonitor.cfg`，
//! 不往用户目录或注册表写任何东西（唯一例外是开机自启必须登记 HKCU\Run）。

// 插件契约里的通用字段暂时还没被所有插件用到，保留接口不删。
#![allow(dead_code)]

#![windows_subsystem = "windows"]

mod bt;
mod canvas;
mod devices;
mod fallback;
mod families;
mod family_plugin;
mod gauge;
mod hid;
mod hid_battery;
mod icons;
mod names;
mod input_watch;
mod plugin;
mod plugins;
mod poller;
mod probe;
mod proto;
mod settings;
mod store;
mod tray;
mod ui;
mod widget;
mod xbox;

use std::ffi::c_void;
use std::time::{Duration, Instant};

use windows_sys::Win32::Devices::Bluetooth::{
    GUID_BLUETOOTHLE_DEVICE_INTERFACE, GUID_BTHPORT_DEVICE_INTERFACE,
};
use windows_sys::Win32::Devices::HumanInterfaceDevice::GUID_DEVINTERFACE_HID;
use windows_sys::Win32::Foundation::{
    GetLastError, HWND, LPARAM, WPARAM, ERROR_ALREADY_EXISTS, INVALID_HANDLE_VALUE,
};
use windows_sys::Win32::System::Power::{RegisterSuspendResumeNotification, UnregisterSuspendResumeNotification};
use windows_sys::Win32::System::Threading::CreateMutexW;
use windows_sys::Win32::UI::HiDpi::{
    SetProcessDpiAwarenessContext, DPI_AWARENESS_CONTEXT_PER_MONITOR_AWARE_V2,
};
use windows_sys::Win32::UI::Input::Ime::ImmDisableIME;
use windows_sys::Win32::UI::WindowsAndMessaging::{
    CreateWindowExW, DefWindowProcW, DestroyWindow, DispatchMessageW, FindWindowExW, GetMessageW,
    GetWindowLongPtrW, KillTimer, PostMessageW, PostQuitMessage, RegisterClassExW,
    RegisterDeviceNotificationW, SetTimer, SetWindowLongPtrW, TranslateMessage,
    UnregisterDeviceNotification, DBT_DEVICEARRIVAL, DBT_DEVICEREMOVECOMPLETE, DBT_DEVNODES_CHANGED,
    DBT_DEVTYP_DEVICEINTERFACE, DEVICE_NOTIFY_WINDOW_HANDLE, DEV_BROADCAST_DEVICEINTERFACE_W,
    GWL_USERDATA, HWND_MESSAGE, MSG, PBT_APMRESUMEAUTOMATIC, WM_APP, WM_CLOSE, WM_DESTROY,
    WM_DEVICECHANGE, WM_INPUT, WM_POWERBROADCAST, WM_TIMER, WNDCLASSEXW,
};

use plugin::{DeviceState, PluginConfig};
use store::Store;
use tray::Tray;
use widget::{Anchor, GaugeStyle};

const WM_WIDGET_CLICK: u32 = WM_APP + 3;
const WM_FORCE_POLL: u32 = WM_APP + 4;
/// 轮询线程回了快照（`lparam` 是堆上的 `Snapshot`）。
const WM_POLL_DONE: u32 = WM_APP + 5;
const WM_TRAY_CALLBACK: u32 = WM_APP + 1;
const TIMER_TICK: usize = 1;
const TIMER_DEBOUNCE: usize = 2;
const TIMER_INPUT: usize = 3;

/// 参与显示的设备条目（可能来自缓存，也可能是本次读到的）。
struct Entry {
    key: String,
    plugin_id: String,
    name: String,
    kind: plugin::Kind,
    link: plugin::Link,
    percent: Option<u8>,
    charging: bool,
    offline: bool,
    wake_pending: bool,
    /// 用户手动指定的图标（右键菜单「设备图标」），`None` = 自动判断。
    icon: Option<plugin::Form>,
    /// 已经提醒到第几档（0 = 还没提醒过）。
    low_stage: usize,
}

/// 低电量提醒档位（%）。每掉到一档提醒一次，共三次。
const LOW_STAGES: [u8; 3] = [30, 20, 10];

struct App {
    hwnd: HWND,
    /// 轮询线程句柄：所有 HID / 蓝牙 I/O 在那里跑。
    poller: poller::Poller,
    entries: Vec<Entry>,
    store: Store,
    store_dirty: bool,
    anchor: Anchor,
    h_offset: i32,
    v_offset: i32,
    interval_minutes: u32,
    /// 任务栏最多同时显示几台设备（0 = 全部）。
    max_shown: u32,
    /// 电量视觉方案（文字条 / 圆环 / 点阵刻度）。
    gauge: GaugeStyle,
    light: bool,
    tray: Tray,
    last_poll: Instant,
    /// 手柄需要不断探测在线状态（插着 dongle、手柄开关机不会触发设备变更广播）。
    last_gamepad_poll: Instant,
    /// 蓝牙在线状态探测（连接/断开不一定有广播，且不能等 15 分钟轮询）。
    last_bt_poll: Instant,
    last_wake_poll: Option<Instant>,
    wake_wanted: u8,
    wake_registered: u8,
    wake_activity: u8,
    menu_open: bool,
    taskbar: widget::TaskbarState,
}

impl App {
    fn save(&mut self, exiting: bool) {
        let anchor = self.anchor.to_u32();
        let gauge = self.gauge.to_u32();
        self.store_dirty |= self.store.anchor != anchor
            || self.store.h_offset != self.h_offset
            || self.store.v_offset != self.v_offset
            || self.store.interval != self.interval_minutes
            || self.store.gauge != gauge;
        self.store.anchor = anchor;
        self.store.h_offset = self.h_offset;
        self.store.v_offset = self.v_offset;
        self.store.interval = self.interval_minutes;
        self.store.gauge = gauge;
        if (self.store_dirty || exiting) && self.store.save() {
            self.store_dirty = false;
        }
    }

    /// 用缓存先把界面画出来（程序重启后设备还在休眠时也有内容）。
    ///
    /// 手柄不参与：它不在线就不该显示，拿旧数据占位反而误导。
    fn seed_from_cache(&mut self) {
        self.entries = self
            .store
            .ordered_devices()
            .into_iter()
            .filter(|d| d.shown && d.kind != plugin::Kind::Gamepad && !fallback::is_fallback(&d.plugin_id))
            .map(|d| Entry {
                key: d.key.clone(),
                plugin_id: d.plugin_id.clone(),
                name: d.name.clone(),
                kind: d.kind,
                link: plugin::Link::Receiver24G,
                percent: d.percent,
                charging: d.charging,
                offline: true,
                wake_pending: false,
                icon: d.icon,
                low_stage: 0,
            })
            .collect();
        self.redraw();
    }

    /// 用一次查询结果刷新界面。
    ///
    /// - 鼠标 / 键盘：中途掉线或休眠都保留掉线前的电量，直到下次读成功；
    /// - 手柄：不在线就不显示（连缓存也不占位）。
    fn apply(&mut self, states: Vec<DeviceState>) {
        for st in states {
            let plugin_id = st.plugin_id.clone();
            let key = store::CachedDevice::make_key(&plugin_id, &st.name);
            let fresh = st.percent();
            let wake_pending = st.offline() || fresh.is_none();

            // 手柄：读不到就是不在线，直接从界面上撤掉
            if st.kind == plugin::Kind::Gamepad && fresh.is_none() {
                self.entries.retain(|e| e.key != key);
                continue;
            }

            self.store_dirty |= self.store.remember(
                &plugin_id,
                &st.name,
                st.kind,
                fresh,
                st.charging(),
                !st.offline() && fresh.is_some(),
            );
            let icon = self.store.device(&key).and_then(|d| d.icon);

            match self.entries.iter_mut().find(|e| e.key == key) {
                Some(entry) => {
                    let previous = entry.percent;
                    if let Some(p) = fresh {
                        entry.percent = Some(p);
                    }
                    entry.charging = st.charging();
                    entry.offline = st.offline();
                    entry.wake_pending = wake_pending;
                    entry.link = st.link;
                    entry.icon = icon;
                    // 电量上升（充过电）就重置提醒档位，下次掉下来重新提醒
                    if fresh.zip(previous).map(|(now, was)| now > was).unwrap_or(false) {
                        entry.low_stage = 0;
                    }
                }
                None => self.entries.push(Entry {
                    key,
                    plugin_id,
                    name: st.name.clone(),
                    kind: st.kind,
                    link: st.link,
                    percent: fresh,
                    charging: st.charging(),
                    offline: st.offline(),
                    wake_pending,
                    icon,
                    low_stage: 0,
                }),
            }
        }
        self.sync_visibility();
        self.sync_input_watch();
        self.check_low_battery();
        self.save(false);
        self.redraw();
    }

    /// 按缓存里的「显示」开关排序条目。
    ///
    /// 排序以设备类别为主（鼠标 → 键盘 → 手柄），
    /// 同类内部按插件优先级（最近用过的靠前），
    /// 避免补读某台设备后它的 last_seen 更新、整个顺序跳一下。
    fn sync_visibility(&mut self) {
        let order = self.store.priority_plugin_ids();
        self.entries.sort_by_key(|e| {
            let rank = order
                .iter()
                .position(|id| *id == e.plugin_id)
                .unwrap_or(usize::MAX);
            (e.kind.order(), rank, e.name.clone())
        });
    }

    /// 当前应该显示在任务栏上的条目。
    ///
    /// 超出「显示数量」上限的条目不会画出来（但仍然读电量、仍然在右键菜单里），
    /// 这样临时调小上限不会丢掉设备，调回来立刻恢复。
    fn visible_entries(&self) -> Vec<&Entry> {
        let mut out: Vec<&Entry> = self
            .entries
            .iter()
            .filter(|e| {
                self.store
                    .device(&e.key)
                    .map(|d| d.shown)
                    .unwrap_or(true)
            })
            .collect();
        if self.max_shown > 0 {
            out.truncate(self.max_shown as usize);
        }
        out
    }

    fn tooltip(&self) -> String {
        let visible = self.visible_entries();
        if self.entries.is_empty() {
            return "未找到设备：确认接收器已插好、设备已开机；右键可打开设置".to_string();
        }
        if visible.is_empty() {
            return "未选择要显示的设备（右键菜单里勾选）".to_string();
        }
        let mut tip = String::new();
        for e in visible {
            if !tip.is_empty() {
                tip.push('\n');
            }
            tip.push_str(&e.name);
            tip.push('：');
            match e.percent {
                Some(p) => tip.push_str(&format!("{}%", p)),
                None => tip.push_str("未读到"),
            }
            if e.charging {
                tip.push_str("，充电中");
            }
            if e.offline {
                tip.push_str("，休眠或离线（显示上次读数）");
            }
        }
        tip
    }

    /// 按当前设置刷新挂件或托盘。只在内容真的变了时才重画。
    fn redraw(&mut self) {
        let tip = self.tooltip();
        // 调试：WIRELESS_MONITOR_FAKE_CHARGE=1 时把所有设备当充电中显示，
        // 用于截图核对「闪电代替百分比」的视觉效果。
        let fake_charge = std::env::var_os("WIRELESS_MONITOR_FAKE_CHARGE").is_some();
        let mut items: Vec<widget::Item> = self
            .visible_entries()
            .into_iter()
            .map(|e| widget::Item {
                kind: e.kind,
                form: e
                    .icon
                    .unwrap_or_else(|| plugin::form_of(e.kind, &e.name, e.link)),
                percent: e.percent,
                charging: e.charging || fake_charge,
                // 读到过电量就一直正常显示；休眠时保持原色
                dim: false,
                low: !e.charging && e.percent.map(|p| p <= 15).unwrap_or(false),
            })
            .collect();

        // 调试：WIRELESS_MONITOR_FAKE_ICONS=<百分比> 时额外列出全部图标形状，
        // 用于核对矢量图标在不同 DPI 下的观感。
        if let Some(v) = std::env::var_os("WIRELESS_MONITOR_FAKE_ICONS") {
            let pct: u8 = v.to_string_lossy().parse().unwrap_or(88);
            for form in plugin::Form::ALL {
                items.push(widget::Item {
                    kind: plugin::Kind::Other,
                    form,
                    percent: Some(pct),
                    charging: false,
                    dim: false,
                    low: false,
                });
            }
        }

        if widget::alive() {
            if items.is_empty() && self.entries.is_empty() {
                // 一台设备都没找到：任务栏上什么都不显示（不留占位条），
                // 但挂一个托盘图标，右键菜单仍然点得开，
                // 否则程序会彻底隐身，连「立即刷新 / 退出」都够不着。
                widget::set_items(Vec::new(), tip);
                self.tray.update(&[(
                    stable_id("no-device"),
                    "未找到设备（右键设置）".into(),
                    None,
                    false,
                    true,
                )]);
            } else {
                widget::set_items(items, tip);
                self.tray.clear();
            }
        } else {
            let mut list: Vec<(u32, String, Option<u8>, bool, bool)> = self
                .visible_entries()
                .into_iter()
                .map(|e| {
                    (
                        stable_id(&e.key),
                        e.name.clone(),
                        e.percent,
                        e.charging,
                        e.offline,
                    )
                })
                .collect();
            if list.is_empty() && self.entries.is_empty() {
                list.push((stable_id("no-device"), "未找到设备（右键设置）".into(), None, false, true));
            }
            self.tray.update(&list);
        }
    }

    /// 低电量提醒：≤30% / ≤20% / ≤10% 各提醒一次，共三次。
    ///
    /// 充电中不提醒；电量回升（正在充电）时重置档位，
    /// 下次再掉下来会重新提醒三轮。
    fn check_low_battery(&mut self) {
        let mut alerts: Vec<(String, u8)> = Vec::new();
        for e in self.entries.iter_mut() {
            let Some(p) = e.percent else { continue };
            if e.charging {
                // 充上电就重置，下次没电时重新提醒
                e.low_stage = 0;
                continue;
            }
            let mut stage = e.low_stage;
            while stage < LOW_STAGES.len() && p <= LOW_STAGES[stage] {
                stage += 1;
            }
            if stage > e.low_stage {
                e.low_stage = stage;
                alerts.push((e.name.clone(), p));
            }
        }
        for (name, pct) in alerts {
            let title = "无线设备电量低";
            let body = format!("{} 剩余 {}%，请及时充电。", name, pct);
            self.tray.notify(title, &body);
        }
    }

    /// 让挂件存在且摆好位置；内容不变时不动它。
    fn reconcile(&mut self) {
        if !widget::alive() {
            let ok = widget::create(
                self.hwnd,
                WM_WIDGET_CLICK,
                self.light,
                self.anchor,
                self.h_offset,
                self.v_offset,
                self.gauge,
            );
            if !ok {
                return;
            }
            self.redraw();
            return;
        }
        widget::keep_on_top();
    }

    fn sync_input_watch(&mut self) {
        self.wake_wanted = self.visible_entries().into_iter().filter(|entry| entry.wake_pending)
            .fold(0, |mask, entry| mask | wake_channel(entry.kind));
        self.wake_registered = input_watch::update_registration(self.hwnd, self.wake_registered, self.wake_wanted);
        self.wake_activity &= self.wake_wanted;
    }

    fn retry_woken_devices(&mut self) {
        let activity = std::mem::take(&mut self.wake_activity);
        let mut targets: Vec<String> = Vec::new();
        for e in self.visible_entries() {
            if e.wake_pending && activity & wake_channel(e.kind) != 0 && !targets.contains(&e.plugin_id) {
                targets.push(e.plugin_id.clone());
            }
        }
        if targets.is_empty() {
            return;
        }
        self.last_wake_poll = Some(Instant::now());
        // HID 读会阻塞到超时，不能在本线程做 —— 交给轮询线程
        self.poller.request(poller::Request::PollPlugins(targets));
    }

    fn poll_now(&mut self) {
        self.last_poll = Instant::now();
        self.last_gamepad_poll = Instant::now();
        self.last_bt_poll = Instant::now();
        // 真正的 HID / 蓝牙 I/O 在轮询线程，本线程只负责投递请求
        self.poller.request(poller::Request::Poll(poller::Scope::Full));
    }

    /// 收下一轮轮询结果并合入界面。
    ///
    /// 这是 UI 线程唯一处理快照的地方 —— 纯内存操作，微秒级。
    fn accept(&mut self, snap: poller::Snapshot) {
        crate::log(&format!(
            "poll {:?}: {} 台 / {} ms",
            snap.scope,
            snap.states.len(),
            snap.elapsed.as_millis()
        ));
        match snap.scope {
            poller::Scope::Full => {
                let seen: Vec<String> = snap
                    .states
                    .iter()
                    .map(|s| store::CachedDevice::make_key(&s.plugin_id, &s.name))
                    .collect();
                // 兜底设备拿不到就是不在线，不该留旧值占位
                self.entries.retain(|e| {
                    !fallback::is_fallback(&e.plugin_id) || seen.contains(&e.key)
                });
                for entry in &mut self.entries {
                    entry.wake_pending = false;
                }
                self.remove_missing_gamepads(&snap.states);
                self.apply(snap.states);
            }
            poller::Scope::Gamepads => {
                let removed = self.remove_missing_gamepads(&snap.states);
                if !snap.states.is_empty() {
                    self.apply(snap.states);
                } else if removed {
                    self.redraw();
                }
            }
            poller::Scope::Bluetooth => {
                let alive: Vec<String> = snap
                    .states
                    .iter()
                    .map(|s| store::CachedDevice::make_key(&s.plugin_id, &s.name))
                    .collect();
                let before = self.entries.len();
                self.entries
                    .retain(|e| !(e.plugin_id == fallback::BT_ID && !alive.contains(&e.key)));
                let dropped = self.entries.len() != before;
                if !snap.states.is_empty() {
                    self.apply(snap.states);
                } else if dropped {
                    self.redraw();
                }
            }
            poller::Scope::Woken => {
                if !snap.states.is_empty() {
                    self.apply(snap.states);
                }
            }
        }
    }

    /// 菜单打开前先刷新一次，保证「顶部：当前接入」是最新的。
    ///
    /// 蓝牙连接/断开不到 5 秒就会在这里被捕捉到，
    /// 用户点右键看到的就是此刻真实接入的设备。
    fn refresh_for_menu(&mut self) {
        self.poll_now();
    }

    fn refresh_shell(&mut self) {
        let taskbar = widget::taskbar_state();
        let light = settings::light_taskbar();
        if self.light != light {
            self.light = light;
            widget::set_theme(light);
            self.tray.set_theme(light);
            self.redraw();
        }
        if self.taskbar.hwnd != taskbar.hwnd {
            widget::destroy();
            self.tray.clear();
            self.reconcile();
            self.redraw();
        } else if self.taskbar != taskbar {
            widget::refresh_layout();
        }
        self.taskbar = taskbar;
        if !taskbar.hwnd.is_null() && !widget::alive() {
            self.reconcile();
        }
        widget::follow_tray_width();
    }

    /// 手柄在线状态探测（每 15 秒一次）。
    ///
    /// 手柄的 dongle 一直插着，手柄自己开关机不会产生 `DBT_DEVICEARRIVAL`，
    /// 所以只能定时问一句：回包 = 在线，超时 = 下线（保留上次读数）。
    ///
    /// 间隔取 15 秒而不是 5 秒：每次查询都会把休眠中的手柄主机唤醒，
    /// 查询越频手柄耗电越快。15 秒既能及时发现上线/离线，功耗也可忽略。
    fn poll_gamepads_if_due(&mut self) {
        const GAMEPAD_INTERVAL: Duration = Duration::from_secs(15);
        if self.last_gamepad_poll.elapsed() < GAMEPAD_INTERVAL {
            return;
        }
        self.last_gamepad_poll = Instant::now();
        self.poller.request(poller::Request::Poll(poller::Scope::Gamepads));
    }

    /// 蓝牙在线探测（默认 5 秒一次）。
    ///
    /// 蓝牙耳机的连接/断开只在 `DBT_DEVNODES_CHANGED` 里能及时看到，
    /// 而这个广播在部分机型（A2DP 通道内重连、耳机自动休眠）根本不发或者发得很晚。
    /// 只靠用户设的轮询间隔（默认 15 分钟）就会出现“连上了半天不出图标”。
    ///
    /// 开销控制：
    /// * 不跑厂商插件（它们会唤醒休眠设备），也不枚举 HID 接口；
    /// * 枚举走 `CM_Get_Device_ID_ListW` 按枚举器前缀过滤，不扫全机设备树。
    fn poll_bluetooth_if_due(&mut self) {
        const BT_INTERVAL: Duration = Duration::from_secs(5);
        if self.last_bt_poll.elapsed() < BT_INTERVAL {
            return;
        }
        self.last_bt_poll = Instant::now();
        self.poller.request(poller::Request::Poll(poller::Scope::Bluetooth));
    }

    fn remove_missing_gamepads(&mut self, states: &[DeviceState]) -> bool {
        let previous = self.entries.len();
        self.entries.retain(|entry| {
            // 兜底来源的手柄（比如蓝牙连的）不在厂商插件的结果里，
            // 15 秒的手柄探测不能把它当成「已关机」撤掉。
            entry.kind != plugin::Kind::Gamepad
                || fallback::is_fallback(&entry.plugin_id)
                || states
                    .iter()
                    .any(|state| state.plugin_id == entry.plugin_id && state.name == entry.name)
        });
        previous != self.entries.len()
    }

    fn due(&self) -> bool {
        if self.interval_minutes == 0 {
            return false;
        }
        self.last_poll.elapsed() >= Duration::from_secs(self.interval_minutes as u64 * 60)
    }
}

fn wake_channel(kind: plugin::Kind) -> u8 {
    match kind {
        plugin::Kind::Mouse => input_watch::MOUSE,
        plugin::Kind::Keyboard => input_watch::KEYBOARD,
        _ => 0,
    }
}

/// 简易日志：仅在设置了环境变量 WIRELESS_MONITOR_LOG 时写文件。
pub fn log(msg: &str) {
    use std::io::Write;
    let path = match std::env::var_os("WIRELESS_MONITOR_LOG") {
        Some(p) => p,
        None => return,
    };
    if let Ok(mut f) = std::fs::OpenOptions::new()
        .create(true)
        .append(true)
        .open(path)
    {
        let _ = writeln!(f, "{}", msg);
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

fn wide(s: &str) -> Vec<u16> {
    use std::os::windows::ffi::OsStrExt;
    std::ffi::OsStr::new(s)
        .encode_wide()
        .chain(std::iter::once(0))
        .collect()
}

// ---------------------------------------------------------------------------
// 入口
// ---------------------------------------------------------------------------

fn main() {
    let args: Vec<String> = std::env::args().skip(1).collect();

    if args.iter().any(|a| a == "--list") {
        list_to_console();
        return;
    }
    if args.iter().any(|a| a == "--dump") {
        dump_to_console();
        return;
    }
    if args.iter().any(|a| a == "--raw") {
        raw_to_console();
        return;
    }
    if args.iter().any(|a| a == "--bt") {
        bt_to_console();
        return;
    }
    if args.iter().any(|a| a == "--bt-online") {
        bt_online_to_console();
        return;
    }
    if args.iter().any(|a| a == "--std") {
        std_to_console();
        return;
    }
    if args.iter().any(|a| a == "--quit") {
        quit_running();
        return;
    }

    unsafe {
        ImmDisableIME(u32::MAX);
        SetProcessDpiAwarenessContext(DPI_AWARENESS_CONTEXT_PER_MONITOR_AWARE_V2);
    }

    // 单实例
    let mutex_name = wide("Local\\WirelessMonitorTray");
    let mutex = unsafe { CreateMutexW(std::ptr::null(), 1, mutex_name.as_ptr()) };
    if unsafe { GetLastError() } == ERROR_ALREADY_EXISTS {
        return;
    }

        let store = Store::load();
        let plugins = plugins::all();
        // 有缓存的插件在 v1 里没有细分设置，这里保留结构方便以后扩展
        let mut config = PluginConfig::default();
        for p in &plugins {
            for opt in p.options() {
                let key = format!("{}_{}", p.id(), opt.key);
                let v = store
                    .plugins
                    .get(&key)
                    .copied()
                    .unwrap_or_else(|| opt.kind.default_bool());
                config.set(&key, v);
            }
        }
        let _ = &mut config;

    let light = settings::light_taskbar();
    let anchor = ui::load_anchor(&store);
    let h_offset = store.h_offset;
    let v_offset = store.v_offset;
    let interval = ui::load_interval(&store);
    let max_shown = ui::load_max_shown(&store);
    let gauge = ui::load_gauge(&store);

    let class_name = wide("WirelessMonitorWnd");
    let hinstance = unsafe {
        windows_sys::Win32::System::LibraryLoader::GetModuleHandleW(std::ptr::null())
    };

    unsafe {
        let mut wc: WNDCLASSEXW = std::mem::zeroed();
        wc.cbSize = std::mem::size_of::<WNDCLASSEXW>() as u32;
        wc.lpfnWndProc = Some(wnd_proc);
        wc.hInstance = hinstance;
        wc.lpszClassName = class_name.as_ptr();
        if RegisterClassExW(&wc) == 0 {
            return;
        }
        let hwnd = CreateWindowExW(
            0,
            class_name.as_ptr(),
            std::ptr::null(),
            0,
            0,
            0,
            0,
            0,
            HWND_MESSAGE,
            std::ptr::null_mut(),
            hinstance,
            std::ptr::null(),
        );
        if hwnd.is_null() {
            return;
        }

        let mut filter: DEV_BROADCAST_DEVICEINTERFACE_W = std::mem::zeroed();
        filter.dbcc_size = std::mem::size_of_val(&filter) as u32;
        filter.dbcc_devicetype = DBT_DEVTYP_DEVICEINTERFACE;

        // 三类接口都要注册：
        // * HID —— 接收器插拔、鼠标键盘的 HID 集合增减；
        // * BTHPORT —— 蓝牙适配器本身
        // * BLUETOOTHLE —— BLE 设备（真无线耳机、BLE 键鼠）
        //
        // 蓝牙设备连上/断开不一定产生 HID 接口事件（耳机的音频通道与 HID 无关），
        // 不注册后两个就只能等定时轮询，用户会看到图标迟迟不出现、不消失。
        let guids = [
            GUID_DEVINTERFACE_HID,
            GUID_BTHPORT_DEVICE_INTERFACE,
            GUID_BLUETOOTHLE_DEVICE_INTERFACE,
        ];
        let mut notifies: Vec<*mut c_void> = Vec::new();
        for guid in guids {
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
        if notifies.is_empty() || power_notify == 0 {
            log("注册设备或电源通知失败，将使用定时刷新");
        }

        // 轮询线程：所有 HID / 蓝牙 I/O 在那里跑，
        // 回传只用 PostMessage，UI 线程不碰任何设备句柄。
        let poll_target = hwnd as usize;
        let poller = poller::Poller::spawn(move |snap| {
            let boxed = Box::into_raw(Box::new(snap)) as isize;
            if PostMessageW(poll_target as HWND, WM_POLL_DONE, 0, boxed) == 0 {
                // 投递失败（窗口已销毁）：自己回收，避免泄漏
                drop(Box::from_raw(boxed as *mut poller::Snapshot));
            }
        });

        let app = Box::new(App {
            hwnd,
            poller,
            entries: Vec::new(),
            store,
            store_dirty: false,
            anchor,
            h_offset,
            v_offset,
            interval_minutes: interval,
            max_shown,
            gauge,
            light,
            tray: Tray::new(hwnd, WM_TRAY_CALLBACK, light),
            last_poll: Instant::now(),
            last_gamepad_poll: Instant::now(),
            last_bt_poll: Instant::now(),
            last_wake_poll: None,
            wake_wanted: 0,
            wake_registered: 0,
            wake_activity: 0,
            menu_open: false,
            taskbar: widget::taskbar_state(),
        });
        let app_ptr = Box::into_raw(app);
        SetWindowLongPtrW(hwnd, GWL_USERDATA, app_ptr as isize);

        // 先用缓存画一帧，再真读一次
        (*app_ptr).seed_from_cache();
        (*app_ptr).reconcile();
        (*app_ptr).poll_now();

        SetTimer(hwnd, TIMER_TICK, 1000, None);

        let mut msg: MSG = std::mem::zeroed();
        while GetMessageW(&mut msg, std::ptr::null_mut(), 0, 0) > 0 {
            TranslateMessage(&msg);
            DispatchMessageW(&msg);
        }
        if !notifies.is_empty() {
            for h in notifies {
                UnregisterDeviceNotification(h);
            }
        }
        if power_notify != 0 {
            UnregisterSuspendResumeNotification(power_notify);
        }
        drop(Box::from_raw(app_ptr));
        let _ = mutex;
    }
}

// ---------------------------------------------------------------------------
// 窗口过程
// ---------------------------------------------------------------------------

unsafe extern "system" fn wnd_proc(hwnd: HWND, msg: u32, wp: WPARAM, lp: LPARAM) -> isize {
    match msg {
        WM_POLL_DONE => {
            // 接管堆上的快照并立刻释放
            let snap = unsafe { Box::from_raw(lp as *mut poller::Snapshot) };
            if let Some(app) = app_mut(hwnd) {
                app.accept(*snap);
            }
            0
        }
        WM_FORCE_POLL => {
            if let Some(app) = app_mut(hwnd) {
                app.poll_now();
            }
            0
        }
        WM_TRAY_CALLBACK | WM_WIDGET_CLICK => {
            let low = (lp as usize) & 0xFFFF;
            // WM_CONTEXTMENU / NIN_SELECT / NIN_KEYSELECT 都当「点击」
            if msg == WM_WIDGET_CLICK || low == 0x0400 || low == 0x007B || low == 0x0200 {
                handle_menu(hwnd);
                // 菜单关闭后把挂件提回最上层，避免被任务栏的临时窗口盖住
                if let Some(app) = app_mut(hwnd) {
                    app.reconcile();
                }
            }
            0
        }
        WM_DEVICECHANGE => {
            let ev = wp as u32;
            // DBT_DEVNODES_CHANGED：设备节点树变了，蓝牙设备连上/断开会发这个。
            // 它不带具体设备信息，也不保证含 arrival/remove，所以只能“重新扫一遗”。
            if ev == DBT_DEVICEARRIVAL || ev == DBT_DEVICEREMOVECOMPLETE {
                SetTimer(hwnd, TIMER_DEBOUNCE, 2500, None);
            } else if ev == DBT_DEVNODES_CHANGED {
                // 防抖（比插拔短）：系统会在短时间内连发好几个。
                SetTimer(hwnd, TIMER_DEBOUNCE, 900, None);
            }
            1
        }
        WM_POWERBROADCAST => {
            if wp as u32 == PBT_APMRESUMEAUTOMATIC {
                SetTimer(hwnd, TIMER_DEBOUNCE, 3000, None);
            }
            1
        }
        WM_TIMER => {
            if wp == TIMER_DEBOUNCE {
                KillTimer(hwnd, TIMER_DEBOUNCE);
                if let Some(app) = app_mut(hwnd) {
                    app.poll_now();
                }
            } else if wp == TIMER_INPUT {
                KillTimer(hwnd, TIMER_INPUT);
                if let Some(app) = app_mut(hwnd) {
                    app.retry_woken_devices();
                }
            } else if wp == TIMER_TICK {
                if let Some(app) = app_mut(hwnd) {
                    if app.due() {
                        app.poll_now();
                    } else {
                        app.poll_gamepads_if_due();
                        app.poll_bluetooth_if_due();
                    }
                    app.refresh_shell();
                }
            }
            0
        }
        WM_INPUT => {
            if let Some(app) = app_mut(hwnd) {
                let wanted = app.wake_wanted & !app.wake_activity;
                if wanted != 0 {
                    let activity = input_watch::on_input(lp, wanted);
                    if activity != 0 && app.wake_activity == 0 {
                        let delay = app.last_wake_poll.map_or(120, |last| {
                            (1000_u32.saturating_sub(last.elapsed().as_millis().min(1000) as u32)).max(120)
                        });
                        if SetTimer(hwnd, TIMER_INPUT, delay, None) == 0 {
                            return DefWindowProcW(hwnd, msg, wp, lp);
                        }
                    }
                    app.wake_activity |= activity;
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
                input_watch::update_registration(hwnd, app.wake_registered, 0);
                app.tray.clear();
                app.save(true);
            }
            widget::destroy();
            PostQuitMessage(0);
            0
        }
        _ => DefWindowProcW(hwnd, msg, wp, lp),
    }
}

unsafe fn app_mut(hwnd: HWND) -> Option<&'static mut App> {
    let raw = GetWindowLongPtrW(hwnd, GWL_USERDATA) as *mut App;
    if raw.is_null() {
        None
    } else {
        Some(&mut *raw)
    }
}

fn handle_menu(hwnd: HWND) {
    unsafe {
        let Some(app) = app_mut(hwnd) else { return };
        if app.menu_open {
            return;
        }
        app.menu_open = true;
        // 先把设备状态刷到最新：顶部「当前接入」必须是此刻的真实情况
        app.refresh_for_menu();
        let states: Vec<DeviceState> = app
            .entries
            .iter()
            .map(|e| DeviceState {
                plugin_id: e.plugin_id.clone(),
                name: e.name.clone(),
                kind: e.kind,
                link: e.link,
                reading: Some(plugin::Reading {
                    percent: e.percent,
                    charging: e.charging,
                    online: Some(!e.offline),
                    note: None,
                }),
            })
            .collect();
        let cached = app.store.ordered_devices_with(
            &states
                .iter()
                .filter(|s| !s.offline())
                .map(|s| s.name.as_str())
                .collect::<Vec<_>>(),
        );
        let model = ui::MenuModel {
            devices: &states,
            cached: &cached,
            anchor: app.anchor,
            interval: app.interval_minutes,
            max_shown: app.max_shown,
            gauge: app.gauge,
            autostart: settings::autostart_enabled(),
        };
        let anchor_rect = widget::screen_rect().map(|(l, t, r, _)| (l + (r - l) / 2 - 150, t));
        let mut menu_store = app.store.clone();
        let action = ui::show_menu(&model, anchor_rect, &mut menu_store);
        let Some(app) = app_mut(hwnd) else { return };
        app.menu_open = false;
        for device in &mut app.store.devices {
            if let Some(updated) = menu_store.device(&device.key) {
                app.store_dirty |= device.shown != updated.shown || device.icon != updated.icon;
                device.shown = updated.shown;
                device.icon = updated.icon;
            }
        }
        // 菜单里改的图标要同步到当前条目，否则要等下一轮轮询才生效
        for entry in &mut app.entries {
            if let Some(d) = app.store.device(&entry.key) {
                entry.icon = d.icon;
            }
        }
        app.sync_input_watch();
        app.save(false);
        app.redraw();
        match action {
            ui::Action::None => {}
            ui::Action::Refresh => { PostMessageW(hwnd, WM_FORCE_POLL, 0, 0); }
            ui::Action::ToggleAutostart => {
                let on = !settings::autostart_enabled();
                settings::set_autostart(on);
            }
            ui::Action::SetAnchor(a) => {
                app.anchor = a;
                widget::set_anchor(a);
                app.save(false);
            }
            ui::Action::SetInterval(m) => {
                app.interval_minutes = m;
                app.save(false);
            }
            ui::Action::SetMaxShown(n) => {
                app.max_shown = n.min(ui::MAX_SHOWN_LIMIT);
                app.save(false);
                app.redraw();
            }
            ui::Action::SetGauge(g) => {
                app.gauge = g;
                widget::set_gauge(g);
                app.save(false);
            }
            ui::Action::SetIcon(_, _) => {
                // 图标已在 show_menu 内部写入并重画，这里只需保留同步结果
            }
            ui::Action::ToggleDevice(_) => {
                // 已在 show_menu 内部处理并重画
            }
            ui::Action::Exit => {
                DestroyWindow(hwnd);
            }
        }
    }
}

// ---------------------------------------------------------------------------
// 命令行输出
// ---------------------------------------------------------------------------

fn attach_console() -> Option<std::fs::File> {
    use std::os::windows::io::FromRawHandle;
    use windows_sys::Win32::Storage::FileSystem::{
        CreateFileW, GetFileType, FILE_SHARE_WRITE, FILE_TYPE_DISK, FILE_TYPE_PIPE, OPEN_EXISTING,
    };
    unsafe {
        let std_out = windows_sys::Win32::System::Console::GetStdHandle(
            windows_sys::Win32::System::Console::STD_OUTPUT_HANDLE,
        );
        if !std_out.is_null() && std_out != INVALID_HANDLE_VALUE {
            let kind = GetFileType(std_out);
            if kind == FILE_TYPE_PIPE || kind == FILE_TYPE_DISK {
                return Some(std::fs::File::from_raw_handle(std_out));
            }
        }
        if windows_sys::Win32::System::Console::AttachConsole(u32::MAX) == 0 {
            windows_sys::Win32::System::Console::AllocConsole();
        }
        let name = wide("CONOUT$");
        let h = CreateFileW(
            name.as_ptr(),
            windows_sys::Win32::Foundation::GENERIC_WRITE,
            FILE_SHARE_WRITE,
            std::ptr::null(),
            OPEN_EXISTING,
            0,
            std::ptr::null_mut(),
        );
        if h == INVALID_HANDLE_VALUE {
            None
        } else {
            Some(std::fs::File::from_raw_handle(h))
        }
    }
}

fn write_line(out: &mut Option<std::fs::File>, line: &str) {
    use std::io::Write;
    match out {
        Some(f) => {
            let _ = f.write_all(line.as_bytes());
            let _ = f.write_all(b"\r\n");
        }
        None => println!("{}", line),
    }
}

fn kind_label(k: plugin::Kind) -> &'static str {
    match k {
        plugin::Kind::Mouse => "鼠标",
        plugin::Kind::Keyboard => "键盘",
        plugin::Kind::Gamepad => "手柄",
        plugin::Kind::Headset => "耳机",
        plugin::Kind::Other => "设备",
    }
}

fn list_to_console() {
    let mut out = attach_console();
    let plugins = plugins::all();
    let config = PluginConfig::default();
    let mut states = devices::poll_all(&plugins, &config, &[]);
    let fallbacks = fallback::all();
    states.extend(devices::poll_fallbacks(&fallbacks, &plugins, &states));
    if states.is_empty() {
        write_line(&mut out, "未找到匹配的无线设备。");
        return;
    }
    for s in states {
        let mut line = format!(
            "{}  [{} / {}]  ",
            s.name,
            kind_label(s.kind),
            s.link.label()
        );
        match &s.reading {
            Some(r) => {
                match r.percent {
                    Some(p) => line.push_str(&format!("{}%", p)),
                    None => line.push_str("未读到"),
                }
                if r.charging {
                    line.push_str("，充电中");
                }
                if r.online == Some(false) {
                    line.push_str("，休眠");
                }
                if let Some(n) = &r.note {
                    line.push_str(&format!("（{}）", n));
                }
            }
            None => line.push_str("未读到"),
        }
        write_line(&mut out, &line);
    }
}

fn dump_to_console() {
    let mut out = attach_console();
    let collections = hid::enumerate();
    write_line(&mut out, "== 全部 HID 集合 ==");
    for c in collections {
        let line = format!(
            "{:04X}:{:04X}  usage_page 0x{:04X} usage {:3}  输入 {} 输出 {} 特征 {}  接口 {}  {}",
            c.vid,
            c.pid,
            c.usage_page,
            c.usage,
            c.in_len,
            c.out_len,
            c.feat_len,
            c.iface,
            c.path_string()
        );
        write_line(&mut out, &line);
    }
}

/// `--bt`：打印系统里的蓝牙设备节点（排错 / 加新设备用）。
///
/// Windows 只在「已经读到过电量」的设备上放 `DEVPKEY_Bluetooth_Battery`，
/// 这里一并打出连接状态和 Class of Device，方便判断是哪一步没对上。
fn bt_to_console() {
    let mut out = attach_console();
    let started = Instant::now();
    let nodes = bt::scan();
    let cost = started.elapsed();
    write_line(
        &mut out,
        &format!(
            "枚举到 {} 个蓝牙设备节点，耗时 {:.1} ms",
            nodes.len(),
            cost.as_secs_f64() * 1000.0
        ),
    );
    if nodes.is_empty() {
        write_line(&mut out, "未找到蓝牙设备节点。");
        return;
    }
    for n in nodes {
        let battery = match n.battery {
            Some(p) => format!("{}%", p),
            None => "-".to_string(),
        };
        let connected = match n.connected {
            Some(true) => "已连接",
            Some(false) => "未连接",
            None => "-",
        };
        let class = match n.class {
            Some(c) => format!(
                "0x{:06X}（大类 0x{:02X} 小类 0x{:02X}）",
                c,
                (c >> 8) & 0x1F,
                (c >> 2) & 0x3F
            ),
            None => "-".to_string(),
        };
        let kind = bt::kind_for(&n.name, n.class);
        let form = plugin::form_of(kind, &n.name, plugin::Link::Bluetooth);
        write_line(
            &mut out,
            &format!(
                "{}  {}  {}\n    电量 {}   {}   类别 {}   图标 {}   问题 {}",
                if n.is_main { "主设备" } else { "服务节点" },
                n.container,
                n.name,
                battery,
                connected,
                class,
                form.label(),
                if n.problem { "是" } else { "否" }
            ),
        );
    }
}

/// `--bt-online`：只打印**已连接**的蓝牙设备，即 5 秒快探测实际会返回的内容。
///
/// 用来确认「连接后能不能出现」「断开后会不会消失」——
/// 系统里 `DEVPKEY_Device_IsConnected` 为真才会出现在这里。
fn bt_online_to_console() {
    let mut out = attach_console();
    let started = Instant::now();
    let devices = bt::BluetoothDevices.poll_online();
    let cost = started.elapsed();
    write_line(
        &mut out,
        &format!(
            "已连接蓝牙设备 {} 台，耗时 {:.1} ms",
            devices.len(),
            cost.as_secs_f64() * 1000.0
        ),
    );
    for d in devices {
        let pct = match d.percent() {
            Some(p) => format!("{}%", p),
            None => "未读到".to_string(),
        };
        write_line(
            &mut out,
            &format!("  {}  [{}]  {}", d.name, kind_label(d.kind), pct),
        );
    }
}

/// `--std`：逐个 HID 集合试读标准电量字段（0x06:0x20 / 0x85:0x65 / 0x85:0x66）。
///
/// 用来确认「设备到底有没有按 HID 规范上报电量」——有值就说明不用写厂商驱动。
fn std_to_console() {
    let mut out = attach_console();
    for c in hid::enumerate() {
        if c.usage_page == 0x01 {
            continue;
        }
        let pct = hid::standard_battery(&c);
        let line = format!(
            "{:04X}:{:04X}  page 0x{:04X} usage 0x{:02X}  特征 {} 输入 {}  标准电量 {}",
            c.vid,
            c.pid,
            c.usage_page,
            c.usage,
            c.feat_len,
            c.in_len,
            match pct {
                Some(p) => format!("{}%", p),
                None => "无".to_string(),
            }
        );
        write_line(&mut out, &line);
    }
}

/// `--raw`：打印每台设备的原始应答帧，用来核对电量字段偏移。
fn raw_to_console() {
    let mut out = attach_console();
    let plugins = plugins::all();
    let config = PluginConfig::default();
    for claimed in devices::claim(&plugins) {
        let plugin = &plugins[claimed.plugin];
        let probe = plugin::Probe {
            collections: &claimed.collections,
            name: claimed.name.clone(),
            config: &config,
        };
        let line = match plugin.debug_raw(&probe) {
            Some(raw) => format!("{}（{}）：{}", claimed.name, plugin.id(), hex(&raw)),
            None => format!("{}（{}）：无应答", claimed.name, plugin.id()),
        };
        write_line(&mut out, &line);
    }
}

fn hex(data: &[u8]) -> String {
    data.iter()
        .map(|b| format!("{:02X}", b))
        .collect::<Vec<_>>()
        .join(" ")
}

fn quit_running() {
    unsafe {
        let name = wide("WirelessMonitorWnd");
        let w = FindWindowExW(HWND_MESSAGE, std::ptr::null_mut(), name.as_ptr(), std::ptr::null());
        if !w.is_null() {
            PostMessageW(w, WM_CLOSE, 0, 0);
            for _ in 0..50 {
                if FindWindowExW(HWND_MESSAGE, std::ptr::null_mut(), name.as_ptr(), std::ptr::null()).is_null() {
                    break;
                }
                std::thread::sleep(Duration::from_millis(100));
            }
        }
    }
}
