//! 厂商协议的端点选择、查询和报文编解码。

use crate::hid::{self, HidCollection, Outcome, Reply, TxKind};
use wmon_core::Reading;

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
    AtkBitmouse,
    AtkHoltek,
    NearLink,
    Icarus,
    BlkHeadset,
    AirohaRace,
    Semico,
    SonixFefc,
    MchoseG3,
    Raigor,
}

/// 枚举时一次性选定收发端点，各轮查询复用同一组路径。
pub struct Endpoint {
    pub tx: HidCollection,
    rx: Option<HidCollection>,
}

impl ProtoKind {
    pub fn bind(self, members: &[HidCollection]) -> Option<Endpoint> {
        let mut rx = None;
        let tx = match self {
            Self::Compx17 { .. } => {
                let tx = members
                    .iter()
                    .find(|c| c.usage_page == 0xFF02 && c.feat_len >= 17)?;
                let input = members
                    .iter()
                    .find(|c| c.usage_page == 0xFF01 && c.in_len >= 16)
                    .or_else(|| (tx.in_len >= 16).then_some(tx))?;
                rx = Some(input.clone());
                tx
            }
            Self::Weisheng => members.iter().find(|c| {
                c.usage_page == 0xFF1C && c.usage == 146 && c.out_len >= 8 && c.in_len >= 8
            })?,
            Self::GameSir => members.iter().find(|c| {
                c.usage_page == 0xFFA0 && c.usage == 1 && c.out_len >= 32 && c.in_len >= 14
            })?,
            Self::Sinowealth65 => members.iter().find(|c| c.is_vendor() && c.feat_len >= 65)?,
            Self::Nordic64 => members
                .iter()
                .find(|c| c.is_vendor() && c.out_len >= 64 && c.in_len >= 12)?,
            Self::AtkBitmouse => members.iter().find(|c| {
                c.usage_page == 0xFF05 && c.usage == 0x0001 && c.out_len >= 64 && c.in_len >= 64
            })?,
            Self::AtkHoltek => members.iter().find(|c| {
                c.usage_page == 0xFF10 && c.usage == 0x0001 && c.feat_len >= 9 && c.in_len >= 11
            })?,
            Self::NearLink => members.iter().find(|c| {
                c.usage_page == 0xFFA0 && c.usage == 0x0002 && c.out_len >= 64 && c.in_len >= 23
            })?,
            Self::Icarus => members.iter().find(|c| {
                c.usage_page == 0xFFB2 && c.usage == 0x0001 && c.out_len >= 64 && c.in_len >= 14
            })?,
            Self::BlkHeadset => members.iter().find(|c| {
                c.usage_page == 0xFF90 && c.usage == 0x0001 && c.out_len >= 64 && c.in_len >= 64
            })?,
            Self::AirohaRace => members.iter().find(|c| {
                c.usage_page == 0xFF13 && c.usage == 0x0001 && c.out_len >= 62 && c.in_len >= 62
            })?,
            Self::Semico => members.iter().find(|c| {
                c.usage_page == 0xFF02 && c.usage == 0x0002 && c.out_len >= 65 && c.in_len >= 65
            })?,
            Self::SonixFefc => members.iter().find(|c| {
                c.usage_page == 0xFF80 && c.usage == 0x0001 && c.out_len >= 33 && c.in_len >= 33
            })?,
            Self::MchoseG3 => members.iter().find(|c| {
                c.usage_page == 0xFF01 && c.usage == 0x0010 && c.out_len >= 65 && c.in_len >= 65
            })?,
            Self::Raigor => members.iter().find(|c| {
                c.usage_page == 0xFFB5 && c.usage == 0x0001 && c.out_len >= 8 && c.in_len >= 8
            })?,
        };
        Some(Endpoint { tx: tx.clone(), rx })
    }

    pub fn poll_channel(self, endpoint: &Endpoint, is_wired: bool) -> Option<Reading> {
        let coll = &endpoint.tx;
        match self {
            ProtoKind::Compx17 {
                encoding,
                check_connect,
            } => {
                let tx = coll;
                let rx = endpoint.rx.as_ref();
                let resp = hid::transact(
                    tx,
                    rx,
                    TxKind::FeatureThenInput,
                    0,
                    380,
                    1,
                    &compx17::build(0x08, &[compx17::CMD_BATTERY]),
                    |raw| match compx17::parse_frame(raw, 0x09) {
                        Some(body) if body.first() == Some(&compx17::CMD_BATTERY) => {
                            compx17::parse_battery(body, encoding)
                        }
                        _ => Reply::Foreign,
                    },
                );
                let mut reading = match resp {
                    Outcome::Data(r) => r,
                    Outcome::Asleep => return Some(Reading::default().online(Some(false))),
                    _ => return None,
                };
                // 有线直连时设备必然在线，不再额外发 CMD_CONNECT；无线时查在线位且超时保留在线
                if check_connect && !is_wired {
                    let conn = hid::transact(
                        tx,
                        rx,
                        TxKind::FeatureThenInput,
                        0,
                        200,
                        1,
                        &compx17::build(0x08, &[compx17::CMD_CONNECT]),
                        |raw| match compx17::parse_frame(raw, 0x09) {
                            Some(body) if body.first() == Some(&compx17::CMD_CONNECT) => {
                                match compx17::parse_online(body) {
                                    Some(on) => Reply::Data(Reading::default().online(Some(on))),
                                    None => Reply::Foreign,
                                }
                            }
                            _ => Reply::Foreign,
                        },
                    );
                    if let Outcome::Data(d) = conn {
                        if d.online == Some(false) {
                            reading = reading.online(Some(false)).note("休眠缓存");
                        }
                    } else if matches!(conn, Outcome::Asleep) {
                        reading = reading.online(Some(false)).note("休眠缓存");
                    }
                }
                Some(reading)
            }
            ProtoKind::Weisheng => {
                let resp = hid::transact(
                    coll,
                    None,
                    TxKind::OutputIntr,
                    0,
                    500,
                    1,
                    &weisheng::build(),
                    weisheng::parse,
                );
                match resp {
                    Outcome::Data(r) => Some(r.online(Some(true))),
                    Outcome::Asleep => {
                        Some(Reading::default().online(Some(false)).note("键盘休眠"))
                    }
                    Outcome::Silence | Outcome::Unavailable => {
                        Some(Reading::default().online(Some(false)))
                    }
                }
            }
            ProtoKind::GameSir => {
                let resp = hid::transact(
                    coll,
                    None,
                    TxKind::OutputIntr,
                    0,
                    1500,
                    1,
                    &gamesir::build(),
                    gamesir::parse,
                );
                match resp {
                    Outcome::Data(r) => Some(r),
                    _ => None,
                }
            }
            ProtoKind::Sinowealth65 => {
                let resp = hid::transact(
                    coll,
                    None,
                    TxKind::Feature,
                    0x00,
                    550,
                    2,
                    &sinowealth::build(0x00, sinowealth::CMD_BATTERY),
                    sinowealth::parse,
                );
                match resp {
                    Outcome::Data(r) => Some(r.online(Some(true))),
                    Outcome::Asleep => {
                        Some(Reading::default().online(Some(false)).note("设备休眠"))
                    }
                    _ => None,
                }
            }
            ProtoKind::Nordic64 => {
                let resp = hid::transact(
                    coll,
                    None,
                    TxKind::OutputIntr,
                    0,
                    550,
                    2,
                    &nordic64::build(!is_wired),
                    nordic64::parse,
                );
                match resp {
                    Outcome::Data(r) => Some(r.online(Some(true))),
                    Outcome::Asleep => {
                        Some(Reading::default().online(Some(false)).note("设备休眠"))
                    }
                    _ => None,
                }
            }
            ProtoKind::AtkBitmouse => {
                let resp = hid::transact(
                    coll,
                    None,
                    TxKind::OutputIntr,
                    0,
                    650,
                    1,
                    &atk_bitmouse::build(0x07, is_wired),
                    |raw| atk_bitmouse::parse_val(raw, 0x07),
                );
                match resp {
                    Outcome::Data(mut r) => {
                        if let Outcome::Data(c) = hid::transact(
                            coll,
                            None,
                            TxKind::OutputIntr,
                            0,
                            300,
                            1,
                            &atk_bitmouse::build(0x0F, is_wired),
                            |raw| atk_bitmouse::parse_chg(raw, 0x0F),
                        ) {
                            r.charging = c.charging;
                        }
                        Some(r.online(Some(true)))
                    }
                    _ => Some(Reading::default().online(Some(false))),
                }
            }
            ProtoKind::AtkHoltek => {
                let resp = hid::transact(
                    coll,
                    Some(coll),
                    TxKind::FeatureThenInput,
                    0,
                    650,
                    1,
                    &[0x00, 0x82],
                    |raw| {
                        if raw.len() >= 10 && raw[0] == 0x82 {
                            if raw[9] == 0 {
                                return Reply::Asleep;
                            }
                            let lvl = raw[8] & 0x7F;
                            if (1..=100).contains(&lvl) {
                                return Reply::Data(Reading::new(lvl).charging((raw[8] & 0x80) != 0));
                            }
                        }
                        Reply::Foreign
                    },
                );
                match resp {
                    Outcome::Data(r) => Some(r.online(Some(true))),
                    Outcome::Asleep => Some(Reading::default().online(Some(false))),
                    _ => None,
                }
            }
            ProtoKind::NearLink => {
                let mut req = [0u8; 64];
                req[0] = 0xA0;
                req[1] = 0x02;
                let resp = hid::transact(coll, None, TxKind::OutputIntr, 0, 750, 1, &req, |raw| {
                    if raw.len() >= 23
                        && raw[0] == 0xA1
                        && raw[1] == 0x02
                        && raw[20] == 0x02
                        && raw[21] == 0x25
                        && (1..=100).contains(&raw[22])
                    {
                        return Reply::Data(Reading::new(raw[22]));
                    }
                    Reply::Foreign
                });
                match resp {
                    Outcome::Data(r) => Some(r.online(Some(true))),
                    _ => Some(Reading::default().online(Some(false))),
                }
            }
            ProtoKind::Icarus => {
                let resp = hid::transact(coll, None, TxKind::OutputIntr, 0, 650, 1, &[0x06, 0x05], |raw| {
                    if raw.len() >= 14 && raw[0] == 0x06 && raw[1] == 0x05 && raw[2] == 0x26 && (1..=100).contains(&raw[13]) {
                        return Reply::Data(Reading::new(raw[13]));
                    }
                    Reply::Foreign
                });
                match resp {
                    Outcome::Data(r) => Some(r.online(Some(true))),
                    _ => None,
                }
            }
            ProtoKind::BlkHeadset => {
                let resp = hid::transact(coll, None, TxKind::OutputIntr, 0, 800, 2, &[0x55, 0x65, 0x01], |raw| {
                    if raw.len() >= 2 && raw[0] == 0x55 && raw[1] == 0x0A {
                        return Reply::Asleep;
                    }
                    if raw.len() >= 4 && raw[0] == 0x55 && raw[1] == 0x65 {
                        let st = raw[3];
                        if st == 26 {
                            return Reply::Asleep;
                        }
                        if matches!(st, 0 | 2 | 3 | 4) && raw[2] <= 100 && (st != 0 || raw[2] >= 1) {
                            return Reply::Data(Reading::new(raw[2]).charging(st == 3 || st == 4));
                        }
                    }
                    Reply::Foreign
                });
                match resp {
                    Outcome::Data(r) => Some(r.online(Some(true))),
                    Outcome::Asleep => Some(Reading::default().online(Some(false)).note("耳机已休眠")),
                    _ => None,
                }
            }
            ProtoKind::AirohaRace => {
                let req = [0x06, 0x05, 0x5A, 0x03, 0x00, 0xD6, 0x0C, 0x00];
                let resp = hid::transact(coll, None, TxKind::OutputIntr, 0, 750, 1, &req, |raw| {
                    if raw.len() >= 10 && raw[0] == 0x07 && raw[5] == 0xD6 && raw[6] == 0x0C {
                        let pct = raw[9];
                        if pct <= 100 {
                            return Reply::Data(Reading::new(pct));
                        }
                    }
                    Reply::Foreign
                });
                match resp {
                    Outcome::Data(r) => Some(r.online(Some(true))),
                    _ => None,
                }
            }
            ProtoKind::Semico => {
                let req = [0x00, 0xAA, 0x55, 0xCC, 0x33, 0x0E];
                let resp = hid::transact(coll, None, TxKind::OutputIntr, 0, 600, 1, &req, |raw| {
                    if raw.len() >= 7 && raw[..5] == [0xAA, 0x55, 0xCC, 0x33, 0x0E] {
                        if raw[6] == 0 {
                            return Reply::Asleep;
                        }
                        if raw[6] <= 3 && raw[5] <= 100 {
                            return Reply::Data(Reading::new(raw[5]));
                        }
                    }
                    Reply::Foreign
                });
                match resp {
                    Outcome::Data(r) => Some(r.online(Some(true))),
                    Outcome::Asleep => Some(Reading::default().online(Some(false))),
                    _ => None,
                }
            }
            ProtoKind::SonixFefc => {
                let resp = hid::transact(coll, None, TxKind::OutputIntr, 0, 700, 2, &[0x00, 0xAA, 0x10], |raw| {
                    if raw.len() > 25 && raw[0] == 0x55 && raw[1] == 0x10 && (1..=100).contains(&raw[25]) {
                        return Reply::Data(Reading::new(raw[25]));
                    }
                    Reply::Foreign
                });
                match resp {
                    Outcome::Data(r) => Some(r.online(Some(true))),
                    _ => None,
                }
            }
            ProtoKind::MchoseG3 => {
                let req = [0x00, 0x55, 0x30, 0xA5, 0x0B, 0x2E, 0x01, 0x01, 0x01];
                let resp = hid::transact(coll, None, TxKind::OutputIntr, 0, 650, 1, &req, |raw| {
                    if raw.len() >= 10 && raw[0] == 0xAA && raw[1] == 0x30 && (1..=100).contains(&raw[8]) {
                        return Reply::Data(Reading::new(raw[8]).charging(raw[9] != 0));
                    }
                    Reply::Foreign
                });
                match resp {
                    Outcome::Data(r) => Some(r.online(Some(true))),
                    _ => None,
                }
            }
            ProtoKind::Raigor => {
                let resp = hid::transact(coll, None, TxKind::OutputIntr, 0, 500, 1, &[0xB5, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00], |raw| {
                    for w in raw.windows(2) {
                        if w[0] == 0x94 && (1..=100).contains(&w[1]) {
                            return Reply::Data(Reading::new(w[1]));
                        }
                    }
                    Reply::Foreign
                });
                match resp {
                    Outcome::Data(r) => Some(r.online(Some(true))),
                    _ => None,
                }
            }
        }
    }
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

    pub fn parse_frame(raw: &[u8], report_id: u8) -> Option<&[u8]> {
        if raw.len() >= REPORT_LEN && raw[0] == report_id {
            let f = &raw[..REPORT_LEN];
            return (checksum(f) == f[REPORT_LEN - 1]).then_some(&f[1..REPORT_LEN - 1]);
        }
        // 若驱动剥离了报告 ID，校验和仍包含原始 ID。
        if raw.len() == 16 && checksum(&raw[..15]).wrapping_sub(report_id) == raw[15] {
            return Some(&raw[..15]);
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
        frame
            .iter()
            .take(63)
            .fold(0xA1u8, |acc, b| acc.wrapping_sub(*b))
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

pub mod atk_bitmouse {
    use crate::hid::Reply;
    use wmon_core::Reading;

    pub fn build(cmd: u8, wired: bool) -> [u8; 64] {
        let mut req = [0u8; 64];
        req[0] = 0x08;
        req[2] = 0x72;
        req[3] = 0x02;
        req[5] = if wired { 0x00 } else { 0x01 };
        req[6] = cmd;
        req[7] = 0x01;
        let sum: u32 = req[2..].iter().map(|&b| b as u32).sum();
        req[1] = (sum & 0xFF) as u8;
        req
    }

    pub fn parse_val(raw: &[u8], cmd: u8) -> Reply {
        if raw.len() >= 8 && raw[0] == 0x08 && raw[1] == 0x72 && raw[5] == cmd {
            if raw[2] == 0xFF {
                return Reply::Asleep;
            }
            if raw[7] <= 100 {
                return Reply::Data(Reading::new(raw[7]));
            }
        }
        Reply::Foreign
    }

    pub fn parse_chg(raw: &[u8], cmd: u8) -> Reply {
        if raw.len() >= 8 && raw[0] == 0x08 && raw[1] == 0x72 && raw[5] == cmd && raw[2] != 0xFF {
            return Reply::Data(Reading::default().charging(raw[7] != 0));
        }
        Reply::Foreign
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
    fn compx_stripped_id_still_validates_original_checksum() {
        let mut frame = compx17::build(9, &[4, 0, 0, 0, 0, 8, 0]);
        let body = compx17::parse_frame(&frame[1..], 9).unwrap();
        assert_eq!(
            compx17::parse_battery(body, CompxEncoding::Steps),
            Reply::Data(Reading::new(80))
        );
        frame[6] ^= 1;
        assert!(compx17::parse_frame(&frame[1..], 9).is_none());
        assert!(compx17::parse_frame(&frame, 9).is_none());
    }

    #[test]
    fn family_decoders_handle_charging_and_invalid_percentages() {
        let mut feature = [0, 0, 0, 2, 2, 0, 0x83, 1, 69];
        assert_eq!(
            sinowealth::parse(&feature),
            Reply::Data(Reading::new(69).charging(true))
        );
        feature[8] = 105;
        assert_eq!(sinowealth::parse(&feature), Reply::Foreign);
        let mut frame = [0x41, 0, 0, 1, 0, 0, 0x15, 0x19, 0, 0, 1, 73];
        assert_eq!(
            nordic64::parse(&frame),
            Reply::Data(Reading::new(73).charging(true))
        );
        frame[11] = 101;
        assert_eq!(nordic64::parse(&frame), Reply::Foreign);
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
            compx17::parse_battery(body, CompxEncoding::Percent),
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
