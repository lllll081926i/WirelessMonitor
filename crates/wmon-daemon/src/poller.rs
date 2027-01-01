//! 后台轮询线程：全部 HID / 蓝牙 / XInput I/O 异步执行，UI 线程零阻塞。
//!
//! 关键修复：使用**无损合并位掩码**（`PendingWork`），蓝牙周期探测绝不会再
//! 覆盖丢弃用户刚触发的键鼠唤醒重读或手柄探测。

use std::sync::mpsc::{self, Receiver, Sender};
use std::time::{Duration, Instant};

use crate::discovery::{self, Inventory, PolledDevice};

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Scope {
    Full,
    ActiveVendors,
    Gamepads,
    Bluetooth,
    Plugins,
}

#[derive(Clone, PartialEq, Eq, Debug)]
pub enum Request {
    Poll(Scope),
    PollPlugins(Vec<String>),
    SetAutoDetect(bool),
    Quit,
}

pub struct Snapshot {
    pub scope: Scope,
    pub states: Vec<PolledDevice>,
    pub has_gamepads: bool,
    pub elapsed: Duration,
}

pub struct Poller {
    tx: Sender<Request>,
    handle: Option<std::thread::JoinHandle<()>>,
}

impl Poller {
    pub fn spawn<F>(deliver: F) -> Self
    where
        F: Fn(Snapshot) + Send + 'static,
    {
        let (tx, rx) = mpsc::channel();
        let handle = std::thread::Builder::new()
            .name("wmon-poll".into())
            .spawn(move || run(rx, deliver))
            .ok();
        Self { tx, handle }
    }

    pub fn request(&self, req: Request) -> bool {
        self.tx.send(req).is_ok()
    }
}

impl Drop for Poller {
    fn drop(&mut self) {
        let _ = self.tx.send(Request::Quit);
        if let Some(h) = self.handle.take() {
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

#[derive(Default, Debug, PartialEq, Eq)]
struct PendingWork {
    quit: bool,
    full: bool,
    active_vendors: bool,
    gamepads: bool,
    bluetooth: bool,
    auto_detect: Option<bool>,
    plugins: Vec<String>,
}

impl PendingWork {
    fn absorb(&mut self, req: Request) {
        match req {
            Request::Quit => self.quit = true,
            Request::SetAutoDetect(on) => self.auto_detect = Some(on),
            Request::Poll(Scope::Full) => self.full = true,
            Request::Poll(Scope::ActiveVendors) => self.active_vendors = true,
            Request::Poll(Scope::Gamepads) => self.gamepads = true,
            Request::Poll(Scope::Bluetooth) => self.bluetooth = true,
            Request::Poll(Scope::Plugins) => {}
            Request::PollPlugins(ids) => {
                for id in ids {
                    if !self.plugins.contains(&id) {
                        self.plugins.push(id);
                    }
                }
            }
        }
    }
}

fn drain_coalesce(first: Request, rx: &Receiver<Request>) -> PendingWork {
    let mut work = PendingWork::default();
    work.absorb(first);
    while !work.quit {
        match rx.try_recv() {
            Ok(next) => work.absorb(next),
            Err(_) => break,
        }
    }
    if work.active_vendors {
        // 全部厂商已覆盖定向唤醒和手柄，保留独立的蓝牙任务。
        work.plugins.clear();
        work.gamepads = false;
    }
    work
}

fn run<F>(rx: Receiver<Request>, deliver: F)
where
    F: Fn(Snapshot),
{
    let mut inv = Inventory::default();
    while let Ok(first) = rx.recv() {
        let work = drain_coalesce(first, &rx);
        if work.quit {
            return;
        }
        if let Some(on) = work.auto_detect {
            inv.auto_detect_enabled = on;
        }
        if work.full {
            let t0 = Instant::now();
            inv.refresh(true);
            let mut states = inv.poll_all_vendors();
            let extra = inv.poll_fallbacks(&states);
            states.extend(extra);
            deliver(Snapshot {
                scope: Scope::Full,
                states,
                has_gamepads: inv.has_gamepads(),
                elapsed: t0.elapsed(),
            });
            continue;
        }
        if work.active_vendors || !work.plugins.is_empty() || work.gamepads {
            inv.refresh(false);
        }
        if work.active_vendors {
            let t0 = Instant::now();
            let states = inv.poll_all_vendors();
            deliver(Snapshot {
                scope: Scope::ActiveVendors,
                states,
                has_gamepads: inv.has_gamepads(),
                elapsed: t0.elapsed(),
            });
        }
        if !work.plugins.is_empty() {
            let t0 = Instant::now();
            let states = inv.poll_plugins(&work.plugins);
            deliver(Snapshot {
                scope: Scope::Plugins,
                states,
                has_gamepads: inv.has_gamepads(),
                elapsed: t0.elapsed(),
            });
        }
        if work.gamepads && inv.has_gamepads() {
            let t0 = Instant::now();
            let states = inv.poll_gamepads();
            deliver(Snapshot {
                scope: Scope::Gamepads,
                states,
                has_gamepads: inv.has_gamepads(),
                elapsed: t0.elapsed(),
            });
        }
        if work.bluetooth {
            let t0 = Instant::now();
            let states = discovery::poll_bluetooth();
            deliver(Snapshot {
                scope: Scope::Bluetooth,
                states,
                has_gamepads: inv.has_gamepads(),
                elapsed: t0.elapsed(),
            });
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn vendor_pass_covers_gamepads_and_targeted_reads() {
        let (tx, rx) = mpsc::channel();
        tx.send(Request::Poll(Scope::Bluetooth)).unwrap();
        tx.send(Request::Poll(Scope::Gamepads)).unwrap();
        tx.send(Request::PollPlugins(vec!["vgn-weisheng".into()])).unwrap();
        let w = drain_coalesce(Request::Poll(Scope::ActiveVendors), &rx);
        assert!(w.active_vendors && w.bluetooth);
        assert!(!w.gamepads && w.plugins.is_empty());
    }

    #[test]
    fn coalescing_never_drops_woken_plugins_or_gamepads() {
        let (tx, rx) = mpsc::channel();
        tx.send(Request::Poll(Scope::Bluetooth)).unwrap();
        tx.send(Request::Poll(Scope::Gamepads)).unwrap();
        tx.send(Request::PollPlugins(vec!["vgn-weisheng".into()])).unwrap();
        let w = drain_coalesce(Request::PollPlugins(vec!["dareu-a950".into()]), &rx);
        assert!(!w.quit && !w.full);
        assert!(w.bluetooth);
        assert!(w.gamepads);
        assert_eq!(w.plugins, vec!["dareu-a950", "vgn-weisheng"]);
    }
}
