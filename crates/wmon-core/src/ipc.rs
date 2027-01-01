//! 前后端分离 IPC 协议（Windows Named Pipe 行协议，零外部依赖）。
//!
//! - 管道名：`\\.\pipe\WirelessMonitor.ipc.v1`
//! - 编码：UTF-8 单行帧，字段以 `\t` 分隔并转义；
//! - 方向：
//!   - 守护进程 → 设置界面：每次连接或状态变更推送完整 `StateSnapshot`；
//!   - 设置界面 → 守护进程：实时下发 `Command`，守护进程微秒级生效并回推最新快照。

use crate::config::{Config, DeviceRecord};
use crate::{escape_field, unescape_field, Anchor, Form, GaugeStyle, Kind, Link, PerfProfile, ThemeMode};

pub const PIPE_STATE: &str = r"\\.\pipe\WirelessMonitor.state.v1";
pub const PIPE_CMD: &str = r"\\.\pipe\WirelessMonitor.cmd.v1";

/// 守护进程推送给设置界面的实时完整快照。
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct StateSnapshot {
    pub cfg: Config,
    pub autostart: bool,
    pub effective_light: bool,
    pub effective_perf: PerfProfile,
    pub on_battery: bool,
    pub last_poll_ms: u32,
    pub daemon_mem_kb: u32,
    pub version: String,
    pub devices: Vec<DeviceRecord>,
}

/// 设置界面发往守护进程的指令。
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Command {
    SetAnchor(Anchor),
    SetOffset(i32, i32),
    SetGauge(GaugeStyle),
    SetMaxShown(u32),
    SetTheme(ThemeMode),
    SetPerf(PerfProfile),
    SetAutoEco(bool),
    SetInterval(u32),
    SetLowThreshold(u8),
    SetShowPercentCharging(bool),
    SetLowNotify(bool),
    SetFullNotify(bool),
    SetAutoDetect(bool),
    SetMultiMonitor(bool),
    SetRecordHistory(bool),
    SetAutostart(bool),
    ToggleDevice { key: String, shown: bool },
    SetDeviceIcon { key: String, icon: Option<Form> },
    SetDeviceAlias { key: String, alias: String },
    SetDeviceLowOverride { key: String, threshold: Option<u8> },
    ForgetDevice { key: String },
    ClearHistory,
    PollNow,
    QuitDaemon,
}

impl Command {
    pub fn encode(&self) -> String {
        match self {
            Command::SetAnchor(a) => format!("ANCHOR\t{}\n", a.code()),
            Command::SetOffset(h, v) => format!("OFFSET\t{h}\t{v}\n"),
            Command::SetGauge(g) => format!("GAUGE\t{}\n", g.code()),
            Command::SetMaxShown(n) => format!("MAX_SHOWN\t{n}\n"),
            Command::SetTheme(t) => format!("THEME\t{}\n", t.code()),
            Command::SetPerf(p) => format!("PERF\t{}\n", p.code()),
            Command::SetAutoEco(b) => format!("AUTO_ECO\t{}\n", if *b { 1 } else { 0 }),
            Command::SetInterval(m) => format!("INTERVAL\t{m}\n"),
            Command::SetLowThreshold(t) => format!("LOW_THRESH\t{t}\n"),
            Command::SetShowPercentCharging(b) => format!("SHOW_PCT_CHG\t{}\n", if *b { 1 } else { 0 }),
            Command::SetLowNotify(b) => format!("LOW_NOTIFY\t{}\n", if *b { 1 } else { 0 }),
            Command::SetFullNotify(b) => format!("FULL_NOTIFY\t{}\n", if *b { 1 } else { 0 }),
            Command::SetAutoDetect(b) => format!("AUTO_DETECT\t{}\n", if *b { 1 } else { 0 }),
            Command::SetMultiMonitor(b) => format!("MULTI_MON\t{}\n", if *b { 1 } else { 0 }),
            Command::SetRecordHistory(b) => format!("REC_HIST\t{}\n", if *b { 1 } else { 0 }),
            Command::SetAutostart(b) => format!("AUTOSTART\t{}\n", if *b { 1 } else { 0 }),
            Command::ToggleDevice { key, shown } => {
                format!("DEV_SHOW\t{}\t{}\n", escape_field(key), if *shown { 1 } else { 0 })
            }
            Command::SetDeviceIcon { key, icon } => format!(
                "DEV_ICON\t{}\t{}\n",
                escape_field(key),
                icon.map(|f| f.code().to_string()).unwrap_or_else(|| "-".into())
            ),
            Command::SetDeviceAlias { key, alias } => format!(
                "DEV_ALIAS\t{}\t{}\n",
                escape_field(key),
                escape_field(alias)
            ),
            Command::SetDeviceLowOverride { key, threshold } => format!(
                "DEV_LOW\t{}\t{}\n",
                escape_field(key),
                threshold.map(|v| v.to_string()).unwrap_or_else(|| "-".into())
            ),
            Command::ForgetDevice { key } => format!("DEV_FORGET\t{}\n", escape_field(key)),
            Command::ClearHistory => "CLEAR_HIST\n".to_string(),
            Command::PollNow => "POLL_NOW\n".to_string(),
            Command::QuitDaemon => "QUIT_DAEMON\n".to_string(),
        }
    }

    pub fn decode(line: &str) -> Option<Self> {
        let parts: Vec<&str> = line.trim_end_matches(['\r', '\n']).split('\t').collect();
        match *parts.first()? {
            "ANCHOR" => Some(Command::SetAnchor(Anchor::from_code(parts.get(1)?.parse().ok()?))),
            "OFFSET" => Some(Command::SetOffset(parts.get(1)?.parse().ok()?, parts.get(2)?.parse().ok()?)),
            "GAUGE" => Some(Command::SetGauge(GaugeStyle::from_code(parts.get(1)?.parse().ok()?))),
            "MAX_SHOWN" => Some(Command::SetMaxShown(parts.get(1)?.parse().ok()?)),
            "THEME" => Some(Command::SetTheme(ThemeMode::from_code(parts.get(1)?.parse().ok()?))),
            "PERF" => Some(Command::SetPerf(PerfProfile::from_code(parts.get(1)?.parse().ok()?))),
            "AUTO_ECO" => Some(Command::SetAutoEco(*parts.get(1)? == "1")),
            "INTERVAL" => Some(Command::SetInterval(parts.get(1)?.parse().ok()?)),
            "LOW_THRESH" => Some(Command::SetLowThreshold(parts.get(1)?.parse().ok()?)),
            "SHOW_PCT_CHG" => Some(Command::SetShowPercentCharging(*parts.get(1)? == "1")),
            "LOW_NOTIFY" => Some(Command::SetLowNotify(*parts.get(1)? == "1")),
            "FULL_NOTIFY" => Some(Command::SetFullNotify(*parts.get(1)? == "1")),
            "AUTO_DETECT" => Some(Command::SetAutoDetect(*parts.get(1)? == "1")),
            "MULTI_MON" => Some(Command::SetMultiMonitor(*parts.get(1)? == "1")),
            "REC_HIST" => Some(Command::SetRecordHistory(*parts.get(1)? == "1")),
            "AUTOSTART" => Some(Command::SetAutostart(*parts.get(1)? == "1")),
            "DEV_SHOW" => Some(Command::ToggleDevice {
                key: unescape_field(parts.get(1)?),
                shown: *parts.get(2)? == "1",
            }),
            "DEV_ICON" => Some(Command::SetDeviceIcon {
                key: unescape_field(parts.get(1)?),
                icon: parts
                    .get(2)
                    .and_then(|v| v.parse::<u8>().ok())
                    .and_then(Form::from_code),
            }),
            "DEV_ALIAS" => Some(Command::SetDeviceAlias {
                key: unescape_field(parts.get(1)?),
                alias: unescape_field(parts.get(2).copied().unwrap_or("")),
            }),
            "DEV_LOW" => Some(Command::SetDeviceLowOverride {
                key: unescape_field(parts.get(1)?),
                threshold: parts.get(2).and_then(|v| v.parse::<u8>().ok()),
            }),
            "DEV_FORGET" => Some(Command::ForgetDevice {
                key: unescape_field(parts.get(1)?),
            }),
            "CLEAR_HIST" => Some(Command::ClearHistory),
            "POLL_NOW" => Some(Command::PollNow),
            "QUIT_DAEMON" => Some(Command::QuitDaemon),
            _ => None,
        }
    }
}

impl StateSnapshot {
    /// 序列化为一个以 `BEGIN` 开始、`END` 结束的完整帧块。
    pub fn encode(&self) -> String {
        let c = &self.cfg;
        let mut out = String::with_capacity(512);
        out.push_str(&format!(
            "BEGIN\t{}\t{}\t{}\t{}\t{}\t{}\t{}\t{}\t{}\t{}\t{}\t{}\t{}\t{}\t{}\t{}\t{}\t{}\t{}\t{}\t{}\t{}\t{}\n",
            c.anchor.code(),
            c.h_offset,
            c.v_offset,
            c.interval_minutes,
            c.max_shown,
            c.gauge.code(),
            c.theme_mode.code(),
            c.perf_profile.code(),
            if c.auto_eco_battery { 1 } else { 0 },
            c.low_threshold,
            if c.show_percent_charging { 1 } else { 0 },
            if c.low_notify { 1 } else { 0 },
            if self.autostart { 1 } else { 0 },
            if self.effective_light { 1 } else { 0 },
            self.effective_perf.code(),
            if self.on_battery { 1 } else { 0 },
            self.last_poll_ms,
            self.daemon_mem_kb,
            escape_field(&self.version),
            if c.full_notify { 1 } else { 0 },
            if c.auto_detect { 1 } else { 0 },
            if c.multi_monitor { 1 } else { 0 },
            if c.record_history { 1 } else { 0 },
        ));
        for d in &self.devices {
            out.push_str(&format!(
                "DEV\t{}\t{}\t{}\t{}\t{}\t{}\t{}\t{}\t{}\t{}\t{}\t{}\t{}\t{}\t{}\t{}\n",
                escape_field(&d.key),
                escape_field(&d.plugin_id),
                escape_field(&d.name),
                d.kind.code(),
                d.link.code(),
                d.percent.map(|p| p.to_string()).unwrap_or_else(|| "-".into()),
                if d.charging { 1 } else { 0 },
                if d.shown { 1 } else { 0 },
                d.last_seen,
                d.icon.map(|f| f.code().to_string()).unwrap_or_else(|| "-".into()),
                if d.online { 1 } else { 0 },
                if d.asleep { 1 } else { 0 },
                escape_field(&d.note),
                escape_field(&d.alias),
                d.low_override.map(|v| v.to_string()).unwrap_or_else(|| "-".into()),
                escape_field(&d.sub_cells),
            ));
        }
        out.push_str("END\n");
        out
    }
}

/// 增量解析守护进程发来的行流，凑齐 `BEGIN ... END` 后产出 `StateSnapshot`。
#[derive(Default)]
pub struct SnapshotDecoder {
    current: Option<StateSnapshot>,
}

impl SnapshotDecoder {
    pub fn push_line(&mut self, line: &str) -> Option<StateSnapshot> {
        let line = line.trim_end_matches(['\r', '\n']);
        let parts: Vec<&str> = line.split('\t').collect();
        match *parts.first()? {
            "BEGIN" if parts.len() >= 20 => {
                let mut snap = StateSnapshot::default();
                snap.cfg.anchor = Anchor::from_code(parts[1].parse().unwrap_or(0));
                snap.cfg.h_offset = parts[2].parse().unwrap_or(8);
                snap.cfg.v_offset = parts[3].parse().unwrap_or(0);
                snap.cfg.interval_minutes = parts[4].parse().unwrap_or(15);
                snap.cfg.max_shown = parts[5].parse().unwrap_or(5);
                snap.cfg.gauge = GaugeStyle::from_code(parts[6].parse().unwrap_or(1));
                snap.cfg.theme_mode = ThemeMode::from_code(parts[7].parse().unwrap_or(0));
                snap.cfg.perf_profile = PerfProfile::from_code(parts[8].parse().unwrap_or(1));
                snap.cfg.auto_eco_battery = parts[9] == "1";
                snap.cfg.low_threshold = parts[10].parse().unwrap_or(15);
                snap.cfg.show_percent_charging = parts[11] == "1";
                snap.cfg.low_notify = parts[12] == "1";
                snap.autostart = parts[13] == "1";
                snap.effective_light = parts[14] == "1";
                snap.effective_perf = PerfProfile::from_code(parts[15].parse().unwrap_or(1));
                snap.on_battery = parts[16] == "1";
                snap.last_poll_ms = parts[17].parse().unwrap_or(0);
                snap.daemon_mem_kb = parts[18].parse().unwrap_or(0);
                snap.version = unescape_field(parts[19]);
                if let Some(v) = parts.get(20) {
                    snap.cfg.full_notify = *v == "1";
                }
                if let Some(v) = parts.get(21) {
                    snap.cfg.auto_detect = *v == "1";
                }
                if let Some(v) = parts.get(22) {
                    snap.cfg.multi_monitor = *v == "1";
                }
                if let Some(v) = parts.get(23) {
                    snap.cfg.record_history = *v == "1";
                }
                self.current = Some(snap);
                None
            }
            "DEV" if parts.len() >= 14 => {
                if let Some(snap) = self.current.as_mut() {
                    snap.devices.push(DeviceRecord {
                        key: unescape_field(parts[1]),
                        plugin_id: unescape_field(parts[2]),
                        name: unescape_field(parts[3]),
                        kind: Kind::from_code(parts[4].parse().unwrap_or(4)),
                        link: Link::from_code(parts[5].parse().unwrap_or(0)),
                        percent: parts[6].parse::<u8>().ok(),
                        charging: parts[7] == "1",
                        shown: parts[8] == "1",
                        last_seen: parts[9].parse().unwrap_or(0),
                        icon: parts[10].parse::<u8>().ok().and_then(Form::from_code),
                        online: parts[11] == "1",
                        asleep: parts[12] == "1",
                        note: unescape_field(parts[13]),
                        alias: parts.get(14).map(|s| unescape_field(s)).unwrap_or_default(),
                        low_override: parts.get(15).and_then(|s| s.parse::<u8>().ok()),
                        sub_cells: parts.get(16).map(|s| unescape_field(s)).unwrap_or_default(),
                    });
                }
                None
            }
            "END" => self.current.take(),
            _ => None,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn roundtrip_snapshot_and_command() {
        let mut snap = StateSnapshot {
            version: "0.4.0".into(),
            effective_light: true,
            daemon_mem_kb: 3900,
            ..Default::default()
        };
        snap.devices.push(DeviceRecord {
            key: "dareu-a950".into(),
            plugin_id: "dareu-a950".into(),
            name: "达尔优 A950".into(),
            kind: Kind::Mouse,
            link: Link::Receiver24G,
            percent: Some(85),
            charging: true,
            shown: true,
            last_seen: 123456,
            icon: Some(Form::Mouse),
            online: true,
            asleep: false,
            note: "正常".into(),
            alias: "主力鼠标".into(),
            low_override: Some(20),
            sub_cells: "L 85% · R 80%".into(),
        });
        let encoded = snap.encode();
        let mut dec = SnapshotDecoder::default();
        let mut out = None;
        for line in encoded.lines() {
            if let Some(s) = dec.push_line(line) {
                out = Some(s);
            }
        }
        assert_eq!(out, Some(snap));

        let cmd = Command::SetDeviceIcon {
            key: "dareu-a950".into(),
            icon: Some(Form::Earbuds),
        };
        assert_eq!(Command::decode(&cmd.encode()), Some(cmd));
    }
}
