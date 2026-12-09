//! 无死锁双单向 Named Pipe IPC 客户端。

use std::fs::OpenOptions;
use std::io::{BufRead, BufReader, Write};
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{mpsc, Arc};
use std::time::Duration;

use wmon_core::config::Store;
use wmon_core::ipc::{Command, SnapshotDecoder, StateSnapshot, PIPE_CMD, PIPE_STATE};

pub struct IpcClient {
    cmd_tx: mpsc::Sender<Command>,
    snap_rx: mpsc::Receiver<StateSnapshot>,
    connected: Arc<AtomicBool>,
}

impl IpcClient {
    pub fn connect() -> Self {
        let (cmd_tx, cmd_rx) = mpsc::channel::<Command>();
        let (snap_tx, snap_rx) = mpsc::channel::<StateSnapshot>();
        let connected = Arc::new(AtomicBool::new(false));

        let conn_r = Arc::clone(&connected);
        let _ = std::thread::Builder::new()
            .name("wmon-ipc-sub".into())
            .spawn(move || state_read_loop(snap_tx, conn_r));

        let _ = std::thread::Builder::new()
            .name("wmon-ipc-pub".into())
            .spawn(move || cmd_write_loop(cmd_rx));

        Self {
            cmd_tx,
            snap_rx,
            connected,
        }
    }

    pub fn is_connected(&self) -> bool {
        self.connected.load(Ordering::Relaxed)
    }

    pub fn send(&self, cmd: Command) {
        let _ = self.cmd_tx.send(cmd);
    }

    pub fn drain_latest(&self) -> Option<StateSnapshot> {
        let mut latest = None;
        while let Ok(s) = self.snap_rx.try_recv() {
            latest = Some(s);
        }
        latest
    }

    pub fn offline_fallback_snapshot() -> StateSnapshot {
        let store = Store::load();
        StateSnapshot {
            cfg: store.cfg,
            autostart: false,
            effective_light: true,
            effective_perf: wmon_core::PerfProfile::Balanced,
            on_battery: false,
            last_poll_ms: 0,
            daemon_mem_kb: 0,
            version: env!("CARGO_PKG_VERSION").to_string(),
            devices: store.devices,
        }
    }

    pub fn launch_daemon() {
        if let Ok(exe) = std::env::current_exe() {
            if let Some(dir) = exe.parent() {
                let daemon = dir.join("WirelessMonitor.exe");
                if daemon.exists() {
                    let _ = std::process::Command::new(daemon).spawn();
                }
            }
        }
    }
}

fn state_read_loop(snap_tx: mpsc::Sender<StateSnapshot>, connected: Arc<AtomicBool>) {
    loop {
        let Ok(file) = OpenOptions::new().read(true).open(PIPE_STATE) else {
            connected.store(false, Ordering::Relaxed);
            std::thread::sleep(Duration::from_millis(500));
            continue;
        };
        connected.store(true, Ordering::Relaxed);
        let mut reader = BufReader::new(file);
        let mut dec = SnapshotDecoder::default();
        let mut line = String::new();
        while let Ok(n) = reader.read_line(&mut line) {
            if n == 0 {
                break;
            }
            if let Some(snap) = dec.push_line(&line) {
                if snap_tx.send(snap).is_err() {
                    return;
                }
            }
            line.clear();
        }
        connected.store(false, Ordering::Relaxed);
        std::thread::sleep(Duration::from_millis(350));
    }
}

fn cmd_write_loop(cmd_rx: mpsc::Receiver<Command>) {
    let mut writer: Option<std::fs::File> = None;
    while let Ok(cmd) = cmd_rx.recv() {
        let data = cmd.encode();
        let mut sent = false;
        if let Some(ref mut f) = writer {
            if f.write_all(data.as_bytes()).is_ok() && f.flush().is_ok() {
                sent = true;
            } else {
                writer = None;
            }
        }
        if !sent {
            if let Ok(mut f) = OpenOptions::new().write(true).open(PIPE_CMD) {
                if f.write_all(data.as_bytes()).is_ok() && f.flush().is_ok() {
                    writer = Some(f);
                }
            }
        }
    }
}
