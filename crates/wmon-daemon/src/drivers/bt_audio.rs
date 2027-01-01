//! 蓝牙音频多仓（TWS 左/右耳/充电仓）只读 RFCOMM 协议引擎（纯 Rust Winsock2 `AF_BTH`，零外部依赖）。
//!
//! 覆盖 Windows 蓝牙属性默认不暴露或仅报单一总电量的主流蓝牙耳机：
//! - **Nothing / CMF**（Ear / Ear (2) / Ear (a) / Ear (3a) / CMF Buds 等，NT Link `0xC007`）
//! - **Sony Headphones Connect**（WH-1000XM3/4/5、WF-1000XM3/4/5、WF-C510、LinkBuds 等，MDR v1/v2）
//! - **Samsung Galaxy Buds**（Buds / Buds+ / Live / Pro / 2 / 2 Pro / FE / 3 / 3 Pro，SPP `0x60`/`0x61`）
//! - **Anker Soundcore**（Life Q30/Q35/Q45、Liberty 2/3/4/5、Space One/A40 等，RFCOMM `01 03`/`01 04`）
//!
//! 任务栏只显示较低一只耳机电量（简洁不拥挤），同时通过 `Reading::sub_cells` 把
//! `L XX% · R YY% · 仓 ZZ%` 同步给悬停提示与 GPUI 设置中心！

use std::sync::OnceLock;
use std::time::{Duration, Instant};

use wmon_core::{Kind, Link, Reading};

use crate::discovery::PolledDevice;

// ---------------------------------------------------------------------------
// 最小 Winsock2 RFCOMM FFI（仅针对已连接的匹配蓝牙音频设备，超时严格控在 <= 2s）
// ---------------------------------------------------------------------------

const AF_BTH: i32 = 32;
const SOCK_STREAM: i32 = 1;
const BTHPROTO_RFCOMM: i32 = 3;
const FIONBIO: i32 = -2147195266; // 0x8004667E
const WSAEWOULDBLOCK: i32 = 10035;
const INVALID_SOCKET: usize = !0usize;

#[repr(C)]
#[derive(Clone, Copy)]
pub(crate) struct BtGuid {
    data1: u32,
    data2: u16,
    data3: u16,
    data4: [u8; 8],
}

#[repr(C, packed)]
struct SockAddrBth {
    family: u16,
    bt_addr: u64,
    service_class_id: BtGuid,
    port: u32,
}

#[repr(C)]
struct FdSet {
    fd_count: u32,
    fd_array: [usize; 64],
}

#[repr(C)]
struct TimeVal {
    tv_sec: i32,
    tv_usec: i32,
}

#[link(name = "ws2_32")]
extern "system" {
    fn WSAStartup(ver: u16, data: *mut [u8; 512]) -> i32;
    fn WSAGetLastError() -> i32;
    fn socket(af: i32, ty: i32, proto: i32) -> usize;
    fn ioctlsocket(s: usize, cmd: i32, argp: *mut u32) -> i32;
    fn connect(s: usize, name: *const u8, namelen: i32) -> i32;
    fn select(nfds: i32, readfds: *mut FdSet, writefds: *mut FdSet, exceptfds: *mut FdSet, timeout: *const TimeVal) -> i32;
    fn send(s: usize, buf: *const u8, len: i32, flags: i32) -> i32;
    fn recv(s: usize, buf: *mut u8, len: i32, flags: i32) -> i32;
    fn closesocket(s: usize) -> i32;
}

fn ensure_wsa() -> bool {
    static OK: OnceLock<bool> = OnceLock::new();
    *OK.get_or_init(|| unsafe {
        let mut data = [0u8; 512];
        WSAStartup(0x0202, &mut data) == 0
    })
}

fn wait_socket(s: usize, for_write: bool, timeout_ms: i32) -> bool {
    let mut set = FdSet { fd_count: 1, fd_array: [0; 64] };
    set.fd_array[0] = s;
    let mut err = FdSet { fd_count: 1, fd_array: [0; 64] };
    err.fd_array[0] = s;
    let tv = TimeVal {
        tv_sec: timeout_ms.max(1) / 1000,
        tv_usec: (timeout_ms.max(1) % 1000) * 1000,
    };
    let rc = unsafe {
        if for_write {
            select(0, std::ptr::null_mut(), &mut set, &mut err, &tv)
        } else {
            select(0, &mut set, std::ptr::null_mut(), &mut err, &tv)
        }
    };
    rc > 0 && set.fd_count > 0 && err.fd_count == 0
}

struct Rfcomm {
    sock: usize,
}

impl Rfcomm {
    fn connect(addr: u64, uuid: BtGuid, timeout_ms: i32) -> Option<Self> {
        if !ensure_wsa() {
            return None;
        }
        let s = unsafe { socket(AF_BTH, SOCK_STREAM, BTHPROTO_RFCOMM) };
        if s == INVALID_SOCKET {
            return None;
        }
        let mut nb = 1u32;
        unsafe { ioctlsocket(s, FIONBIO, &mut nb) };
        let sa = SockAddrBth {
            family: AF_BTH as u16,
            bt_addr: addr,
            service_class_id: uuid,
            port: 0,
        };
        let rc = unsafe {
            connect(
                s,
                (&sa as *const SockAddrBth).cast(),
                std::mem::size_of::<SockAddrBth>() as i32,
            )
        };
        let ok = rc == 0 || (unsafe { WSAGetLastError() } == WSAEWOULDBLOCK && wait_socket(s, true, timeout_ms));
        if ok {
            Some(Self { sock: s })
        } else {
            unsafe { closesocket(s) };
            None
        }
    }

    fn send_all(&self, data: &[u8]) -> bool {
        unsafe { send(self.sock, data.as_ptr(), data.len() as i32, 0) == data.len() as i32 }
    }

    fn recv_chunk(&self, out: &mut Vec<u8>, timeout_ms: i32) -> bool {
        if !wait_socket(self.sock, false, timeout_ms) {
            return false;
        }
        let mut buf = [0u8; 512];
        let n = unsafe { recv(self.sock, buf.as_mut_ptr(), buf.len() as i32, 0) };
        if n <= 0 {
            return false;
        }
        out.extend_from_slice(&buf[..n as usize]);
        true
    }
}

impl Drop for Rfcomm {
    fn drop(&mut self) {
        unsafe { closesocket(self.sock) };
    }
}

fn format_tws_cells(left: Option<u8>, right: Option<u8>, case: Option<u8>) -> Option<String> {
    let mut parts = Vec::new();
    if let Some(l) = left {
        parts.push(format!("L {l}%"));
    }
    if let Some(r) = right {
        parts.push(format!("R {r}%"));
    }
    if let Some(c) = case {
        parts.push(format!("仓 {c}%"));
    }
    (!parts.is_empty()).then(|| parts.join(" · "))
}

fn pick_tws_main(left: Option<u8>, right: Option<u8>, case: Option<u8>) -> Option<u8> {
    match (left, right) {
        (Some(l), Some(r)) => Some(l.min(r)),
        (Some(v), None) | (None, Some(v)) => Some(v),
        (None, None) => case,
    }
}

// ===========================================================================
// 1. Nothing / CMF Audio (NT Link RFCOMM, CRC16-MODBUS)
// ===========================================================================

pub mod nothing_ear {
    use super::*;

    pub const UUID_NT_LINK: BtGuid = BtGuid {
        data1: 0xAEAC4A03,
        data2: 0xDFF5,
        data3: 0x498F,
        data4: [0x84, 0x3A, 0x34, 0x48, 0x7C, 0xF1, 0x33, 0xEB],
    };

    pub fn matches_name(lower: &str) -> bool {
        let brand = lower.contains("nothing") || lower.contains("cmf");
        (brand && (lower.contains("ear") || lower.contains("buds") || lower.contains("headphone") || lower.contains("neckband")))
            || lower.contains("ear (")
            || lower.contains("ear 3a")
    }

    pub fn crc16_modbus(data: &[u8]) -> u16 {
        let mut crc = 0xFFFFu16;
        for &b in data {
            crc ^= b as u16;
            for _ in 0..8 {
                crc = if (crc & 1) != 0 { (crc >> 1) ^ 0xA001 } else { crc >> 1 };
            }
        }
        crc
    }

    pub fn build_query(seq: u8) -> [u8; 10] {
        let mut f = [0x55, 0x60, 0x01, 0x07, 0xC0, 0x00, 0x00, seq, 0, 0];
        let crc = crc16_modbus(&f[..8]);
        f[8] = (crc & 0xFF) as u8;
        f[9] = (crc >> 8) as u8;
        f
    }

    pub fn parse(data: &[u8]) -> Option<Reading> {
        let mut found = None;
        let mut i = 0usize;
        while i + 10 <= data.len() {
            if data[i] != 0x55 || data[i + 1] != 0x60 || data[i + 2] != 0x01 {
                i += 1;
                continue;
            }
            let plen = data[i + 5] as usize;
            let total = 8 + plen + 2;
            if i + total > data.len() {
                i += 1;
                continue;
            }
            let crc = u16::from_le_bytes([data[i + 8 + plen], data[i + 9 + plen]]);
            if crc16_modbus(&data[i..i + 8 + plen]) != crc {
                i += 1;
                continue;
            }
            let cmd = u16::from_le_bytes([data[i + 3], data[i + 4]]);
            if (cmd == 0xC007 || cmd == 0xE001) && plen >= 1 {
                let p = &data[i + 8..i + 8 + plen];
                let count = p[0] as usize;
                if count * 2 < plen {
                    let (mut l, mut r, mut c, mut body) = (None, None, None, None);
                    let mut chg = false;
                    for k in 0..count {
                        let id = p[1 + k * 2];
                        let st = p[2 + k * 2];
                        let pct = st & 0x7F;
                        let is_c = (st & 0x80) != 0;
                        if pct > 100 {
                            continue;
                        }
                        match id {
                            0x02 => { l = Some(pct); chg |= is_c; }
                            0x03 => { r = Some(pct); chg |= is_c; }
                            0x04 => { c = Some(pct); }
                            0x06 => { body = Some(pct); chg |= is_c; }
                            _ => {}
                        }
                    }
                    if let Some(b) = body {
                        found = Some(Reading::new(b).charging(chg));
                    } else if let Some(main_p) = pick_tws_main(l, r, c) {
                        let mut rd = Reading::new(main_p).charging(chg);
                        if let Some(cells) = format_tws_cells(l, r, c) {
                            rd = rd.sub_cells(cells);
                        }
                        found = Some(rd);
                    }
                }
            }
            i += total;
        }
        found
    }

    pub fn query(addr: u64) -> Option<Reading> {
        let s = Rfcomm::connect(addr, UUID_NT_LINK, 1600)?;
        if !s.send_all(&build_query(1)) {
            return None;
        }
        let mut buf = Vec::new();
        let deadline = Instant::now() + Duration::from_millis(1400);
        while Instant::now() < deadline && buf.len() < 4096 {
            let left = deadline.saturating_duration_since(Instant::now()).as_millis() as i32;
            if !s.recv_chunk(&mut buf, left.max(50)) {
                break;
            }
            if let Some(rd) = parse(&buf) {
                return Some(rd);
            }
        }
        None
    }
}

// ===========================================================================
// 2. Samsung Galaxy Buds (SPP RFCOMM, CRC16-XMODEM)
// ===========================================================================

pub mod galaxy_buds {
    use super::*;

    pub const UUID_SPP: BtGuid = BtGuid {
        data1: 0x00001101,
        data2: 0x0000,
        data3: 0x1000,
        data4: [0x80, 0x00, 0x00, 0x80, 0x5F, 0x9B, 0x34, 0xFB],
    };

    pub fn matches_name(lower: &str) -> bool {
        lower.contains("galaxy buds")
    }

    pub fn crc16_xmodem(data: &[u8]) -> u16 {
        let mut crc = 0u16;
        for &b in data {
            crc ^= (b as u16) << 8;
            for _ in 0..8 {
                crc = if (crc & 0x8000) != 0 { (crc << 1) ^ 0x1021 } else { crc << 1 };
            }
        }
        crc
    }

    pub fn parse(data: &[u8], legacy: bool) -> Option<Reading> {
        let (som, eom) = if legacy { (0xFEu8, 0xEEu8) } else { (0xFDu8, 0xDDu8) };
        let mut found = None;
        let mut i = 0usize;
        while i + 6 <= data.len() {
            if data[i] != som {
                i += 1;
                continue;
            }
            let len = if legacy {
                data[i + 2] as usize
            } else {
                let hdr = u16::from_le_bytes([data[i + 1], data[i + 2]]);
                if (hdr & 0x2000) != 0 {
                    i += 1;
                    continue;
                }
                (hdr & 0x3FF) as usize
            };
            if len < 3 || i + 3 + len >= data.len() || data[i + 3 + len] != eom {
                i += 1;
                continue;
            }
            let body = &data[i + 3..i + 3 + len];
            let crc = u16::from_le_bytes([body[len - 2], body[len - 1]]);
            if crc16_xmodem(&body[..len - 2]) != crc {
                i += 1;
                continue;
            }
            let id = body[0];
            let p = &body[1..len - 2];
            let lvl = |b: u8| (1..=100).contains(&b).then_some(b);
            let (l, r, c) = if id == 0x61 && p.len() >= 4 {
                (lvl(p[2]), lvl(p[3]), if !legacy && p.len() >= 8 { lvl(p[7]) } else { None })
            } else if id == 0x60 && p.len() >= 3 {
                (lvl(p[1]), lvl(p[2]), if !legacy && p.len() >= 7 { lvl(p[6]) } else { None })
            } else {
                i += 4 + len;
                continue;
            };
            if let Some(main_p) = pick_tws_main(l, r, c) {
                let mut rd = Reading::new(main_p);
                if let Some(cells) = format_tws_cells(l, r, c) {
                    rd = rd.sub_cells(cells);
                }
                found = Some(rd);
            }
            i += 4 + len;
        }
        found
    }

    pub fn query(addr: u64, lower_name: &str) -> Option<Reading> {
        let legacy = lower_name == "galaxy buds" || lower_name.ends_with("galaxy buds)");
        let s = Rfcomm::connect(addr, UUID_SPP, 1500)?;
        let mut buf = Vec::new();
        let deadline = Instant::now() + Duration::from_millis(1600);
        while Instant::now() < deadline && buf.len() < 4096 {
            let left = deadline.saturating_duration_since(Instant::now()).as_millis() as i32;
            if !s.recv_chunk(&mut buf, left.max(50)) {
                break;
            }
            if let Some(rd) = parse(&buf, legacy) {
                return Some(rd);
            }
        }
        None
    }
}

// ===========================================================================
// 3. Sony WH / WF Headphones Connect (MDR RFCOMM v1/v2)
// ===========================================================================

pub mod sony_mdr {
    use super::*;

    pub const UUID_V1: BtGuid = BtGuid {
        data1: 0x96CC203E,
        data2: 0x5068,
        data3: 0x46AD,
        data4: [0xB3, 0x2D, 0xE3, 0x16, 0xF5, 0xE0, 0x69, 0xBA],
    };
    pub const UUID_V2: BtGuid = BtGuid {
        data1: 0x956C7B26,
        data2: 0xD49A,
        data3: 0x4BA8,
        data4: [0xB0, 0x3F, 0xB1, 0x7D, 0x39, 0x3C, 0xB6, 0xE2],
    };

    pub fn matches_name(lower: &str) -> bool {
        if lower.contains("wh-1000xm6") {
            return false;
        }
        lower.contains("wh-1000xm")
            || lower.contains("wf-1000xm")
            || lower.contains("wf-c5")
            || lower.contains("wf-c7")
            || lower.contains("wh-ch")
            || lower.contains("linkbuds")
            || lower.contains("ult wear")
    }

    pub fn encode(ty: u8, seq: u8, payload: &[u8]) -> Vec<u8> {
        let mut raw = Vec::with_capacity(7 + payload.len());
        raw.push(ty);
        raw.push(seq);
        raw.extend_from_slice(&(payload.len() as u32).to_be_bytes());
        raw.extend_from_slice(payload);
        let sum = raw.iter().fold(0u8, |a, &b| a.wrapping_add(b));
        raw.push(sum);
        let mut out = vec![0x3Eu8];
        for b in raw {
            if matches!(b, 0x3C..=0x3E) {
                out.push(0x3D);
                out.push(b & 0xEF);
            } else {
                out.push(b);
            }
        }
        out.push(0x3C);
        out
    }

    pub fn take_message(buf: &mut Vec<u8>) -> Option<(u8, u8, Vec<u8>)> {
        loop {
            let start = buf.iter().position(|&b| b == 0x3E)?;
            if start > 0 {
                buf.drain(..start);
            }
            let end = buf[1..].iter().position(|&b| b == 0x3C || b == 0x3E)? + 1;
            if buf[end] == 0x3E {
                buf.drain(..end);
                continue;
            }
            let mut raw = Vec::new();
            let mut i = 1usize;
            let mut bad = false;
            while i < end {
                if buf[i] == 0x3D {
                    i += 1;
                    if i >= end {
                        bad = true;
                        break;
                    }
                    raw.push(buf[i] | 0x10);
                } else {
                    raw.push(buf[i]);
                }
                i += 1;
            }
            buf.drain(..=end);
            if bad || raw.len() < 7 {
                continue;
            }
            let len = u32::from_be_bytes([raw[2], raw[3], raw[4], raw[5]]) as usize;
            if len != raw.len() - 7 {
                continue;
            }
            let sum = raw[..raw.len() - 1].iter().fold(0u8, |a, &b| a.wrapping_add(b));
            if sum != *raw.last()? {
                continue;
            }
            return Some((raw[0], raw[1], raw[6..raw.len() - 1].to_vec()));
        }
    }

    pub fn query(addr: u64) -> Option<Reading> {
        let s = Rfcomm::connect(addr, UUID_V1, 1400)
            .or_else(|| Rfcomm::connect(addr, UUID_V2, 1400))?;
        let mut seq = 0u8;
        let mut buf = Vec::new();
        let mut send_cmd = |payload: &[u8]| -> bool {
            let pkt = encode(0x0C, seq, payload);
            seq ^= 1;
            s.send_all(&pkt)
        };
        if !send_cmd(&[0x00, 0x00]) {
            return None;
        }
        let (mut single, mut l, mut r, mut c) = (None, None, None, None);
        let mut chg = false;
        let mut requested_bat = false;

        let deadline = Instant::now() + Duration::from_millis(2000);
        while Instant::now() < deadline && buf.len() < 8192 {
            let left = deadline.saturating_duration_since(Instant::now()).as_millis() as i32;
            if !s.recv_chunk(&mut buf, left.clamp(40, 260)) {
                if !requested_bat {
                    requested_bat = true;
                    let _ = send_cmd(&[0x10, 0x00]);
                    let _ = send_cmd(&[0x10, 0x01]);
                    let _ = send_cmd(&[0x10, 0x0A]);
                    continue;
                }
                break;
            }
            while let Some((ty, rseq, p)) = take_message(&mut buf) {
                if ty == 0x0C {
                    let _ = s.send_all(&encode(0x01, 1 - rseq, &[]));
                    if p.first() == Some(&0x01) && !requested_bat {
                        let v2 = p.len() >= 8;
                        requested_bat = true;
                        let req = if v2 { 0x22 } else { 0x10 };
                        let _ = send_cmd(&[req, 0x00]);
                        let _ = send_cmd(&[req, 0x01]);
                        let _ = send_cmd(&[req, 0x0A]);
                    } else if matches!(p.first(), Some(&0x11) | Some(&0x23) | Some(&0x25)) && p.len() >= 4 {
                        match p[1] {
                            0x00 | 0x08 if p[2] <= 100 => {
                                single = Some(p[2]);
                                chg |= p[3] == 1;
                            }
                            0x01 | 0x09 if p.len() >= 6 => {
                                if (1..=100).contains(&p[2]) { l = Some(p[2]); }
                                if (1..=100).contains(&p[4]) { r = Some(p[4]); }
                                chg |= p[3] == 1 || p[5] == 1;
                            }
                            0x02 | 0x0A if p[2] <= 100 => {
                                c = Some(p[2]);
                            }
                            _ => {}
                        }
                    }
                }
            }
            if single.is_some() || (l.is_some() && r.is_some()) {
                break;
            }
        }
        if let Some(p) = single {
            Some(Reading::new(p).charging(chg))
        } else if let Some(main_p) = pick_tws_main(l, r, c) {
            let mut rd = Reading::new(main_p).charging(chg);
            if let Some(cells) = format_tws_cells(l, r, c) {
                rd = rd.sub_cells(cells);
            }
            Some(rd)
        } else {
            None
        }
    }
}

// ===========================================================================
// 4. Anker Soundcore (RFCOMM SPP)
// ===========================================================================

pub mod soundcore {
    use super::*;

    pub fn matches_name(lower: &str) -> bool {
        lower.contains("soundcore")
    }

    pub fn build_req(group: u8, id: u8) -> [u8; 10] {
        let mut pkt = [0x08, 0xEE, 0x00, 0x00, 0x00, group, id, 0x0A, 0x00, 0x00];
        pkt[9] = pkt[..9].iter().fold(0u8, |a, &b| a.wrapping_add(b));
        pkt
    }

    pub fn find_packet(data: &[u8], group: u8, id: u8) -> Option<Vec<u8>> {
        let mut out = None;
        let mut i = 0usize;
        while i + 10 <= data.len() {
            if data[i..i + 5] != [0x09, 0xFF, 0x00, 0x00, 0x01] {
                i += 1;
                continue;
            }
            let total = u16::from_le_bytes([data[i + 7], data[i + 8]]) as usize;
            if !(10..=1024).contains(&total) || i + total > data.len() {
                i += 1;
                continue;
            }
            let sum = data[i..i + total - 1].iter().fold(0u8, |a, &b| a.wrapping_add(b));
            if sum == data[i + total - 1] && data[i + 5] == group && data[i + 6] == id {
                out = Some(data[i + 9..i + total - 1].to_vec());
            }
            i += total;
        }
        out
    }

    fn raw_to_pct(raw: u8) -> Option<u8> {
        if raw == 0xFF {
            None
        } else if raw <= 5 {
            Some(raw * 20)
        } else if raw <= 10 {
            Some(raw * 10)
        } else if raw <= 100 {
            Some(raw)
        } else {
            None
        }
    }

    pub fn query(addr: u64) -> Option<Reading> {
        let s = Rfcomm::connect(addr, galaxy_buds::UUID_SPP, 1400)?;
        if !s.send_all(&build_req(0x01, 0x03)) {
            return None;
        }
        let _ = s.send_all(&build_req(0x01, 0x04));
        let mut buf = Vec::new();
        let deadline = Instant::now() + Duration::from_millis(1400);
        while Instant::now() < deadline && buf.len() < 4096 {
            let left = deadline.saturating_duration_since(Instant::now()).as_millis() as i32;
            if !s.recv_chunk(&mut buf, left.clamp(40, 250)) {
                break;
            }
            if find_packet(&buf, 0x01, 0x03).is_some() {
                break;
            }
        }
        let lvl = find_packet(&buf, 0x01, 0x03)?;
        let chg_pkt = find_packet(&buf, 0x01, 0x04);
        if lvl.len() >= 2 {
            let l = raw_to_pct(lvl[0]);
            let r = raw_to_pct(lvl[1]);
            let main_p = pick_tws_main(l, r, None)?;
            let chg = chg_pkt.as_ref().is_some_and(|c| c.len() >= 2 && (c[0] == 1 || c[1] == 1));
            let mut rd = Reading::new(main_p).charging(chg);
            if let Some(cells) = format_tws_cells(l, r, None) {
                rd = rd.sub_cells(cells);
            }
            Some(rd)
        } else if let Some(&raw) = lvl.first() {
            let p = raw_to_pct(raw)?;
            let chg = chg_pkt.as_ref().is_some_and(|c| c.first() == Some(&1));
            Some(Reading::new(p).charging(chg))
        } else {
            None
        }
    }
}

/// 对已连接的经典蓝牙耳机按品牌特征尝试 RFCOMM 多仓读取（仅触碰匹配设备，零误连）。
pub fn enrich_bt_audio(connected_bt: &[(u64, String)]) -> Vec<PolledDevice> {
    let mut out = Vec::new();
    for (addr, name) in connected_bt {
        let lower = name.to_ascii_lowercase();
        let reading = if nothing_ear::matches_name(&lower) {
            nothing_ear::query(*addr)
        } else if galaxy_buds::matches_name(&lower) {
            galaxy_buds::query(*addr, &lower)
        } else if sony_mdr::matches_name(&lower) {
            sony_mdr::query(*addr)
        } else if soundcore::matches_name(&lower) {
            soundcore::query(*addr)
        } else {
            None
        };
        if let Some(reading) = reading {
            out.push(PolledDevice {
                key: wmon_core::config::DeviceRecord::fallback_key(wmon_core::config::BT_ID, name),
                plugin_id: wmon_core::config::BT_ID.into(),
                name: name.clone(),
                kind: Kind::Headset,
                link: Link::Bluetooth,
                reading: Some(reading),
            });
        }
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn nothing_ear_crc_and_multi_cell_decode() {
        let mut frame = vec![
            0x55, 0x60, 0x01, 0x07, 0xC0, 0x07, 0x00, 0x01, // header (len=7)
            0x03, // 3 components
            0x02, 85, // left 85%
            0x03, 0x80 | 80, // right 80% charging
            0x04, 60, // case 60%
        ];
        let crc = nothing_ear::crc16_modbus(&frame);
        frame.push((crc & 0xFF) as u8);
        frame.push((crc >> 8) as u8);

        let rd = nothing_ear::parse(&frame).expect("valid Nothing frame");
        assert_eq!(rd.percent, Some(80));
        assert!(rd.charging);
        assert_eq!(rd.sub_cells.as_deref(), Some("L 85% · R 80% · 仓 60%"));
    }

    #[test]
    fn galaxy_buds_extended_status_decode() {
        let mut body = vec![0x61, 0, 0, 90, 82, 0, 0, 0, 55];
        let crc = galaxy_buds::crc16_xmodem(&body);
        body.push((crc & 0xFF) as u8);
        body.push((crc >> 8) as u8);
        let len = body.len() as u16;
        let mut frame = vec![0xFD, (len & 0xFF) as u8, (len >> 8) as u8];
        frame.extend_from_slice(&body);
        frame.push(0xDD);

        let rd = galaxy_buds::parse(&frame, false).expect("valid Galaxy Buds frame");
        assert_eq!(rd.percent, Some(82));
        assert_eq!(rd.sub_cells.as_deref(), Some("L 90% · R 82% · 仓 55%"));
    }

    #[test]
    fn sony_mdr_escape_roundtrip() {
        let pkt = sony_mdr::encode(0x0C, 0, &[0x11, 0x00, 0x3E, 0x01]);
        let mut buf = pkt;
        let (ty, seq, payload) = sony_mdr::take_message(&mut buf).expect("valid MDR frame");
        assert_eq!(ty, 0x0C);
        assert_eq!(seq, 0);
        assert_eq!(payload, vec![0x11, 0x00, 0x3E, 0x01]);
    }
}
