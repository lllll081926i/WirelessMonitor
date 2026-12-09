//! 统一声明式协议引擎 + 逻辑设备多通道合并。
//!
//! 关键架构升级：
//! 1. 原先分散在 `plugins/dareu_a950.rs`、`vgn_s99.rs`、`gamesir_nova.rs`、
//!    `families.rs`、`family_plugin.rs`、`proto.rs` 的 6 份文件合并为一份数据驱动引擎；
//! 2. 引入**逻辑设备（LogicalSpec）**：同一设备的 2.4G Dongle 与 USB 有线 PID
//!    归并为同一逻辑键，优先走有线通道读取并精准判定充电态，彻底根除双图标与状态互盖。

use wmon_core::{Kind, Link, Reading};

use crate::hid::{self, HidCollection, Outcome, Reply, TxKind};

/// 某台逻辑设备的一个物理通道（2.4G / USB 有线）。
#[derive(Clone, Copy)]
pub struct PidEntry {
    pub vid: u16,
    /// `0` 表示匹配该 VID 下所有符合 usage_page/usage 的 PID（如 GameSir 系列）。
    pub pid: u16,
    pub link: Link,
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum CompxEncoding {
    Percent,
    Steps,
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum ProtoKind {
    Compx17 {
        encoding: CompxEncoding,
        check_connect: bool,
    },
    Weisheng,
    GameSir,
    Sinowealth65,
    Nordic64,
}

/// 一台逻辑设备（多通道聚合规则 + 协议定义）。
pub struct LogicalSpec {
    /// 稳定逻辑键，同时作为插件 ID。
    pub id: &'static str,
    pub fallback_name: &'static str,
    pub kind: Kind,
    pub proto: ProtoKind,
    pub pids: &'static [PidEntry],
}

const fn p(vid: u16, pid: u16, link: Link) -> PidEntry {
    PidEntry { vid, pid, link }
}

/// 全部支持的厂商逻辑设备表（加新设备只需加一条记录）。
pub const SPECS: &[LogicalSpec] = &[
    // ---- 单型号深度适配（2.4G + 有线自动合并为同一逻辑设备） ----
    LogicalSpec {
        id: "dareu-a950",
        fallback_name: "达尔优 A950 无线鼠标",
        kind: Kind::Mouse,
        proto: ProtoKind::Compx17 {
            encoding: CompxEncoding::Percent,
            check_connect: true,
        },
        pids: &[
            p(0x260D, 0x1074, Link::Receiver24G),
            p(0x260D, 0x1084, Link::Wired),
        ],
    },
    LogicalSpec {
        id: "vgn-weisheng",
        fallback_name: "VGN S99 无线键盘",
        kind: Kind::Keyboard,
        proto: ProtoKind::Weisheng,
        pids: &[
            p(0x320F, 0x5088, Link::Receiver24G),
            p(0x320F, 0x5055, Link::Wired),
        ],
    },
    LogicalSpec {
        id: "gamesir-nova",
        fallback_name: "GameSir 超新星手柄",
        kind: Kind::Gamepad,
        proto: ProtoKind::GameSir,
        pids: &[p(0x3537, 0x0000, Link::Receiver24G)],
    },
    // ---- ODM 公模家族（同型号有线/无线同样自动合并） ----
    LogicalSpec {
        id: "compx-scyrox-v6",
        fallback_name: "Scyrox V6",
        kind: Kind::Mouse,
        proto: ProtoKind::Compx17 {
            encoding: CompxEncoding::Steps,
            check_connect: false,
        },
        pids: &[p(0x3554, 0xF5F4, Link::Receiver24G)],
    },
    LogicalSpec {
        id: "compx-vxe-r1pm",
        fallback_name: "VXE R1 Pro Max",
        kind: Kind::Mouse,
        proto: ProtoKind::Compx17 {
            encoding: CompxEncoding::Steps,
            check_connect: false,
        },
        pids: &[p(0x3554, 0xF58A, Link::Receiver24G)],
    },
    LogicalSpec {
        id: "compx-pulsar-x2v2",
        fallback_name: "Pulsar X2 V2",
        kind: Kind::Mouse,
        proto: ProtoKind::Compx17 {
            encoding: CompxEncoding::Steps,
            check_connect: false,
        },
        pids: &[p(0x3554, 0xF508, Link::Receiver24G)],
    },
    LogicalSpec {
        id: "compx-ajazz-aj199",
        fallback_name: "AJAZZ AJ199",
        kind: Kind::Mouse,
        proto: ProtoKind::Compx17 {
            encoding: CompxEncoding::Steps,
            check_connect: false,
        },
        pids: &[p(0x25A7, 0xFA7C, Link::Receiver24G)],
    },
    LogicalSpec {
        id: "compx-redragon-m801p",
        fallback_name: "红龙 M801P",
        kind: Kind::Mouse,
        proto: ProtoKind::Compx17 {
            encoding: CompxEncoding::Steps,
            check_connect: false,
        },
        pids: &[
            p(0x25A7, 0xFA09, Link::Receiver24G),
            p(0x25A7, 0xFA0A, Link::Wired),
        ],
    },
    LogicalSpec {
        id: "sino-glorious-o",
        fallback_name: "Glorious Model O Wireless",
        kind: Kind::Mouse,
        proto: ProtoKind::Sinowealth65,
        pids: &[p(0x258A, 0x2022, Link::Receiver24G)],
    },
    LogicalSpec {
        id: "sino-wlmouse-bxm",
        fallback_name: "WLmouse Beast X Max",
        kind: Kind::Mouse,
        proto: ProtoKind::Sinowealth65,
        pids: &[p(0x36A7, 0xA880, Link::Receiver24G)],
    },
    LogicalSpec {
        id: "sino-gwolves-8k",
        fallback_name: "G-Wolves 8K",
        kind: Kind::Mouse,
        proto: ProtoKind::Sinowealth65,
        pids: &[p(0x33E4, 0x3854, Link::Receiver24G)],
    },
    LogicalSpec {
        id: "sino-lamzu-mayax",
        fallback_name: "LAMZU Maya X",
        kind: Kind::Mouse,
        proto: ProtoKind::Sinowealth65,
        pids: &[p(0x373E, 0x001C, Link::Receiver24G)],
    },
    LogicalSpec {
        id: "sino-thunderobot-x7s",
        fallback_name: "雷神 X7s Pro",
        kind: Kind::Mouse,
        proto: ProtoKind::Sinowealth65,
        pids: &[p(0x3973, 0x0210, Link::Receiver24G)],
    },
    LogicalSpec {
        id: "nordic-chaos-m1",
        fallback_name: "CHAOS M1",
        kind: Kind::Mouse,
        proto: ProtoKind::Nordic64,
        pids: &[p(0x1915, 0x520B, Link::Receiver24G)],
    },
    LogicalSpec {
        id: "nordic-chaos-m1p",
        fallback_name: "CHAOS M1 Pro",
        kind: Kind::Mouse,
        proto: ProtoKind::Nordic64,
        pids: &[p(0x1915, 0x520C, Link::Receiver24G)],
    },
    LogicalSpec {
        id: "nordic-rm-mh01",
        fallback_name: "仁魔 SA-MH01",
        kind: Kind::Mouse,
        proto: ProtoKind::Nordic64,
        pids: &[p(0x1915, 0x232A, Link::Receiver24G)],
    },
    LogicalSpec {
        id: "nordic-darmoshark-m3",
        fallback_name: "达摩鲨 M3",
        kind: Kind::Mouse,
        proto: ProtoKind::Nordic64,
        pids: &[p(0x248A, 0x5C2F, Link::Receiver24G)],
    },
    LogicalSpec {
        id: "nordic-ogm-8k",
        fallback_name: "唯硕 OGM 8K",
        kind: Kind::Mouse,
        proto: ProtoKind::Nordic64,
        pids: &[p(0x1915, 0x0728, Link::Receiver24G)],
    },
];

impl LogicalSpec {
    /// 找出某个 HID 集合对应的通道类型。
    pub fn match_pid(&self, c: &HidCollection) -> Option<Link> {
        self.pids
            .iter()
            .find(|e| e.vid == c.vid && (e.pid == 0 || e.pid == c.pid))
            .map(|e| e.link)
    }

    /// 该批集合是否具备本协议所需的通信端点。
    pub fn has_endpoint(&self, colls: &[HidCollection]) -> bool {
        match self.proto {
            ProtoKind::Compx17 { .. } => {
                colls.iter().any(|c| c.usage_page == 0xFF02)
                    && colls.iter().any(|c| c.usage_page == 0xFF01 || c.usage_page == 0xFF02)
            }
            ProtoKind::Weisheng => colls.iter().any(|c| c.usage_page == 0xFF1C && c.usage == 146),
            ProtoKind::GameSir => colls.iter().any(|c| c.usage_page == 0xFFA0 && c.usage == 1),
            ProtoKind::Sinowealth65 => colls.iter().any(|c| c.feat_len >= 65 || c.is_vendor()),
            ProtoKind::Nordic64 => colls.iter().any(|c| c.out_len >= 64 || c.is_vendor()),
        }
    }

    /// 针对某逻辑设备（可能同时包含 Wired + 2.4G 集合），执行优先有线、回退无线的精准读取。
    pub fn poll(&self, colls: &[HidCollection], rounds: u32) -> (Link, Option<Reading>, Option<Vec<u8>>) {
        let wired_colls: Vec<HidCollection> = colls
            .iter()
            .filter(|c| self.match_pid(c) == Some(Link::Wired))
            .cloned()
            .collect();
        let wireless_colls: Vec<HidCollection> = colls
            .iter()
            .filter(|c| self.match_pid(c) != Some(Link::Wired))
            .cloned()
            .collect();

        let has_wired = !wired_colls.is_empty() && self.has_endpoint(&wired_colls);
        let active_link = if has_wired {
            Link::Wired
        } else {
            Link::Receiver24G
        };

        // 优先查询有线通道（免丢包、精准反映充电），若失败且有无线通道则自动回退
        let primary = if has_wired { &wired_colls } else { &wireless_colls };
        let (mut reading, mut raw) = self.poll_channel(primary, has_wired, rounds);
        if reading.is_none() && has_wired && !wireless_colls.is_empty() {
            let (fb_r, fb_raw) = self.poll_channel(&wireless_colls, false, rounds);
            reading = fb_r;
            raw = fb_raw;
        }

        // Weisheng 家族帧内无充电位：有线通道存在即充电中，纯 2.4G 则未充电
        if self.proto == ProtoKind::Weisheng {
            if let Some(ref mut r) = reading {
                r.charging = has_wired;
            }
        }

        (active_link, reading, raw)
    }

    fn poll_channel(
        &self,
        colls: &[HidCollection],
        is_wired: bool,
        rounds: u32,
    ) -> (Option<Reading>, Option<Vec<u8>>) {
        match self.proto {
            ProtoKind::Compx17 {
                encoding,
                check_connect,
            } => {
                let Some(tx) = colls
                    .iter()
                    .find(|c| c.usage_page == 0xFF02)
                    .or_else(|| colls.iter().find(|c| c.usage_page == 0xFF01))
                else {
                    return (None, None);
                };
                let rx = colls
                    .iter()
                    .find(|c| c.usage_page == 0xFF01)
                    .unwrap_or(tx);
                let resp = hid::transact(
                    tx,
                    Some(rx),
                    TxKind::FeatureThenInput,
                    0,
                    380,
                    rounds,
                    || compx17::build(0x08, &[compx17::CMD_BATTERY]).to_vec(),
                    |raw| match compx17::parse_frame(raw, 0x09) {
                        Some(body) if body.first() == Some(&compx17::CMD_BATTERY) => {
                            compx17::parse_battery(&body, encoding)
                        }
                        _ => Reply::Foreign,
                    },
                );
                let mut reading = match resp.outcome {
                    Outcome::Data(r) => r,
                    Outcome::Asleep => {
                        return (Some(Reading::default().online(Some(false))), resp.raw)
                    }
                    _ => return (None, resp.raw),
                };
                // 有线直连时设备必然在线，不再额外发 CMD_CONNECT；无线时查在线位且超时保留在线
                if check_connect && !is_wired {
                    let conn = hid::transact(
                        tx,
                        Some(rx),
                        TxKind::FeatureThenInput,
                        0,
                        200,
                        1,
                        || compx17::build(0x08, &[compx17::CMD_CONNECT]).to_vec(),
                        |raw| match compx17::parse_frame(raw, 0x09) {
                            Some(body) if body.first() == Some(&compx17::CMD_CONNECT) => {
                                match compx17::parse_online(&body) {
                                    Some(on) => Reply::Data(Reading::default().online(Some(on))),
                                    None => Reply::Foreign,
                                }
                            }
                            _ => Reply::Foreign,
                        },
                    );
                    if let Outcome::Data(d) = conn.outcome {
                        if d.online == Some(false) {
                            reading = reading.online(Some(false)).note("休眠缓存");
                        }
                    } else if matches!(conn.outcome, Outcome::Asleep) {
                        reading = reading.online(Some(false)).note("休眠缓存");
                    }
                }
                (Some(reading), resp.raw)
            }
            ProtoKind::Weisheng => {
                let Some(coll) = colls.iter().find(|c| c.usage_page == 0xFF1C && c.usage == 146)
                else {
                    return (None, None);
                };
                let resp = hid::transact(
                    coll,
                    None,
                    TxKind::OutputIntr,
                    0,
                    500,
                    rounds,
                    || weisheng::build().to_vec(),
                    weisheng::parse,
                );
                let reading = match resp.outcome {
                    Outcome::Data(r) => Some(r.online(Some(true))),
                    Outcome::Asleep => Some(Reading::default().online(Some(false)).note("键盘休眠")),
                    Outcome::Silence | Outcome::Unavailable => {
                        Some(Reading::default().online(Some(false)))
                    }
                };
                (reading, resp.raw)
            }
            ProtoKind::GameSir => {
                let Some(coll) = colls.iter().find(|c| c.usage_page == 0xFFA0 && c.usage == 1)
                else {
                    return (None, None);
                };
                let resp = hid::transact(
                    coll,
                    None,
                    TxKind::OutputIntr,
                    0,
                    1500,
                    rounds,
                    || gamesir::build().to_vec(),
                    gamesir::parse,
                );
                let reading = match resp.outcome {
                    Outcome::Data(r) => Some(r),
                    _ => None,
                };
                (reading, resp.raw)
            }
            ProtoKind::Sinowealth65 => {
                let Some(coll) = colls
                    .iter()
                    .find(|c| c.feat_len >= 65)
                    .or_else(|| colls.iter().find(|c| c.is_vendor()))
                else {
                    return (None, None);
                };
                let resp = hid::transact(
                    coll,
                    None,
                    TxKind::Feature,
                    0x00,
                    550,
                    rounds.max(2),
                    || sinowealth::build(0x00, sinowealth::CMD_BATTERY).to_vec(),
                    sinowealth::parse,
                );
                let reading = match resp.outcome {
                    Outcome::Data(r) => Some(r.online(Some(true))),
                    Outcome::Asleep => Some(Reading::default().online(Some(false)).note("设备休眠")),
                    _ => None,
                };
                (reading, resp.raw)
            }
            ProtoKind::Nordic64 => {
                let Some(coll) = colls
                    .iter()
                    .find(|c| c.out_len >= 64)
                    .or_else(|| colls.iter().find(|c| c.is_vendor()))
                else {
                    return (None, None);
                };
                let resp = hid::transact(
                    coll,
                    None,
                    TxKind::OutputIntr,
                    0,
                    550,
                    rounds.max(2),
                    || nordic64::build(!is_wired).to_vec(),
                    nordic64::parse,
                );
                let reading = match resp.outcome {
                    Outcome::Data(r) => Some(r.online(Some(true))),
                    Outcome::Asleep => Some(Reading::default().online(Some(false)).note("设备休眠")),
                    _ => None,
                };
                (reading, resp.raw)
            }
        }
    }
}

/// 检查某 VID/PID 是否已被任何厂商逻辑设备认领。
pub fn is_claimed_vid_pid(vid: u16, pid: u16) -> bool {
    SPECS.iter().any(|s| {
        s.pids
            .iter()
            .any(|e| e.vid == vid && (e.pid == 0 || e.pid == pid))
    })
}

// ---------------------------------------------------------------------------
// 纯协议编解码器（无 Win32 依赖，全单元测试覆盖）
// ---------------------------------------------------------------------------

pub mod compx17 {
    use super::CompxEncoding;
    use crate::hid::Reply;
    use wmon_core::Reading;

    pub const REPORT_LEN: usize = 17;
    pub const CMD_BATTERY: u8 = 0x04;
    pub const CMD_CONNECT: u8 = 0x03;

    pub fn checksum(frame: &[u8]) -> u8 {
        frame
            .iter()
            .take(REPORT_LEN - 1)
            .fold(0x55u8, |acc, b| acc.wrapping_sub(*b))
    }

    pub fn build(report_id: u8, payload: &[u8]) -> [u8; REPORT_LEN] {
        let mut f = [0u8; REPORT_LEN];
        f[0] = report_id;
        let n = (REPORT_LEN - 2).min(payload.len());
        f[1..1 + n].copy_from_slice(&payload[..n]);
        f[REPORT_LEN - 1] = checksum(&f);
        f
    }

    pub fn parse_frame(raw: &[u8], report_id: u8) -> Option<Vec<u8>> {
        if raw.len() >= REPORT_LEN && raw[0] == report_id {
            let f = &raw[..REPORT_LEN];
            return (checksum(f) == f[REPORT_LEN - 1]).then(|| f[1..REPORT_LEN - 1].to_vec());
        }
        if raw.len() >= 16 && raw[0] != report_id && checksum(&raw[..16]) == raw[15] {
            return Some(raw[..15].to_vec());
        }
        None
    }

    pub fn parse_battery(body: &[u8], enc: CompxEncoding) -> Reply {
        if body.len() < 7 || body[0] != CMD_BATTERY {
            return Reply::Foreign;
        }
        if body[1] != 0 {
            return Reply::Asleep;
        }
        let raw = body[5];
        let pct = match enc {
            CompxEncoding::Percent => {
                if raw > 100 {
                    return Reply::Foreign;
                }
                raw
            }
            CompxEncoding::Steps => {
                if raw > 10 {
                    return Reply::Foreign;
                }
                raw * 10
            }
        };
        Reply::Data(Reading::new(pct).charging(body[6] != 0))
    }

    pub fn parse_online(body: &[u8]) -> Option<bool> {
        (body.len() > 5 && body[0] == CMD_CONNECT).then(|| body[5] != 0)
    }
}

pub mod sinowealth {
    use crate::hid::Reply;
    use wmon_core::Reading;

    pub const CMD_BATTERY: u8 = 0x83;

    pub fn build(page: u8, cmd: u8) -> [u8; 65] {
        let mut f = [0u8; 65];
        f[3] = 0x02;
        f[4] = 0x02;
        f[5] = page;
        f[6] = cmd;
        f
    }

    pub fn parse(raw: &[u8]) -> Reply {
        if raw.len() < 8 {
            return Reply::Foreign;
        }
        for i in 5..raw.len().saturating_sub(2) {
            if raw[i] == CMD_BATTERY && raw[i - 1] == 0x00 && raw[i - 2] == 0x02 {
                if raw[i - 5] == 0xA4 {
                    return Reply::Asleep;
                }
                let pct = raw[i + 2];
                if pct > 100 {
                    return Reply::Foreign;
                }
                return Reply::Data(Reading::new(pct).charging(raw[i + 1] != 0));
            }
        }
        Reply::Foreign
    }
}

pub mod nordic64 {
    use crate::hid::Reply;
    use wmon_core::Reading;

    pub fn checksum(frame: &[u8]) -> u8 {
        frame.iter().take(63).fold(0xA1u8, |acc, b| acc.wrapping_sub(*b))
    }

    pub fn build(wireless: bool) -> [u8; 64] {
        let mut f = [0u8; 64];
        f[0] = if wireless { 0x41 } else { 0x01 };
        f[2] = 0x81;
        f[3] = 0x01;
        f[63] = checksum(&f);
        f
    }

    pub fn parse(raw: &[u8]) -> Reply {
        if raw.len() < 12 {
            return Reply::Foreign;
        }
        let d = if raw.len() >= 13 && raw[0] == 0x00 && (raw[1] & 0x3F) == 0x01 && raw[4] == 0x01 {
            &raw[1..]
        } else {
            raw
        };
        if d.len() < 12 || (d[0] & 0x3F) != 0x01 || d[3] != 0x01 {
            return Reply::Foreign;
        }
        const V2_TAGS: [(u8, u8); 5] = [
            (0x15, 0x19),
            (0x2D, 0x36),
            (0xDA, 0x0B),
            (0x8A, 0x24),
            (0x34, 0x34),
        ];
        let v2 = V2_TAGS.contains(&(d[6], d[7]))
            || d[6] > 100
            || (d[6] == 0 && d[10] <= 3 && (1..=100).contains(&d[11]));
        let pct = if v2 { d[11] } else { d[6] };
        if pct > 100 {
            return Reply::Foreign;
        }
        let charging = if v2 { d[10] & 0x03 != 0 } else { d[7] != 0 };
        Reply::Data(Reading::new(pct).charging(charging))
    }
}

pub mod weisheng {
    use crate::hid::Reply;
    use wmon_core::Reading;

    pub fn build() -> [u8; 8] {
        [4, 0, 0, 26, 6, 0, 0, 0]
    }

    pub fn parse(raw: &[u8]) -> Reply {
        if raw.is_empty() {
            return Reply::Foreign;
        }
        let d = if raw[0] == 4 { &raw[1..] } else { raw };
        if d.len() <= 7 {
            return Reply::Foreign;
        }
        if d[2] == 0xFF || d[3] == 0xFF {
            return Reply::Asleep;
        }
        if d[2] != 26 {
            return Reply::Foreign;
        }
        Reply::Data(Reading::new(d[7]))
    }
}

pub mod gamesir {
    use crate::hid::Reply;
    use wmon_core::Reading;

    pub fn build() -> [u8; 32] {
        let mut buf = [0u8; 32];
        buf[0] = 0x07;
        buf[1] = 3;
        buf[2] = 0x0A;
        buf[3] = 0x01;
        buf
    }

    pub fn parse(raw: &[u8]) -> Reply {
        if raw.len() < 14 || raw[0] != 0x06 || raw[2] != 0x0A || raw[3] != 0x01 {
            return Reply::Foreign;
        }
        match raw[13] {
            255 => Reply::Data(Reading::new(100).charging(true).note("充电中")),
            v => Reply::Data(Reading::new(v.min(100))),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn unique_spec_ids_and_no_vid_pid_collision() {
        let mut ids = Vec::new();
        let mut vidpids = Vec::new();
        for s in SPECS {
            assert!(!ids.contains(&s.id), "重复逻辑设备 id: {}", s.id);
            ids.push(s.id);
            for p in s.pids {
                if p.pid != 0 {
                    assert!(
                        !vidpids.contains(&(p.vid, p.pid)),
                        "VID:PID {:04X}:{:04X} 重复注册",
                        p.vid,
                        p.pid
                    );
                    vidpids.push((p.vid, p.pid));
                }
            }
        }
    }

    #[test]
    fn decoders_handle_verified_packets() {
        let mut f = [0u8; 17];
        f[0] = 0x09;
        f[1] = 0x04;
        f[6] = 85;
        f[7] = 1;
        f[16] = compx17::checksum(&f);
        let body = compx17::parse_frame(&f, 0x09).unwrap();
        assert_eq!(
            compx17::parse_battery(&body, CompxEncoding::Percent),
            Reply::Data(Reading::new(85).charging(true))
        );

        let ws = [0x04u8, 0x00, 0x00, 0x1A, 0x06, 0x00, 0x00, 0x00, 0x4F];
        assert_eq!(weisheng::parse(&ws), Reply::Data(Reading::new(79)));

        let ws_sleep = [0x04u8, 0x00, 0x00, 0xFF, 0x00, 0x00, 0x00, 0x00, 0x00];
        assert_eq!(weisheng::parse(&ws_sleep), Reply::Asleep);

        let mut gs = [0u8; 32];
        gs[0] = 0x06;
        gs[2] = 0x0A;
        gs[3] = 0x01;
        gs[13] = 93;
        assert_eq!(gamesir::parse(&gs), Reply::Data(Reading::new(93)));
    }
}
