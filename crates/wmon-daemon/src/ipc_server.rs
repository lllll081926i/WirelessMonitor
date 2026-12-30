//! 无死锁双单向 Named Pipe IPC 服务端 + 按需拉起原生 GPUI 设置中心。
//!
//! 为什么拆分两条单向管道：
//! Windows 同步命名管道不允许在同一个句柄上跨线程并发读和写（会内核串行死锁）。
//! 拆成：
//! * `PIPE_STATE`（`PIPE_ACCESS_OUTBOUND`）：后台专用推送线程 → 设置界面（只写不读）
//! * `PIPE_CMD`（`PIPE_ACCESS_INBOUND`）：设置界面 → 后台接收线程 → `PostMessageW`（只读不写）
//!
//! UI 线程只更新最新快照并通知订阅者，管道写入由独立线程完成。

use std::io::{BufRead, BufReader, Write};
use std::os::windows::io::{FromRawHandle, RawHandle};
use std::sync::atomic::{AtomicU32, Ordering};
use std::sync::{mpsc, Arc, Mutex};

use windows_sys::core::BOOL;
use windows_sys::Win32::Foundation::{
    CloseHandle, GetLastError, ERROR_PIPE_CONNECTED, HANDLE, HWND, INVALID_HANDLE_VALUE, LPARAM,
    RECT,
};
use windows_sys::Win32::Storage::FileSystem::{
    FlushFileBuffers, PIPE_ACCESS_INBOUND, PIPE_ACCESS_OUTBOUND,
};
use windows_sys::Win32::System::Pipes::{
    ConnectNamedPipe, CreateNamedPipeW, DisconnectNamedPipe, PIPE_READMODE_BYTE, PIPE_TYPE_BYTE,
    PIPE_WAIT,
};
use windows_sys::Win32::UI::WindowsAndMessaging::{
    EnumWindows, GetWindowRect, GetWindowThreadProcessId, IsWindowVisible, PostMessageW,
    SetForegroundWindow, ShowWindow, SW_RESTORE,
};

use wmon_core::ipc::{Command, StateSnapshot, PIPE_CMD, PIPE_STATE};

use crate::sys::wide;

#[derive(Default)]
struct HubInner {
    latest: Mutex<Arc<str>>,
    subscribers: Mutex<Vec<mpsc::SyncSender<()>>>,
}

impl HubInner {
    fn subscribe(&self) -> mpsc::Receiver<()> {
        let (tx, rx) = mpsc::sync_channel(1);
        // 先登记，再唤醒。即使连接期间有更新，写线程也会读取最新快照。
        let _ = tx.try_send(());
        self.subscribers.lock().unwrap().push(tx);
        rx
    }

    fn publish(&self, payload: String) {
        *self.latest.lock().unwrap() = payload.into();
        self.subscribers.lock().unwrap().retain(|tx| {
            !matches!(tx.try_send(()), Err(mpsc::TrySendError::Disconnected(_)))
        });
    }
}

pub struct IpcHub {
    inner: Arc<HubInner>,
}

impl IpcHub {
    pub fn spawn(hwnd: HWND, cmd_msg: u32) -> Arc<Self> {
        let inner = Arc::new(HubInner::default());
        let inner_s = Arc::clone(&inner);
        let _ = std::thread::Builder::new()
            .name("wmon-ipc-state".into())
            .spawn(move || state_accept_loop(inner_s));

        let target = hwnd as usize;
        let _ = std::thread::Builder::new()
            .name("wmon-ipc-cmd".into())
            .spawn(move || cmd_accept_loop(target, cmd_msg));

        Arc::new(Self { inner })
    }

    /// UI 线程安全、零阻塞广播最新快照给全部设置客户端。
    pub fn broadcast(&self, snap: &StateSnapshot) {
        self.inner.publish(snap.encode());
    }
}

/// 服务端 → 客户端：只写状态流。
fn state_accept_loop(inner: Arc<HubInner>) {
    let pipe_w = wide(PIPE_STATE);
    loop {
        let handle: HANDLE = unsafe {
            CreateNamedPipeW(
                pipe_w.as_ptr(),
                PIPE_ACCESS_OUTBOUND,
                PIPE_TYPE_BYTE | PIPE_READMODE_BYTE | PIPE_WAIT,
                8,
                32768,
                0,
                0,
                std::ptr::null(),
            )
        };
        if handle == INVALID_HANDLE_VALUE {
            std::thread::sleep(std::time::Duration::from_millis(500));
            continue;
        }
        let connected = unsafe {
            ConnectNamedPipe(handle, std::ptr::null_mut()) != 0
                || GetLastError() == ERROR_PIPE_CONNECTED
        };
        if !connected {
            unsafe { CloseHandle(handle) };
            continue;
        }

        let rx = inner.subscribe();
        let state = Arc::clone(&inner);
        let raw_h = handle as usize;
        let _ = std::thread::Builder::new()
            .name("wmon-ipc-push".into())
            .spawn(move || {
                let mut file = unsafe { std::fs::File::from_raw_handle(raw_h as RawHandle) };
                while rx.recv().is_ok() {
                    let payload = Arc::clone(&state.latest.lock().unwrap());
                    if payload.is_empty() { continue; }
                    if file.write_all(payload.as_bytes()).is_err() || file.flush().is_err() {
                        break;
                    }
                }
                unsafe {
                    FlushFileBuffers(raw_h as HANDLE);
                    DisconnectNamedPipe(raw_h as HANDLE);
                }
                drop(file);
            });
    }
}

/// 客户端 → 服务端：只读指令流。
fn cmd_accept_loop(target_hwnd: usize, cmd_msg: u32) {
    let pipe_w = wide(PIPE_CMD);
    loop {
        let handle: HANDLE = unsafe {
            CreateNamedPipeW(
                pipe_w.as_ptr(),
                PIPE_ACCESS_INBOUND,
                PIPE_TYPE_BYTE | PIPE_READMODE_BYTE | PIPE_WAIT,
                8,
                0,
                16384,
                0,
                std::ptr::null(),
            )
        };
        if handle == INVALID_HANDLE_VALUE {
            std::thread::sleep(std::time::Duration::from_millis(500));
            continue;
        }
        let connected = unsafe {
            ConnectNamedPipe(handle, std::ptr::null_mut()) != 0
                || GetLastError() == ERROR_PIPE_CONNECTED
        };
        if !connected {
            unsafe { CloseHandle(handle) };
            continue;
        }

        let raw_h = handle as usize;
        let _ = std::thread::Builder::new()
            .name("wmon-ipc-recv".into())
            .spawn(move || {
                let file = unsafe { std::fs::File::from_raw_handle(raw_h as RawHandle) };
                let mut reader = BufReader::new(file);
                let mut line = String::new();
                while let Ok(n) = reader.read_line(&mut line) {
                    if n == 0 {
                        break;
                    }
                    if let Some(cmd) = Command::decode(&line) {
                        let boxed = Box::into_raw(Box::new(cmd)) as isize;
                        unsafe {
                            if PostMessageW(target_hwnd as HWND, cmd_msg, 0, boxed) == 0 {
                                drop(Box::from_raw(boxed as *mut Command));
                            }
                        }
                    }
                    line.clear();
                }
                unsafe { DisconnectNamedPipe(raw_h as HANDLE) };
            });
    }
}

static SETTINGS_PID: AtomicU32 = AtomicU32::new(0);

unsafe extern "system" fn focus_pid_cb(hwnd: HWND, lp: LPARAM) -> BOOL {
    let target = lp as u32;
    let mut pid = 0u32;
    GetWindowThreadProcessId(hwnd, &mut pid);
    if pid == target && IsWindowVisible(hwnd) != 0 {
        let mut r: RECT = std::mem::zeroed();
        if GetWindowRect(hwnd, &mut r) != 0 && (r.right - r.left) > 400 {
            ShowWindow(hwnd, SW_RESTORE);
            SetForegroundWindow(hwnd);
            SETTINGS_PID.store(target, Ordering::Relaxed);
            return 0; // found and focused
        }
    }
    1
}

/// 打开或激活原生 GPUI 设置界面（按 PID 聚焦已有窗口，绝不重复多开）。
pub fn open_settings_window() {
    let prev = SETTINGS_PID.load(Ordering::Relaxed);
    if prev != 0 {
        // 如果已有设置窗口在运行，直接切到前台
        SETTINGS_PID.store(0, Ordering::Relaxed);
        unsafe { EnumWindows(Some(focus_pid_cb), prev as LPARAM) };
        if SETTINGS_PID.load(Ordering::Relaxed) == prev {
            return;
        }
    }
    let Ok(exe) = std::env::current_exe() else { return };
    let Some(dir) = exe.parent() else { return };
    let settings_exe = dir.join("WirelessMonitorSettings.exe");
    if settings_exe.exists() {
        if let Ok(child) = std::process::Command::new(&settings_exe).spawn() {
            SETTINGS_PID.store(child.id(), Ordering::Relaxed);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn slow_subscriber_gets_last_value_and_one_wakeup() {
        let hub = HubInner::default();
        let rx = hub.subscribe();
        for n in 0..50 {
            hub.publish(n.to_string());
        }
        assert_eq!(rx.try_recv(), Ok(()));
        assert!(rx.try_recv().is_err());
        assert_eq!(&**hub.latest.lock().unwrap(), "49");
        drop(rx);
        hub.publish(String::new());
        assert!(hub.subscribers.lock().unwrap().is_empty());
    }
}
