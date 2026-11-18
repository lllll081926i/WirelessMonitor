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

mod devices;
mod hid;
mod input_watch;
mod plugin;
mod plugins;
mod settings;
mod store;
mod tray;
mod ui;
mod widget;

use std::ffi::c_void;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::Arc;
use std::time::{Duration, Instant};

use windows_sys::Win32::Foundation::{
    GetLastError, HWND, LPARAM, WPARAM, ERROR_ALREADY_EXISTS, INVALID_HANDLE_VALUE,
};
use windows_sys::Win32::System::Threading::{
    CreateEventW, CreateMutexW, SetEvent, WaitForSingleObject,
};
use windows_sys::Win32::UI::HiDpi::{
    SetProcessDpiAwarenessContext, DPI_AWARENESS_CONTEXT_PER_MONITOR_AWARE_V2,
};
use windows_sys::Win32::UI::WindowsAndMessaging::{
    CreateWindowExW, DefWindowProcW, DestroyWindow, DispatchMessageW, FindWindowW, GetMessageW,
    GetWindowLongPtrW, KillTimer, LoadCursorW, PeekMessageW, PostMessageW, PostQuitMessage,
    RegisterClassExW, SetTimer, SetWindowLongPtrW, TranslateMessage, MSG, PM_REMOVE, WM_APP,
    WM_CLOSE, WM_DESTROY, WM_DEVICECHANGE, WM_DISPLAYCHANGE, WM_ENDSESSION, WM_POWERBROADCAST,
    WM_SETTINGCHANGE, WM_TIMER, WM_INPUT, WNDCLASSEXW, WS_EX_TOOLWINDOW, WS_POPUP,
    DBT_DEVICEARRIVAL, DBT_DEVICEREMOVECOMPLETE, GWL_USERDATA, PBT_APMRESUMEAUTOMATIC,
};

use plugin::{BatteryPlugin, DeviceState, PluginConfig};
use store::Store;
use tray::Tray;
use widget::Anchor;

const WM_RESULTS: u32 = WM_APP + 2;
const WM_WIDGET_CLICK: u32 = WM_APP + 3;
const WM_FORCE_POLL: u32 = WM_APP + 4;
const WM_TRAY_CALLBACK: u32 = WM_APP + 1;
const TIMER_TICK: usize = 1;
const TIMER_DEBOUNCE: usize = 2;

/// Explorer 重启广播的消息号，进程内缓存一份。
fn taskbar_created_msg() -> u32 {
    use std::sync::OnceLock;
    static ID: OnceLock<u32> = OnceLock::new();
    *ID.get_or_init(|| unsafe {
        windows_sys::Win32::UI::WindowsAndMessaging::RegisterWindowMessageW(wide(
            "TaskbarCreated",
        )
        .as_ptr())
    })
}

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
    /// 已经提醒到第几档（0 = 还没提醒过）。
    low_stage: usize,
}

/// 低电量提醒档位（%）。每掉到一档提醒一次，共三次。
const LOW_STAGES: [u8; 3] = [30, 20, 10];

struct App {
    hwnd: HWND,
    plugins: Vec<Box<dyn BatteryPlugin>>,
    config: PluginConfig,
    entries: Vec<Entry>,
    store: Store,
    anchor: Anchor,
    h_offset: i32,
    v_offset: i32,
    interval_minutes: u32,
    light: bool,
    tray: Tray,
    last_poll: Instant,
    /// 手柄需要不断探测在线状态（插着 dongle、手柄开关机不会触发设备变更广播）。
    last_gamepad_poll: Instant,
    stop: Arc<AtomicBool>,
    refresh_evt: *mut c_void,
}

impl App {
    fn save(&self) {
        let mut store = self.store.clone();
        store.anchor = self.anchor.to_u32();
        store.h_offset = self.h_offset;
        store.v_offset = self.v_offset;
        store.interval = self.interval_minutes;
        store.devices = self.store.devices.clone();
        store.save();
    }

    /// 用缓存先把界面画出来（程序重启后设备还在休眠时也有内容）。
    ///
    /// 手柄不参与：它不在线就不该显示，拿旧数据占位反而误导。
    fn seed_from_cache(&mut self) {
        self.entries = self
            .store
            .ordered_devices()
            .into_iter()
            .filter(|d| d.shown && d.kind != plugin::Kind::Gamepad)
            .map(|d| Entry {
                key: d.key.clone(),
                plugin_id: d.plugin_id.clone(),
                name: d.name.clone(),
                kind: d.kind,
                link: plugin::Link::Receiver24G,
                percent: d.percent,
                charging: d.charging,
                offline: true,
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
            let Some(plugin) = self.plugins.iter().find(|p| p.id() == st.plugin_id) else {
                continue;
            };
            let plugin_id = plugin.id().to_string();
            let key = store::CachedDevice::make_key(&plugin_id, &st.name);
            let fresh = st.percent();

            // 手柄：读不到就是不在线，直接从界面上撤掉
            if st.kind == plugin::Kind::Gamepad && fresh.is_none() {
                self.entries.retain(|e| e.key != key);
                continue;
            }

            self.store
                .remember(&plugin_id, &st.name, st.kind, fresh, st.charging());

            match self.entries.iter_mut().find(|e| e.key == key) {
                Some(entry) => {
                    let previous = entry.percent;
                    if let Some(p) = fresh {
                        entry.percent = Some(p);
                    }
                    entry.charging = st.charging();
                    entry.offline = st.offline();
                    entry.link = st.link;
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
                    low_stage: 0,
                }),
            }
        }
        self.sync_visibility();
        self.last_poll = Instant::now();
        self.check_low_battery();
        self.save();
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
    fn visible_entries(&self) -> Vec<&Entry> {
        self.entries
            .iter()
            .filter(|e| {
                self.store
                    .device(&e.key)
                    .map(|d| d.shown)
                    .unwrap_or(true)
            })
            .collect()
    }

    fn tooltip(&self) -> String {
        let visible = self.visible_entries();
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
        let items: Vec<widget::Item> = self
            .visible_entries()
            .into_iter()
            .map(|e| widget::Item {
                kind: e.kind,
                percent: e.percent,
                charging: e.charging || fake_charge,
                // 读到过电量就一直正常显示；休眠时保持原色
                dim: false,
                low: !e.charging && e.percent.map(|p| p <= 15).unwrap_or(false),
            })
            .collect();

        if widget::alive() {
            widget::set_items(items, tip);
            self.tray.clear();
        } else {
            let list: Vec<(u32, String, Option<u8>, bool, bool)> = self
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
            );
            if !ok {
                return;
            }
            self.redraw();
            return;
        }
        widget::keep_on_top();
    }

    /// 有设备读不到电量、且用户刚动过对应类别的输入：立即单独重读一次。
    ///
    /// 取代以前那种“无脑重试三次”的做法 —— 重试唤不醒休眠设备，
    /// 而用户动一下鼠标/键盘之后设备一定在线，这一次读必定成功。
    fn retry_woken_devices(&mut self) {
        let mouse_active = input_watch::take_mouse_activity();
        let key_active = input_watch::take_key_activity();
        crate::log(&format!(
            "retry_woken: mouse={} key={}",
            mouse_active, key_active
        ));
        if !mouse_active && !key_active {
            return;
        }
        // 找出“当前显示着但没读到电量”的设备所属插件
        let mut targets: Vec<String> = Vec::new();
        for e in self.visible_entries() {
            // 只对「电量是 ?」的设备生效：没读到才是休眠导致的
            if e.percent.is_some() {
                continue;
            }
            let want: bool = match e.kind {
                plugin::Kind::Mouse => mouse_active,
                plugin::Kind::Keyboard => key_active,
                // 手柄/耳机暂时用鼠标动作也一起试
                _ => mouse_active || key_active,
            };
            if want && !targets.contains(&e.plugin_id) {
                targets.push(e.plugin_id.clone());
            }
        }
        if targets.is_empty() {
            return;
        }
        for id in targets {
            crate::log(&format!("retry_woken_devices: 补读 {}", id));
            let states = devices::poll_plugin(&self.plugins, &self.config, &id);
            if !states.is_empty() {
                self.apply(states);
            }
        }
    }

    fn poll_now(&mut self) {
        let priority = self.store.priority_plugin_ids();
        let states = devices::poll_all(&self.plugins, &self.config, &priority);
        self.apply(states);
        self.last_gamepad_poll = Instant::now();
        // 一轮读取会临时分配不少缓冲，读完就把工作集收回去，
        // 让任务管理器里看到的内存回到常驻大小。
        trim_working_set();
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
        let ids: Vec<&'static str> = self
            .plugins
            .iter()
            .filter(|p| p.kind() == plugin::Kind::Gamepad)
            .map(|p| p.id())
            .collect();
        for id in ids {
            let states = devices::poll_plugin(&self.plugins, &self.config, id);
            if states.is_empty() {
                // 手柄离线时它那个 HID 集合会整个从枚举里消失，
                // 根本不会有 DeviceState 送上来 —— 直接按插件 id 清掉。
                self.entries.retain(|e| e.plugin_id != id);
                continue;
            }
            self.apply(states);
        }
    }

    fn request_refresh(&self) {
        unsafe {
            SetEvent(self.refresh_evt);
        }
    }

    fn due(&self) -> bool {
        if self.interval_minutes == 0 {
            return false;
        }
        self.last_poll.elapsed() >= Duration::from_secs(self.interval_minutes as u64 * 60)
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
    if args.iter().any(|a| a == "--quit") {
        quit_running();
        return;
    }

    unsafe {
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
        wc.hCursor = LoadCursorW(std::ptr::null_mut(), 32512u16 as *const u16);
        if RegisterClassExW(&wc) == 0 {
            return;
        }        let hwnd = CreateWindowExW(
            WS_EX_TOOLWINDOW,
            class_name.as_ptr(),
            wide("无线设备电量").as_ptr(),
            WS_POPUP,
            0,
            0,
            0,
            0,
            std::ptr::null_mut(),
            std::ptr::null_mut(),
            hinstance,
            std::ptr::null(),
        );
        if hwnd.is_null() {
            return;
        }

        let refresh_evt = CreateEventW(std::ptr::null(), 0, 0, std::ptr::null());
        let stop = Arc::new(AtomicBool::new(false));

        let app = Box::new(App {
            hwnd,
            plugins,
            config,
            entries: Vec::new(),
            store,
            anchor,
            h_offset,
            v_offset,
            interval_minutes: interval,
            light,
            tray: Tray::new(hwnd, WM_TRAY_CALLBACK, light),
            last_poll: Instant::now(),
            last_gamepad_poll: Instant::now(),
            stop: stop.clone(),
            refresh_evt,
        });
        let app_ptr = Box::into_raw(app);
        SetWindowLongPtrW(hwnd, GWL_USERDATA, app_ptr as isize);

        // 先用缓存画一帧，再真读一次
        (*app_ptr).seed_from_cache();
        (*app_ptr).reconcile();
        (*app_ptr).poll_now();

        // 注册 Raw Input：只为了在设备休眠读不到电量时，
        // 用户一动鼠标/键盘就能立即补读（见 input_watch.rs）。
        input_watch::register(hwnd);

        // 不需要额外的后台线程：UI 线程的 1 秒心跳里直接用
        // WaitForSingleObject(...,0) 检查刷新事件就能做到即时响应，
        // 少一个线程就少一份 1MB 栈预留与内核对象。
        SetTimer(hwnd, TIMER_TICK, 1000, None);

        // 启动后把工作集收一圈：一次性分配的字形位图、枚举缓冲
        // 都已释放，常驻页都是真正要用的。
        trim_working_set();

        let mut msg: MSG = std::mem::zeroed();
        while GetMessageW(&mut msg, std::ptr::null_mut(), 0, 0) > 0 {
            TranslateMessage(&msg);
            DispatchMessageW(&msg);
        }
        while PeekMessageW(&mut msg, std::ptr::null_mut(), WM_RESULTS, WM_RESULTS, PM_REMOVE) != 0 {
            let ptr = msg.lParam as *mut Vec<DeviceState>;
            if !ptr.is_null() {
                drop(Box::from_raw(ptr));
            }
        }
        stop.store(true, Ordering::SeqCst);
        SetEvent(refresh_evt);
        drop(Box::from_raw(app_ptr));
        let _ = mutex;
    }
}

// ---------------------------------------------------------------------------
// 窗口过程
// ---------------------------------------------------------------------------

unsafe extern "system" fn wnd_proc(hwnd: HWND, msg: u32, wp: WPARAM, lp: LPARAM) -> isize {
    // Explorer 重启广播：任务栏被重建，挂件要重新挂一次
    if msg != 0 && msg == taskbar_created_msg() {
        widget::rebuild_if_needed();
        if let Some(app) = app_mut(hwnd) {
            app.reconcile();
        }
        return 0;
    }
    match msg {
        WM_RESULTS => {
            let ptr = lp as *mut Vec<DeviceState>;
            if !ptr.is_null() {
                let states = *Box::from_raw(ptr);
                if let Some(app) = app_mut(hwnd) {
                    app.apply(states);
                }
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
            if ev == DBT_DEVICEARRIVAL || ev == DBT_DEVICEREMOVECOMPLETE {
                SetTimer(hwnd, TIMER_DEBOUNCE, 2500, None);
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
                    app.request_refresh();
                }
            } else if wp == TIMER_TICK {
                let mut force = false;
                if let Some(app) = app_mut(hwnd) {
                    // 刷新事件：菜单点了「立即刷新」或设备变化
                    if WaitForSingleObject(app.refresh_evt, 0) == 0 {
                        force = true;
                    }
                    if app.due() {
                        force = true;
                    }
                    // 只在「电量是 ?」且用户刚动过对应设备时补读一次
                    app.retry_woken_devices();
                    // 手柄：短周期探测在线状态，下线就从界面撤掉
                    app.poll_gamepads_if_due();
                    widget::follow_tray_width();
                    if force {
                        app.poll_now();
                    }
                }
            }
            0
        }
        WM_INPUT => {
            input_watch::on_input(wp, lp);
            0
        }
        WM_SETTINGCHANGE => {
            if lp != 0 {
                let p = lp as *const u16;
                let mut len = 0usize;
                while *p.add(len) != 0 {
                    len += 1;
                }
                let name = String::from_utf16_lossy(std::slice::from_raw_parts(p, len));
                if name == "ImmersiveColorSet" {
                    let light = settings::light_taskbar();
                    if let Some(app) = app_mut(hwnd) {
                        if app.light != light {
                            app.light = light;
                            widget::set_theme(light);
                            app.tray.set_theme(light);
                            app.redraw();
                        }
                    }
                }
            }
            0
        }
        WM_DISPLAYCHANGE => {
            widget::refresh_layout();
            0
        }
        WM_ENDSESSION => {
            if wp != 0 {
                DestroyWindow(hwnd);
            }
            0
        }
        WM_CLOSE => {
            DestroyWindow(hwnd);
            0
        }
        WM_DESTROY => {
            if let Some(app) = app_mut(hwnd) {
                app.stop.store(true, Ordering::SeqCst);
                SetEvent(app.refresh_evt);
                app.tray.clear();
                app.save();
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

/// 把工作集收一圈。启动完成或一轮大分配结束后调一次，
/// 让任务管理器里看到的内存回到真实常驻大小。
pub fn trim_working_set() {
    use windows_sys::Win32::System::ProcessStatus::EmptyWorkingSet;
    use windows_sys::Win32::System::Threading::GetCurrentProcess;
    unsafe {
        EmptyWorkingSet(GetCurrentProcess());
    }
}

fn handle_menu(hwnd: HWND) {
    unsafe {
        let Some(app) = app_mut(hwnd) else { return };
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
        let cached = app.store.ordered_devices();
        let model = ui::MenuModel {
            devices: &states,
            cached: &cached,
            anchor: app.anchor,
            interval: app.interval_minutes,
            autostart: settings::autostart_enabled(),
        };
        let anchor_rect = widget::screen_rect().map(|(l, t, r, _)| (l + (r - l) / 2 - 150, t));
        let action = ui::show_menu(hwnd, &model, anchor_rect, &mut app.store);
        match action {
            ui::Action::None => {}
            ui::Action::Refresh => app.request_refresh(),
            ui::Action::ToggleAutostart => {
                let on = !settings::autostart_enabled();
                settings::set_autostart(on);
            }
            ui::Action::SetAnchor(a) => {
                app.anchor = a;
                widget::set_anchor(a);
                app.save();
            }
            ui::Action::SetInterval(m) => {
                app.interval_minutes = m;
                app.save();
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
                return Some(std::fs::File::from_raw_handle(std_out as *mut c_void));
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
            Some(std::fs::File::from_raw_handle(h as *mut c_void))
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
    let states = devices::poll_all(&plugins, &config, &[]);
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
        let w = FindWindowW(name.as_ptr(), std::ptr::null());
        if !w.is_null() {
            PostMessageW(w, WM_CLOSE, 0, 0);
            for _ in 0..50 {
                if FindWindowW(name.as_ptr(), std::ptr::null()).is_null() {
                    break;
                }
                std::thread::sleep(Duration::from_millis(100));
            }
        }
    }
}
