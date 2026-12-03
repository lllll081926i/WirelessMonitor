//! 轮询工作线程：所有 HID / 蓝牙 I/O 都在这里跑，UI 线程只收快照。
//!
//! # 为什么必须分开
//!
//! 实测一次完整轮询（含两台休眠设备的超时）要 **569 ms**。原先它直接跑在
//! `wnd_proc` 里，右键菜单打开前还要先同步刷新一次 —— 用户能感觉到卡顿。
//!
//! HID 读取是阻塞式的 Windows 调用，拖到超时才会返回，没法靠"改成非阻塞"
//! 绕开，只能换线程。
//!
//! # 结构
//!
//! ```text
//! UI 线程                         轮询线程
//!   │  Request::Poll(scope) ──mpsc──▶│
//!   │                               ├─ 枚举 HID
//!   │                               ├─ 跑厂商插件（可能各阻塞数百 ms）
//!   │                               ├─ 跑兜底来源（蓝牙 / 标准 HID / XInput）
//!   │  ◀── Snapshot ──PostMessage──  │
//!   ├─ App::accept()（纯内存，微秒级）  │
//! ```
//!
//! 线程之间不共享可变状态：请求走 `mpsc`，结果走 `PostMessage`。
//! 快照只陈述「本轮看到了什么」，「该不该撤掉旧条目」由 UI 侧决定 ——
//! 策略留在 UI 层，轮询线程保持无状态。

use std::sync::mpsc::{self, Receiver, Sender};
use std::time::{Duration, Instant};

use crate::devices::Inventory;
use crate::fallback::{self, Fallback, Taken};
use crate::plugin::{BatteryPlugin, DeviceState, PluginConfig};
use crate::{bt, plugins};

/// 一轮轮询要跑哪些来源。
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Scope {
    /// 全量：厂商插件 + 全部兜底。
    Full,
    /// 只查手柄（15 秒一次，探测开关机）。
    Gamepads,
    /// 只查蓝牙（5 秒一次，探测连接/断开）。
    Bluetooth,
    /// 只重查指定的插件（用户动了鼠标/键盘后补读）。
    Woken,
}

/// UI 线程发给轮询线程的请求。
#[derive(Clone, PartialEq, Eq, Debug)]
pub enum Request {
    Poll(Scope),
    /// 点名重查若干插件。
    PollPlugins(Vec<String>),
    /// 退出：线程清理后直接返回。
    Quit,
}

/// 一轮轮询的结果。
pub struct Snapshot {
    pub scope: Scope,
    pub states: Vec<DeviceState>,
    /// 这一轮耗时，用于日志与性能核对。
    pub elapsed: Duration,
}

fn new_plugin_list() -> Vec<Box<dyn BatteryPlugin>> {
    plugins::all()
}

fn new_fallback_list() -> Vec<Box<dyn Fallback>> {
    fallback::all()
}

/// 轮询线程的句柄。
///
/// `Drop` 会请求退出并 join，所以进程退出时不会留下悬挂线程。
pub struct Poller {
    tx: Sender<Request>,
    handle: Option<std::thread::JoinHandle<()>>,
}

impl Poller {
    /// 起一个轮询线程。
    ///
    /// `deliver` 在轮询线程里被调用，用来把快照投递回 UI 线程
    /// （实现上就是 `PostMessage`，所以它必须很快返回）。
    pub fn spawn<F>(deliver: F) -> Self
    where
        F: Fn(Snapshot) + Send + 'static,
    {
        let (tx, rx) = mpsc::channel::<Request>();
        let handle = std::thread::Builder::new()
            .name("wmon-poll".into())
            .spawn(move || run(rx, deliver))
            .ok();
        Poller { tx, handle }
    }

    /// 投递一个请求。线程已退出时返回 false。
    pub fn request(&self, req: Request) -> bool {
        self.tx.send(req).is_ok()
    }
}

impl Drop for Poller {
    fn drop(&mut self) {
        let _ = self.tx.send(Request::Quit);
        if let Some(h) = self.handle.take() {
            // 最多等 2 秒：主循环 300 ms 一轮，足够走完
            let deadline = Instant::now() + Duration::from_secs(2);
            while !h.is_finished() && Instant::now() < deadline {
                std::thread::sleep(Duration::from_millis(20));
            }
            if h.is_finished() {
                let _ = h.join();
            }
        }
    }
}

/// 线程主体。
fn run<F>(rx: Receiver<Request>, deliver: F)
where
    F: Fn(Snapshot),
{
    let mut plugins = new_plugin_list();
    let mut fallbacks = new_fallback_list();
    let config = PluginConfig::default();
    let mut inventory = Inventory::default();

    loop {
        let req = match rx.recv() {
            Ok(r) => r,
            Err(_) => return,
        };
        match req {
            Request::Quit => return,
            Request::PollPlugins(ids) => {
                let started = Instant::now();
                inventory.refresh(&plugins, false);
                let states = inventory.poll_plugins(&plugins, &config, &ids);
                deliver(Snapshot {
                    scope: Scope::Woken,
                    states,
                    elapsed: started.elapsed(),
                });
            }
            Request::Poll(scope) => {
                let started = Instant::now();
                let states = poll_once(
                    scope,
                    &mut inventory,
                    &mut plugins,
                    &mut fallbacks,
                    &config,
                );
                deliver(Snapshot {
                    scope,
                    states,
                    elapsed: started.elapsed(),
                });
            }
        }
    }
}

/// 按作用域跑一轮，返回本轮看到的全部设备状态。
///
/// 掉线判定不在这里做 —— 快照只陈述「看到了什么」，
/// 「该不该把旧条目撤掉」是 UI 侧的策略（见 `App::accept`）。
fn poll_once(
    scope: Scope,
    inventory: &mut Inventory,
    plugins: &mut Vec<Box<dyn BatteryPlugin>>,
    fallbacks: &mut [Box<dyn Fallback>],
    config: &PluginConfig,
) -> Vec<DeviceState> {
    match scope {
        Scope::Full => {
            inventory.refresh(plugins, true);
            let mut states = inventory.poll_all(plugins, config, &[]);
            // 兜底来源（蓝牙 / 标准 HID / XInput）按名字去重后补进来
            let mut taken = Taken::from_states(&states);
            for source in fallbacks.iter() {
                for d in source.poll(&taken, plugins) {
                    if taken.has_name(&d.name) {
                        continue;
                    }
                    taken.push(&d.name);
                    states.push(d);
                }
            }
            states
        }
        Scope::Gamepads => {
            inventory.refresh(plugins, false);
            inventory.poll_gamepads(plugins, config)
        }
        Scope::Bluetooth => bt::BluetoothDevices.poll_online(),
        // `Woken` 由 `Request::PollPlugins` 单独处理，不会走到这里
        Scope::Woken => Vec::new(),
    }
}
