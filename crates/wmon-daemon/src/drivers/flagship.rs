//! 一线国际大厂通用只读 HID 驱动 + Xbox WinRT `Windows.Gaming.Input` 真实 1% 电量。
//!
//! 全部严格只读查询、零外部进程，动态特性发现无需逐型号维护庞大表格：
//! - Logitech HID++ 1.0 / 2.0 (`0x046D`)
//! - Razer 90-byte Feature (`0x1532`)
//! - Sony DualShock 4 / DualSense / DualSense Edge (`0x054C`)
//! - Corsair Void / HS + Bragi Slipstream (`0x1B1C`)
//! - SteelSeries Arctis / Nova / GameBuds / Aerox / Prime / Rival (`0x1038`)
//! - HyperX Cloud / Alpha / Flight / Haste 2 (`0x03F0` / `0x0951`)
//! - Xbox `Windows.Gaming.Input` 真实 1% 电量

use std::collections::{BTreeMap, BTreeSet};
use std::ffi::c_void;
use std::time::{Duration, Instant};

use wmon_core::{Kind, Link, Reading};

use crate::discovery::PolledDevice;
use crate::hid::{self, HidCollection, HidDev};

// ---------------------------------------------------------------------------
// 公共插值与工具函数
// ---------------------------------------------------------------------------

fn interpolate_mv(mv: i32, volts: &[i32], pcts: &[i32]) -> u8 {
    if volts.is_empty() || volts.len() != pcts.len() {
        return 0;
    }
    if mv >= volts[0] {
        return pcts[0].clamp(0, 100) as u8;
    }
    let last = volts.len() - 1;
    if mv <= volts[last] {
        return pcts[last].clamp(0, 100) as u8;
    }
    for i in 0..last {
        if mv <= volts[i] && mv >= volts[i + 1] {
            let span = (volts[i] - volts[i + 1]).max(1);
            let frac = (mv - volts[i + 1]) as f32 / span as f32;
            let p = pcts[i + 1] as f32 + frac * (pcts[i] - pcts[i + 1]) as f32;
            return p.round().clamp(0.0, 100.0) as u8;
        }
    }
    0
}

fn map_to_100(val: u8, lo: u8, hi: u8) -> u8 {
    if hi <= lo {
        return 0;
    }
    let v = val.clamp(lo, hi) as u32;
    (((v - lo as u32) * 100 + (hi - lo) as u32 / 2) / (hi - lo) as u32).min(100) as u8
}

fn clean_vendor_suffix(mut s: String) -> String {
    for suf in [
        " Wireless Receiver",
        " HyperSpeed Dongle",
        " Receiver",
        " Dongle",
        " (Wired)",
        " (Wireless)",
    ] {
        if s.ends_with(suf) && s.len() > suf.len() {
            s.truncate(s.len() - suf.len());
        }
    }
    s.trim().to_string()
}

fn group_by_pid<'a>(
    collections: &'a [HidCollection],
    vid: u16,
    claimed: &BTreeSet<(u16, u16)>,
) -> BTreeMap<u16, Vec<&'a HidCollection>> {
    let mut map: BTreeMap<u16, Vec<&'a HidCollection>> = BTreeMap::new();
    for c in collections {
        if c.vid == vid && !claimed.contains(&(c.vid, c.pid)) {
            map.entry(c.pid).or_default().push(c);
        }
    }
    map
}

// ===========================================================================
// 1. Logitech HID++ 1.0 / 2.0 (VID 0x046D)
// ===========================================================================

const LOGI_SW_ID: u8 = 0x0D;

struct Hidpp<'a> {
    short: Option<HidDev<'a>>,
    long: Option<HidDev<'a>>,
}

impl<'a> Hidpp<'a> {
    fn open(short_c: Option<&'a HidCollection>, long_c: Option<&'a HidCollection>) -> Option<Self> {
        let short = short_c.and_then(HidDev::open);
        let long = long_c.and_then(HidDev::open);
        if short.is_none() && long.is_none() {
            return None;
        }
        Some(Self { short, long })
    }

    fn request(
        &mut self,
        idx: u8,
        b2: u8,
        b3: u8,
        params: &[u8],
        force_short: bool,
        timeout_ms: u64,
    ) -> Option<Vec<u8>> {
        let use_long = self.long.is_some() && !force_short;
        if !use_long && self.short.is_none() {
            return None;
        }
        let mut msg = vec![0u8; if use_long { 20 } else { 7 }];
        msg[0] = if use_long { 0x11 } else { 0x10 };
        msg[1] = idx;
        msg[2] = b2;
        msg[3] = b3;
        let copy_n = params.len().min(msg.len() - 4);
        msg[4..4 + copy_n].copy_from_slice(&params[..copy_n]);

        if let Some(d) = self.long.as_mut() {
            d.flush();
        }
        if let Some(d) = self.short.as_mut() {
            d.flush();
        }
        let written = if use_long {
            self.long.as_mut().is_some_and(|d| d.write(&msg, 200))
        } else {
            self.short.as_mut().is_some_and(|d| d.write(&msg, 200))
        };
        if !written {
            return None;
        }

        let deadline = Instant::now() + Duration::from_millis(timeout_ms);
        while Instant::now() < deadline {
            for slot in [&mut self.long, &mut self.short] {
                let Some(d) = slot.as_mut() else { continue };
                let Some(r) = d.read_raw(18) else { continue };
                if r.len() < 7 || (r[0] != 0x10 && r[0] != 0x11) || r[1] != idx {
                    continue;
                }
                if r[2] == b2 && r[3] == b3 {
                    return Some(r[4..].to_vec());
                }
                if (r[2] == 0xFF || r[2] == 0x8F) && r[3] == b2 && r[4] == b3 {
                    return None;
                }
            }
        }
        None
    }

    fn call(&mut self, idx: u8, feature: u8, func: u8, params: &[u8]) -> Option<Vec<u8>> {
        self.request(idx, feature, (func << 4) | LOGI_SW_ID, params, false, 360)
    }

    fn feature_index(&mut self, idx: u8, feat_id: u16) -> Option<u8> {
        let p = self.call(idx, 0x00, 0, &[(feat_id >> 8) as u8, feat_id as u8])?;
        let fi = *p.first()?;
        (fi != 0).then_some(fi)
    }
}

fn logi_li_ion_pct(mv: i32) -> u8 {
    const V: [i32; 13] = [4186, 4067, 3989, 3922, 3859, 3811, 3778, 3751, 3717, 3671, 3646, 3579, 3500];
    const P: [i32; 13] = [100, 90, 80, 70, 60, 50, 40, 30, 20, 10, 5, 2, 0];
    interpolate_mv(mv, &V, &P)
}

fn logi_headset_pct(pid: u16, mv: i32) -> u8 {
    match pid {
        0x0A66 => interpolate_mv(mv, &[4200, 3850, 3790, 3750, 3680, 3330], &[100, 50, 30, 20, 5, 0]),
        0x0AC4 => interpolate_mv(mv, &[4175, 3817, 3766, 3730, 3664, 3310], &[100, 50, 30, 20, 5, 0]),
        0x0AB5 => interpolate_mv(
            mv,
            &[4175, 4086, 4001, 3944, 3875, 3818, 3783, 3759, 3725, 3675, 3341],
            &[100, 90, 80, 70, 60, 50, 40, 30, 20, 10, 0],
        ),
        0x0AAA | 0x0ABA => interpolate_mv(
            mv,
            &[4102, 3993, 3915, 3838, 3789, 3758, 3736, 3707, 3661, 3426, 3293],
            &[100, 90, 80, 70, 60, 50, 40, 30, 20, 10, 0],
        ),
        _ => interpolate_mv(mv, &[4100, 3850, 3780, 3730, 3650, 3300], &[100, 50, 30, 20, 5, 0]),
    }
}

fn logi_read_battery_20(h: &mut Hidpp<'_>, idx: u8, pid: u16) -> Option<Reading> {
    // 1. 0x1004 Unified Battery
    if let Some(f) = h.feature_index(idx, 0x1004) {
        if let Some(p) = h.call(idx, f, 1, &[]) {
            if p.len() >= 3 {
                let pct = if p[0] > 0 && p[0] <= 100 {
                    p[0]
                } else {
                    match p[1] {
                        8 => 100,
                        4 => 60,
                        2 => 25,
                        1 => 10,
                        _ => 0,
                    }
                };
                if pct > 0 || p[2] != 0 {
                    let chg = matches!(p[2], 1..=3);
                    return Some(Reading::new(pct).charging(chg));
                }
            }
        }
    }
    // 2. 0x1000 Battery Level Status
    if let Some(f) = h.feature_index(idx, 0x1000) {
        if let Some(p) = h.call(idx, f, 0, &[]) {
            if p.len() >= 3 && p[0] <= 100 {
                let chg = matches!(p[2], 1..=4);
                return Some(Reading::new(p[0]).charging(chg));
            }
        }
    }
    // 3. 0x1001 Battery Voltage
    if let Some(f) = h.feature_index(idx, 0x1001) {
        if let Some(p) = h.call(idx, f, 0, &[]) {
            if p.len() >= 3 {
                let mv = u16::from_be_bytes([p[0], p[1]]) as i32;
                if (2500..=4600).contains(&mv) {
                    let flags = p[2];
                    let chg = (flags & 0x80) != 0 && (flags & 0x07) <= 3;
                    let pct = if (0x0A00..=0x0BFF).contains(&pid) {
                        logi_headset_pct(pid, mv)
                    } else {
                        logi_li_ion_pct(mv)
                    };
                    return Some(Reading::new(pct).charging(chg));
                }
            }
        }
    }
    // 4. 0x1F20 ADC Measurement（G 系列老款无线耳机）
    if let Some(f) = h.feature_index(idx, 0x1F20) {
        if let Some(p) = h.call(idx, f, 0, &[]) {
            if p.len() >= 3 {
                let mv = u16::from_be_bytes([p[0], p[1]]) as i32;
                if (2500..=4600).contains(&mv) {
                    let chg = (p[2] & 0x01) != 0;
                    return Some(Reading::new(logi_headset_pct(pid, mv)).charging(chg));
                }
            }
        }
    }
    None
}

fn logi_read_battery_10(h: &mut Hidpp<'_>, idx: u8) -> Option<Reading> {
    // 寄存器 0x0D（精细电量）或 0x07（三档）
    if let Some(p) = h.request(idx, 0x81, 0x0D, &[], true, 260) {
        if p.len() >= 3 && p[0] <= 100 && p[0] > 0 {
            let chg = matches!(p[2], 0x30 | 0x50 | 0x70 | 0x90);
            return Some(Reading::new(p[0]).charging(chg));
        }
    }
    if let Some(p) = h.request(idx, 0x81, 0x07, &[], true, 260) {
        if p.len() >= 3 {
            let pct = match p[0] {
                7..=9 => 100,
                5..=6 => 70,
                3..=4 => 40,
                1..=2 => 15,
                _ => return None,
            };
            let chg = matches!(p[1], 0x20..=0x26);
            return Some(Reading::new(pct).charging(chg));
        }
    }
    None
}

fn logi_device_name_and_kind(h: &mut Hidpp<'_>, idx: u8) -> (Option<String>, Option<Kind>) {
    let Some(f) = h.feature_index(idx, 0x0005) else {
        return (None, None);
    };
    let len = h
        .call(idx, f, 0, &[])
        .and_then(|p| p.first().copied())
        .unwrap_or(0)
        .min(64) as usize;
    let mut name = Vec::new();
    let mut off = 0usize;
    while off < len {
        let Some(chunk) = h.call(idx, f, 1, &[off as u8]) else {
            break;
        };
        let take = (len - off).min(chunk.len());
        name.extend_from_slice(&chunk[..take]);
        off += take;
        if take == 0 {
            break;
        }
    }
    let name_str = String::from_utf8(name)
        .ok()
        .map(|s| s.trim_matches('\0').trim().to_string())
        .filter(|s| !s.is_empty());
    let kind = h.call(idx, f, 2, &[]).and_then(|p| p.first().copied()).map(|t| match t {
        0x00 | 0x02 => Kind::Keyboard,
        0x03..=0x05 => Kind::Mouse,
        0x08 => Kind::Headset,
        0x0B | 0x0C => Kind::Gamepad,
        _ => Kind::Other,
    });
    (name_str, kind)
}

pub fn poll_logitech(
    collections: &[HidCollection],
    claimed: &mut BTreeSet<(u16, u16)>,
    out: &mut Vec<PolledDevice>,
) {
    for (pid, colls) in group_by_pid(collections, 0x046D, claimed) {
        let short_c = colls
            .iter()
            .copied()
            .find(|c| c.usage_page == 0xFF00 && c.in_len == 7 && c.out_len == 7);
        let long_c = colls.iter().copied().find(|c| {
            (c.usage_page == 0xFF00 || c.usage_page == 0xFF43) && c.in_len == 20 && c.out_len == 20
        });
        if short_c.is_none() && long_c.is_none() {
            continue;
        }
        let Some(mut h) = Hidpp::open(short_c, long_c) else {
            continue;
        };
        let is_receiver = matches!(
            pid,
            0xC52B | 0xC52F | 0xC534 | 0xC539 | 0xC53A | 0xC53D | 0xC53F | 0xC545 | 0xC547
                | 0xC548 | 0xC54D | 0xC54F
        );
        let indices: &[u8] = if is_receiver { &[1, 2, 3, 4, 5, 6] } else { &[0xFF, 1] };
        let prod = colls
            .iter()
            .map(|c| hid::product_string(c))
            .find(|s| !s.is_empty())
            .map(clean_vendor_suffix)
            .unwrap_or_else(|| format!("Logitech ({pid:04X})"));

        let mut any = false;
        for &idx in indices {
            // Ping 探活（HID++ 2.0 Root fn 1）
            let is_20 = h.call(idx, 0x00, 1, &[0x00, 0x00, 0xAA]).is_some();
            let reading = if is_20 {
                logi_read_battery_20(&mut h, idx, pid)
            } else if is_receiver {
                logi_read_battery_10(&mut h, idx)
            } else {
                None
            };
            let Some(reading) = reading else {
                continue;
            };
            any = true;
            let (dev_name, dev_kind) = if is_20 {
                logi_device_name_and_kind(&mut h, idx)
            } else {
                (None, None)
            };
            let name = dev_name.unwrap_or_else(|| prod.clone());
            let kind = dev_kind
                .or_else(|| wmon_core::names::kind_from_name(&name))
                .unwrap_or(if (0x0A00..=0x0BFF).contains(&pid) {
                    Kind::Headset
                } else {
                    Kind::Mouse
                });
            let key = if is_receiver {
                format!("logitech:{pid:04X}:{idx}")
            } else {
                format!("logitech:{pid:04X}")
            };
            out.push(PolledDevice {
                key,
                plugin_id: "logitech-hidpp".into(),
                name,
                kind,
                link: if is_receiver {
                    Link::Receiver24G
                } else if (0xB000..=0xBFFF).contains(&pid) {
                    Link::Bluetooth
                } else {
                    Link::Wired
                },
                reading: Some(reading),
            });
            if !is_receiver {
                break;
            }
        }
        if any {
            claimed.insert((0x046D, pid));
        }
    }
}

// ===========================================================================
// 2. Razer 90-byte Feature Protocol (VID 0x1532)
// ===========================================================================

fn razer_cmd(dev: &mut HidDev<'_>, tid: u8, cls: u8, id: u8, size: u8, arg0: u8) -> Option<Vec<u8>> {
    let mut rep = [0u8; 91];
    rep[2] = tid;
    rep[6] = size;
    rep[7] = cls;
    rep[8] = id;
    rep[9] = arg0;
    let mut crc = 0u8;
    for b in &rep[3..89] {
        crc ^= *b;
    }
    rep[89] = crc;

    let mut send = true;
    for attempt in 0..6 {
        if send && !dev.set_feature(&rep) {
            return None;
        }
        std::thread::sleep(Duration::from_millis(if attempt == 0 { 12 } else { 32 }));
        send = true;
        let Some(resp) = dev.get_feature(0) else {
            continue;
        };
        if resp.len() < 91 {
            continue;
        }
        let a = &resp[1..91];
        let mut rcrc = 0u8;
        for b in &a[2..88] {
            rcrc ^= *b;
        }
        if a[1] != tid || a[2] != 0 || a[3] != 0 || a[4] != 0 || a[5] != size || a[6] != cls || a[7] != id || a[88] != rcrc {
            continue;
        }
        match a[0] {
            0x01 => send = false, // busy
            0x02 => return Some(a[8..88].to_vec()),
            0x03 | 0x05 => return None,
            _ => {}
        }
    }
    None
}

pub fn poll_razer(
    collections: &[HidCollection],
    claimed: &mut BTreeSet<(u16, u16)>,
    out: &mut Vec<PolledDevice>,
) {
    for (pid, colls) in group_by_pid(collections, 0x1532, claimed) {
        let Some(feat_c) = colls.iter().copied().find(|c| c.feat_len == 91) else {
            continue;
        };
        let Some(mut dev) = HidDev::open_feature_only(feat_c) else {
            continue;
        };
        let prod = colls
            .iter()
            .map(|c| hid::product_string(c))
            .find(|s| !s.is_empty())
            .map(clean_vendor_suffix)
            .unwrap_or_else(|| format!("Razer ({pid:04X})"));

        // 检测 HyperSpeed 多设备接收器（同时挂鼠标 0x1F + 键盘 0x9F）
        if let Some(slots) = razer_cmd(&mut dev, 0x1F, 0x00, 0xBF, 0x31, 0x10) {
            if slots.len() >= 7 && slots[0] == 2 && slots[1] <= 1 && slots[4] <= 1 {
                let p0 = u16::from_be_bytes([slots[2], slots[3]]);
                let p1 = u16::from_be_bytes([slots[5], slots[6]]);
                if p0 != 0 && p0 != 0xFFFF && p1 != 0 && p1 != 0xFFFF && p0 != p1 {
                    let mut any = false;
                    for (slot_pid, tid, kind) in [
                        (p0, 0x1F, Kind::Mouse),
                        (p1, 0x9F, Kind::Keyboard),
                    ] {
                        if let Some(bat) = razer_cmd(&mut dev, tid, 0x07, 0x80, 0x02, 0) {
                            let pct = ((bat[1] as u32 * 100 + 127) / 255).min(100) as u8;
                            let chg = razer_cmd(&mut dev, tid, 0x07, 0x84, 0x02, 0)
                                .is_some_and(|c| c[1] == 1);
                            out.push(PolledDevice {
                                key: format!("razer:{slot_pid:04X}"),
                                plugin_id: "razer-hid".into(),
                                name: format!(
                                    "Razer {} ({slot_pid:04X})",
                                    if kind == Kind::Mouse { "Mouse" } else { "Keyboard" }
                                ),
                                kind,
                                link: Link::Receiver24G,
                                reading: Some(Reading::new(pct).charging(chg)),
                            });
                            any = true;
                        }
                    }
                    if any {
                        claimed.insert((0x1532, pid));
                        continue;
                    }
                }
            }
        }

        // 单设备查询：按常见 TID 探测（0x1F / 0x3F / 0x9F / 0xFF）
        for tid in [0x1Fu8, 0x3F, 0x9F, 0xFF] {
            if let Some(bat) = razer_cmd(&mut dev, tid, 0x07, 0x80, 0x02, 0) {
                let pct = ((bat[1] as u32 * 100 + 127) / 255).min(100) as u8;
                let chg = razer_cmd(&mut dev, tid, 0x07, 0x84, 0x02, 0)
                    .is_some_and(|c| c[1] == 1);
                let kind = if (0x0200..=0x02FF).contains(&pid) {
                    Kind::Keyboard
                } else {
                    wmon_core::names::kind_from_name(&prod).unwrap_or(Kind::Mouse)
                };
                out.push(PolledDevice {
                    key: format!("razer:{pid:04X}"),
                    plugin_id: "razer-hid".into(),
                    name: prod,
                    kind,
                    link: if chg { Link::Wired } else { Link::Receiver24G },
                    reading: Some(Reading::new(pct).charging(chg)),
                });
                claimed.insert((0x1532, pid));
                break;
            }
        }
    }
}

// ===========================================================================
// 3. Sony PlayStation DualShock 4 / DualSense / Edge (VID 0x054C)
// ===========================================================================

pub fn poll_playstation(
    collections: &[HidCollection],
    claimed: &mut BTreeSet<(u16, u16)>,
    out: &mut Vec<PolledDevice>,
) {
    for c in collections {
        if c.vid != 0x054C || c.usage_page != 0x01 || c.usage != 0x05 {
            continue;
        }
        let is_ds4 = matches!(c.pid, 0x05C4 | 0x09CC | 0x0BA0);
        let is_ds5 = matches!(c.pid, 0x0CE6 | 0x0DF2);
        if !is_ds4 && !is_ds5 {
            continue;
        }
        if claimed.contains(&(c.vid, c.pid)) {
            continue;
        }
        let bt = c.in_len > 64;
        let Some(mut dev) = HidDev::open_read_only(c) else {
            continue;
        };
        let deadline = Instant::now() + Duration::from_millis(320);
        let mut reading = None;
        while Instant::now() < deadline {
            let Some(r) = dev.read_raw(80) else { continue };
            if r.len() < 10 {
                continue;
            }
            if is_ds4 {
                let off = match r[0] {
                    0x01 => 30usize,
                    0x11 => 32usize,
                    _ => continue,
                };
                if r.len() <= off {
                    continue;
                }
                let lvl = r[off] & 0x0F;
                let cable = (r[off] & 0x10) != 0;
                if c.pid == 0x0BA0 && r[off] == 0 {
                    break;
                }
                if !bt && c.pid != 0x0BA0 && !cable {
                    continue;
                }
                let pct = if cable {
                    if lvl >= 11 { 100 } else { (lvl * 10).min(100) }
                } else {
                    (lvl * 10 + 5).min(100)
                };
                reading = Some(Reading::new(pct).charging(cable && lvl < 11));
                break;
            } else {
                let off = match r[0] {
                    0x01 => 53usize,
                    0x31 => 54usize,
                    _ => continue,
                };
                if r.len() <= off {
                    continue;
                }
                let lvl = r[off] & 0x0F;
                let state = r[off] >> 4;
                let (pct, chg) = match state {
                    0x2 => (100, true),
                    0x1 => ((lvl * 10 + 5).min(100), true),
                    _ => ((lvl * 10 + 5).min(100), false),
                };
                reading = Some(Reading::new(pct).charging(chg));
                break;
            }
        }
        if let Some(reading) = reading {
            let name = match c.pid {
                0x0DF2 => "DualSense Edge",
                0x0CE6 => "DualSense",
                _ => "DualShock 4",
            };
            out.push(PolledDevice {
                key: format!("ps:{:04X}", c.pid),
                plugin_id: "playstation-hid".into(),
                name: name.into(),
                kind: Kind::Gamepad,
                link: if bt {
                    Link::Bluetooth
                } else if c.pid == 0x0BA0 {
                    Link::Receiver24G
                } else {
                    Link::Wired
                },
                reading: Some(reading),
            });
            claimed.insert((c.vid, c.pid));
        }
    }
}

// ===========================================================================
// 4. Corsair Void / HS + Bragi Slipstream (VID 0x1B1C)
// ===========================================================================

fn bragi_get(dev: &mut HidDev<'_>, plain: bool, numbered: bool, target: u8, prop: u8) -> Option<u32> {
    let req: Vec<u8> = if plain {
        vec![0x00, target, 0x02, prop]
    } else if numbered {
        vec![0x02, target, 0x02, prop]
    } else {
        vec![0x00, 0x02, target, 0x02, prop]
    };
    dev.flush();
    if !dev.write(&req, 200) {
        return None;
    }
    let source = target & 0x07;
    let off = if plain { 0usize } else { 1usize };
    let deadline = Instant::now() + Duration::from_millis(280);
    while Instant::now() < deadline {
        let Some(r) = dev.read(60) else { continue };
        if r.len() < off + 7 {
            continue;
        }
        if r[off + 1] != 0x02 || r[off] != source {
            continue;
        }
        if r[off + 2] != 0x00 {
            return None;
        }
        return Some(u32::from_le_bytes([
            r[off + 3],
            r[off + 4],
            r[off + 5],
            r[off + 6],
        ]));
    }
    None
}

pub fn poll_corsair(
    collections: &[HidCollection],
    claimed: &mut BTreeSet<(u16, u16)>,
    out: &mut Vec<PolledDevice>,
) {
    const VOID_PIDS: &[u16] = &[
        0x1B1C, 0x1B27, 0x0A14, 0x0A16, 0x0A17, 0x0A1D, 0x0A1A, 0x1B2A, 0x1B23, 0x1B29, 0x0A55,
        0x0A51, 0x0A52, 0x0A38, 0x0A4F, 0x0A2B, 0x0A75, 0x0A56,
    ];
    const BRAGI_PIDS: &[u16] = &[
        0x2A08, 0x2A02, 0x0A97, 0x0A64, 0x0A62, 0x0A3E, 0x0A3D, 0x2B00, 0x2B22, 0x1BDC, 0x1BA6,
    ];

    for (pid, colls) in group_by_pid(collections, 0x1B1C, claimed) {
        let prod = colls
            .iter()
            .map(|c| hid::product_string(c))
            .find(|s| !s.is_empty())
            .map(clean_vendor_suffix)
            .unwrap_or_else(|| format!("Corsair ({pid:04X})"));

        if VOID_PIDS.contains(&pid) {
            for c in &colls {
                if !c.is_vendor() || c.out_len < 2 || c.in_len < 5 {
                    continue;
                }
                let Some(mut d) = HidDev::open(c) else { continue };
                d.flush();
                if !d.write(&[0xC9, 0x64], 200) {
                    continue;
                }
                if let Some(r) = d.read_raw(500) {
                    if r.len() >= 5 {
                        let st = r[4];
                        let reading = if st == 0 {
                            Reading::default().online(Some(false))
                        } else {
                            let chg = st == 4 || st == 5;
                            let pct = (r[2] & 0x7F).min(100);
                            Reading::new(pct).charging(chg)
                        };
                        out.push(PolledDevice {
                            key: format!("corsair:{pid:04X}"),
                            plugin_id: "corsair-hid".into(),
                            name: prod,
                            kind: Kind::Headset,
                            link: Link::Receiver24G,
                            reading: Some(reading),
                        });
                        claimed.insert((0x1B1C, pid));
                        break;
                    }
                }
            }
        } else if BRAGI_PIDS.contains(&pid) {
            for c in &colls {
                if c.usage_page != 0xFF42 || c.out_len < 64 || c.in_len < 64 {
                    continue;
                }
                let Some(mut d) = HidDev::open(c) else { continue };
                let numbered = c.out_len == 64;
                let mut any = false;
                for plain in [false, true] {
                    // 优先查接收器下挂子设备掩码 (prop 0x36)，否则查目标 0x08 / 0x09
                    let mask = bragi_get(&mut d, plain, numbered, 0x08, 0x36).unwrap_or(0);
                    let targets: Vec<u8> = if mask != 0 && mask < 0x100 {
                        (1u8..=7).filter(|i| (mask & (1 << i)) != 0).map(|i| 0x08 | i).collect()
                    } else {
                        vec![0x08, 0x09]
                    };
                    for target in targets {
                        if let Some(raw_bat) = bragi_get(&mut d, plain, numbered, target, 0x0F) {
                            if raw_bat <= 1000 {
                                let pct = ((raw_bat + 5) / 10).min(100) as u8;
                                let chg = bragi_get(&mut d, plain, numbered, target, 0x10)
                                    .is_some_and(|v| v == 1 || v == 3);
                                let child_pid = bragi_get(&mut d, plain, numbered, target, 0x12)
                                    .unwrap_or(pid as u32) as u16;
                                let kind = if (child_pid >> 8) == 0x0A || (child_pid >> 8) == 0x2A {
                                    Kind::Headset
                                } else {
                                    wmon_core::names::kind_from_name(&prod).unwrap_or(Kind::Mouse)
                                };
                                out.push(PolledDevice {
                                    key: format!("corsair:{child_pid:04X}"),
                                    plugin_id: "corsair-bragi".into(),
                                    name: prod.clone(),
                                    kind,
                                    link: if pid == 0x2B22 { Link::Wired } else { Link::Receiver24G },
                                    reading: Some(Reading::new(pct).charging(chg)),
                                });
                                any = true;
                            }
                        }
                    }
                    if any {
                        claimed.insert((0x1B1C, pid));
                        break;
                    }
                }
                if any {
                    break;
                }
            }
        }
    }
}

// ===========================================================================
// 5. SteelSeries Arctis / Nova / GameBuds / Aerox / Prime (VID 0x1038)
// ===========================================================================

pub fn poll_steelseries(
    collections: &[HidCollection],
    claimed: &mut BTreeSet<(u16, u16)>,
    out: &mut Vec<PolledDevice>,
) {
    for (pid, colls) in group_by_pid(collections, 0x1038, claimed) {
        let prod = colls
            .iter()
            .map(|c| hid::product_string(c))
            .find(|s| !s.is_empty())
            .map(clean_vendor_suffix)
            .unwrap_or_else(|| format!("SteelSeries ({pid:04X})"));

        // Nova / Arctis 7+ / GameBuds 家族 (0x22xx / 0x23xx)
        let is_nova_pro = matches!(pid, 0x12E0 | 0x12E5 | 0x225D);
        let is_nova = (0x2200..=0x23FF).contains(&pid) && !is_nova_pro;
        let is_arctis1 = matches!(pid, 0x12B3 | 0x12B6 | 0x12D7);
        let is_arctis7 = matches!(pid, 0x1252 | 0x1260 | 0x12AD);
        let is_arctis9 = pid == 0x12C2;
        let is_aerox_mouse = matches!(
            pid,
            0x1838 | 0x183A | 0x183C | 0x183E | 0x1848 | 0x184A | 0x1850 | 0x1852 | 0x1854 | 0x1856
                | 0x185C | 0x185E | 0x1860 | 0x1874 | 0x1878 | 0x187A | 0x1890 | 0x1892
        );

        if !(is_nova_pro || is_nova || is_arctis1 || is_arctis7 || is_arctis9 || is_aerox_mouse) {
            continue;
        }

        for c in &colls {
            if !c.is_vendor() || c.out_len < 2 || c.in_len < 4 {
                continue;
            }
            let Some(mut d) = HidDev::open(c) else { continue };
            d.flush();
            let reading = if is_nova_pro {
                if d.write(&[0x06, 0xB0], 200) {
                    d.read_raw(500).and_then(|r| {
                        (r.len() >= 16).then(|| {
                            if r[15] == 0x01 {
                                Reading::default().online(Some(false))
                            } else {
                                Reading::new(map_to_100(r[6], 0, 8)).charging(r[15] == 0x02)
                            }
                        })
                    })
                } else {
                    None
                }
            } else if is_nova {
                if d.write(&[0x00, 0xB0], 200) {
                    d.read(500).and_then(|r| {
                        if r.len() < 7 {
                            return None;
                        }
                        if matches!(pid, 0x220E | 0x2212 | 0x2216 | 0x2236) {
                            if r[1] == 0x01 {
                                Some(Reading::default().online(Some(false)))
                            } else {
                                Some(Reading::new(map_to_100(r[2], 0, 4)).charging(r[3] == 0x01))
                            }
                        } else if matches!(pid, 0x2269 | 0x226D | 0x2232 | 0x2253 | 0x2255 | 0x2264) {
                            if r[1] == 0x02 {
                                Some(Reading::default().online(Some(false)))
                            } else {
                                Some(Reading::new(r[3].min(100)).charging(r[4] == 0x01))
                            }
                        } else if matches!(pid, 0x230A | 0x2317) {
                            let l = (r[3] == 0x03).then_some(r[5].min(100));
                            let rr = (r[4] == 0x03).then_some(r[6].min(100));
                            let min_p = match (l, rr) {
                                (Some(a), Some(b)) => Some(a.min(b)),
                                (Some(a), None) | (None, Some(a)) => Some(a),
                                _ => None,
                            };
                            min_p.map(|p| {
                                let mut rd = Reading::new(p);
                                if let (Some(lv), Some(rv)) = (l, rr) {
                                    rd = rd.sub_cells(format!("L {lv}% · R {rv}%"));
                                }
                                rd
                            })
                        } else if r[3] == 0x00 {
                            Some(Reading::default().online(Some(false)))
                        } else {
                            let discrete = matches!(pid, 0x2202 | 0x2206 | 0x220A | 0x223A | 0x227A | 0x22A4);
                            let pct = if discrete { map_to_100(r[2], 0, 4) } else { r[2].min(100) };
                            Some(Reading::new(pct).charging(r[3] == 0x01 || r[3] == 0x02))
                        }
                    })
                } else {
                    None
                }
            } else if is_arctis1 {
                if d.write(&[0x06, 0x12], 200) {
                    d.read_raw(500).and_then(|r| {
                        (r.len() >= 4).then(|| {
                            if r[2] == 0x01 {
                                Reading::default().online(Some(false))
                            } else {
                                Reading::new(r[3].min(100))
                            }
                        })
                    })
                } else {
                    None
                }
            } else if is_arctis7 {
                if d.write(&[0x06, 0x18], 200) {
                    d.read_raw(500).and_then(|r| {
                        (r.len() >= 3).then(|| {
                            if r[2] == 0 {
                                Reading::default().online(Some(false))
                            } else {
                                Reading::new(r[2].min(100))
                            }
                        })
                    })
                } else {
                    None
                }
            } else if is_arctis9 {
                if d.write(&[0x00, 0x20], 200) {
                    d.read(500).and_then(|r| {
                        (r.len() >= 5)
                            .then(|| Reading::new(map_to_100(r[3], 0x64, 0x9A)).charging(r[4] == 0x01))
                    })
                } else {
                    None
                }
            } else if is_aerox_mouse {
                // Aerox / Prime 无线鼠标：0x00 0xD2
                if d.write(&[0x00, 0xD2], 200) {
                    d.read(400).and_then(|r| {
                        if r.len() >= 2 && r[0] == 0xD2 {
                            let raw = r[1];
                            let chg = (raw & 0x80) != 0;
                            let val = raw & 0x7F;
                            if val == 0 {
                                Some(Reading::default().online(Some(false)))
                            } else {
                                let pct = if val <= 20 { (val * 5).min(100) } else { val.min(100) };
                                Some(Reading::new(pct).charging(chg))
                            }
                        } else {
                            None
                        }
                    })
                } else {
                    None
                }
            } else {
                None
            };

            if let Some(reading) = reading {
                out.push(PolledDevice {
                    key: format!("steelseries:{pid:04X}"),
                    plugin_id: "steelseries-hid".into(),
                    name: prod,
                    kind: if is_aerox_mouse { Kind::Mouse } else { Kind::Headset },
                    link: Link::Receiver24G,
                    reading: Some(reading),
                });
                claimed.insert((0x1038, pid));
                break;
            }
        }
    }
}

// ===========================================================================
// 6. HyperX Cloud / Alpha / Haste 2 (VID 0x03F0 / 0x0951)
// ===========================================================================

fn hx_query(d: &mut HidDev<'_>, req: &[u8], timeout_ms: u64, pred: impl Fn(&[u8]) -> bool) -> Option<Vec<u8>> {
    d.flush();
    if !d.write(req, 200) {
        return None;
    }
    let deadline = Instant::now() + Duration::from_millis(timeout_ms);
    while Instant::now() < deadline {
        let Some(r) = d.read_raw(80) else { continue };
        if pred(&r) {
            return Some(r);
        }
    }
    None
}

pub fn poll_hyperx(
    collections: &[HidCollection],
    claimed: &mut BTreeSet<(u16, u16)>,
    out: &mut Vec<PolledDevice>,
) {
    for vid in [0x03F0u16, 0x0951] {
        for (pid, colls) in group_by_pid(collections, vid, claimed) {
            let prod = colls
                .iter()
                .map(|c| hid::product_string(c))
                .find(|s| !s.is_empty())
                .map(clean_vendor_suffix)
                .unwrap_or_else(|| format!("HyperX ({pid:04X})"));

            let cloud3 = vid == 0x03F0 && matches!(pid, 0x0C9D | 0x069F | 0x0995 | 0x0795 | 0x0AC1);
            let cloud2_hp = vid == 0x03F0 && matches!(pid, 0x018B | 0x0B92);
            let cloud_alpha = vid == 0x03F0 && pid == 0x098D;
            let cloud_alpha2 = vid == 0x03F0 && pid == 0x08B7;
            if !(cloud3 || cloud2_hp || cloud_alpha || cloud_alpha2) {
                continue;
            }

            for c in &colls {
                if !c.is_vendor() || c.out_len < 4 || c.in_len < 5 {
                    continue;
                }
                let Some(mut d) = HidDev::open(c) else { continue };
                let reading = if cloud3 {
                    hx_query(&mut d, &[0x66, 0x82], 600, |r| r.len() >= 5 && r[0] == 0x66 && r[1] == 0x82)
                        .and_then(|conn| {
                            if conn[2] == 0 {
                                return Some(Reading::default().online(Some(false)));
                            }
                            let chg = hx_query(&mut d, &[0x66, 0x8A], 500, |r| r.len() >= 5 && r[0] == 0x66 && r[1] == 0x8A)
                                .is_some_and(|r| r[2] == 1);
                            hx_query(&mut d, &[0x66, 0x89], 500, |r| r.len() >= 5 && r[0] == 0x66 && r[1] == 0x89)
                                .and_then(|r| (r[4] <= 100).then(|| Reading::new(r[4]).charging(chg)))
                        })
                } else if cloud2_hp {
                    hx_query(&mut d, &[0x06, 0xFF, 0xBB, 0x02], 700, |r| {
                        r.len() >= 8 && r[0] == 0x06 && r[1] == 0xFF && r[2] == 0xBB && r[3] == 0x02
                    })
                    .and_then(|r| {
                        (r[7] <= 100).then(|| {
                            let chg = hx_query(&mut d, &[0x06, 0xFF, 0xBB, 0x03], 500, |c| {
                                c.len() >= 5 && c[0] == 0x06 && c[1] == 0xFF && c[2] == 0xBB && c[3] == 0x03
                            })
                            .is_some_and(|c| c[4] == 1);
                            Reading::new(r[7]).charging(chg)
                        })
                    })
                } else if cloud_alpha {
                    hx_query(&mut d, &[0x21, 0xBB, 0x03], 700, |r| r.len() >= 4 && r[0] == 0x21 && r[2] == 0x03)
                        .and_then(|conn| {
                            if conn[3] == 0x01 {
                                return Some(Reading::default().online(Some(false)));
                            }
                            let chg = hx_query(&mut d, &[0x21, 0xBB, 0x0C], 500, |r| r.len() >= 4 && r[0] == 0x21 && r[2] == 0x0C)
                                .is_some_and(|r| r[3] == 0x01);
                            hx_query(&mut d, &[0x21, 0xBB, 0x0B], 500, |r| r.len() >= 4 && r[0] == 0x21 && r[2] == 0x0B)
                                .and_then(|r| (r[3] <= 100).then(|| Reading::new(r[3]).charging(chg)))
                        })
                } else if cloud_alpha2 {
                    hx_query(&mut d, &[0x52, 0x01], 700, |r| r.len() >= 8 && r[0] == 0x53 && r[1] == 0x01)
                        .and_then(|conn| {
                            if conn[2] == 0 {
                                return Some(Reading::default().online(Some(false)));
                            }
                            hx_query(&mut d, &[0x50, 0x02], 500, |r| r.len() >= 8 && r[0] == 0x51 && r[1] == 0x02)
                                .and_then(|r| (r[2] <= 100).then(|| Reading::new(r[2]).charging(r[3] == 0x01)))
                        })
                } else {
                    None
                };

                if let Some(reading) = reading {
                    out.push(PolledDevice {
                        key: format!("hyperx:{pid:04X}"),
                        plugin_id: "hyperx-hid".into(),
                        name: prod,
                        kind: Kind::Headset,
                        link: Link::Receiver24G,
                        reading: Some(reading),
                    });
                    claimed.insert((vid, pid));
                    break;
                }
            }
        }
    }
}

// ===========================================================================
// 7. Xbox 真实 1% 电量（WinRT Windows.Gaming.Input 零依赖 COM 虚表调用）
// ===========================================================================

#[repr(C)]
#[derive(Clone, Copy)]
struct WinGuid {
    data1: u32,
    data2: u16,
    data3: u16,
    data4: [u8; 8],
}

type FnRoInitialize = unsafe extern "system" fn(i32) -> i32;
type FnWinCreateStr = unsafe extern "system" fn(*const u16, u32, *mut *mut c_void) -> i32;
type FnWinDeleteStr = unsafe extern "system" fn(*mut c_void) -> i32;
type FnWinGetStrBuf = unsafe extern "system" fn(*mut c_void, *mut u32) -> *const u16;
type FnRoGetFactory = unsafe extern "system" fn(*mut c_void, *const WinGuid, *mut *mut c_void) -> i32;

struct CombaseApi {
    ro_init: FnRoInitialize,
    create_str: FnWinCreateStr,
    delete_str: FnWinDeleteStr,
    get_buf: FnWinGetStrBuf,
    get_factory: FnRoGetFactory,
}

fn combase_api() -> Option<&'static CombaseApi> {
    use std::sync::OnceLock;
    use windows_sys::Win32::System::LibraryLoader::{GetProcAddress, LoadLibraryW};
    static API: OnceLock<Option<CombaseApi>> = OnceLock::new();
    API.get_or_init(|| unsafe {
        let name: Vec<u16> = "combase.dll\0".encode_utf16().collect();
        let h = LoadLibraryW(name.as_ptr());
        if h.is_null() {
            return None;
        }
        let ro_init = GetProcAddress(h, c"RoInitialize".as_ptr().cast())?;
        let create_str = GetProcAddress(h, c"WindowsCreateString".as_ptr().cast())?;
        let delete_str = GetProcAddress(h, c"WindowsDeleteString".as_ptr().cast())?;
        let get_buf = GetProcAddress(h, c"WindowsGetStringRawBuffer".as_ptr().cast())?;
        let get_factory = GetProcAddress(h, c"RoGetActivationFactory".as_ptr().cast())?;
        Some(CombaseApi {
            ro_init: std::mem::transmute::<unsafe extern "system" fn() -> isize, FnRoInitialize>(ro_init),
            create_str: std::mem::transmute::<unsafe extern "system" fn() -> isize, FnWinCreateStr>(create_str),
            delete_str: std::mem::transmute::<unsafe extern "system" fn() -> isize, FnWinDeleteStr>(delete_str),
            get_buf: std::mem::transmute::<unsafe extern "system" fn() -> isize, FnWinGetStrBuf>(get_buf),
            get_factory: std::mem::transmute::<unsafe extern "system" fn() -> isize, FnRoGetFactory>(get_factory),
        })
    })
    .as_ref()
}

unsafe fn com_release(obj: *mut c_void) {
    if !obj.is_null() {
        let vtbl = *(obj as *const *const usize);
        let release: extern "system" fn(*mut c_void) -> u32 = std::mem::transmute(*vtbl.add(2));
        release(obj);
    }
}

unsafe fn com_qi(obj: *mut c_void, iid: &WinGuid) -> *mut c_void {
    if obj.is_null() {
        return std::ptr::null_mut();
    }
    let vtbl = *(obj as *const *const usize);
    let qi: extern "system" fn(*mut c_void, *const WinGuid, *mut *mut c_void) -> i32 =
        std::mem::transmute(*vtbl);
    let mut out = std::ptr::null_mut();
    if qi(obj, iid, &mut out) >= 0 { out } else { std::ptr::null_mut() }
}

/// 尝试通过 WinRT `Windows.Gaming.Input.RawGameController` 读取 Xbox / GIP 手柄真实 1% 电量。
pub fn poll_xbox_wgi(claimed: &BTreeSet<(u16, u16)>) -> Vec<PolledDevice> {
    let Some(api) = combase_api() else {
        return Vec::new();
    };
    const IID_RAW_STATICS: WinGuid = WinGuid {
        data1: 0xEB8D0792,
        data2: 0xE95A,
        data3: 0x4B19,
        data4: [0xAF, 0xC7, 0x0A, 0x59, 0xF8, 0xBF, 0x75, 0x9E],
    };
    const IID_BAT_INFO: WinGuid = WinGuid {
        data1: 0xDCECC681,
        data2: 0x3963,
        data3: 0x4DA6,
        data4: [0x95, 0x5D, 0x55, 0x3F, 0x3B, 0x6F, 0x61, 0x61],
    };
    const IID_RAW2: WinGuid = WinGuid {
        data1: 0x43C0C035,
        data2: 0xBB73,
        data3: 0x4756,
        data4: [0xA7, 0x87, 0x3E, 0xD6, 0xBE, 0xA6, 0x17, 0xBD],
    };

    let mut out = Vec::new();
    unsafe {
        let _ = (api.ro_init)(1); // RO_INIT_MULTITHREADED
        let cls: Vec<u16> = "Windows.Gaming.Input.RawGameController".encode_utf16().collect();
        let mut hstr = std::ptr::null_mut();
        if (api.create_str)(cls.as_ptr(), cls.len() as u32, &mut hstr) < 0 || hstr.is_null() {
            return out;
        }
        let mut statics = std::ptr::null_mut();
        let hr = (api.get_factory)(hstr, &IID_RAW_STATICS, &mut statics);
        (api.delete_str)(hstr);
        if hr < 0 || statics.is_null() {
            return out;
        }

        // IRawGameControllerStatics: IInspectable (6) + add/rem Added (2) + add/rem Removed (2) + get_RawGameControllers (10)
        let svtbl = *(statics as *const *const usize);
        let get_list: extern "system" fn(*mut c_void, *mut *mut c_void) -> i32 =
            std::mem::transmute(*svtbl.add(10));
        let mut list = std::ptr::null_mut();
        if get_list(statics, &mut list) < 0 || list.is_null() {
            com_release(statics);
            return out;
        }

        // IVectorView: IInspectable (6) + GetAt (6) + get_Size (7)
        let lvtbl = *(list as *const *const usize);
        let get_at: extern "system" fn(*mut c_void, u32, *mut *mut c_void) -> i32 =
            std::mem::transmute(*lvtbl.add(6));
        let get_size: extern "system" fn(*mut c_void, *mut u32) -> i32 =
            std::mem::transmute(*lvtbl.add(7));
        let mut count = 0u32;
        if get_size(list, &mut count) >= 0 {
            for i in 0..count.min(8) {
                let mut raw = std::ptr::null_mut();
                if get_at(list, i, &mut raw) < 0 || raw.is_null() {
                    continue;
                }
                // IRawGameController: IInspectable (6) + AxisCount(6) + ButtonCount(7) + ForceFeedback(8)
                // + HardwareProductId(9) + HardwareVendorId(10)
                let rvtbl = *(raw as *const *const usize);
                let get_pid: extern "system" fn(*mut c_void, *mut u16) -> i32 =
                    std::mem::transmute(*rvtbl.add(9));
                let get_vid: extern "system" fn(*mut c_void, *mut u16) -> i32 =
                    std::mem::transmute(*rvtbl.add(10));
                let (mut vid, mut pid) = (0u16, 0u16);
                let _ = get_vid(raw, &mut vid);
                let _ = get_pid(raw, &mut pid);
                if claimed.contains(&(vid, pid)) {
                    com_release(raw);
                    continue;
                }

                let bat_info = com_qi(raw, &IID_BAT_INFO);
                if !bat_info.is_null() {
                    // IGameControllerBatteryInfo: IInspectable (6) + TryGetBatteryReport (6)
                    let bvtbl = *(bat_info as *const *const usize);
                    let try_get: extern "system" fn(*mut c_void, *mut *mut c_void) -> i32 =
                        std::mem::transmute(*bvtbl.add(6));
                    let mut rep = std::ptr::null_mut();
                    if try_get(bat_info, &mut rep) >= 0 && !rep.is_null() {
                        // IBatteryReport: IInspectable (6) + ChargeRate(6) + DesignCap(7) + FullCap(8) + RemCap(9) + Status(10)
                        let rep_vtbl = *(rep as *const *const usize);
                        let get_full: extern "system" fn(*mut c_void, *mut *mut c_void) -> i32 =
                            std::mem::transmute(*rep_vtbl.add(8));
                        let get_rem: extern "system" fn(*mut c_void, *mut *mut c_void) -> i32 =
                            std::mem::transmute(*rep_vtbl.add(9));
                        let get_st: extern "system" fn(*mut c_void, *mut i32) -> i32 =
                            std::mem::transmute(*rep_vtbl.add(10));
                        let (mut full_ref, mut rem_ref) = (std::ptr::null_mut(), std::ptr::null_mut());
                        let mut status = 0i32; // 0=NotPresent, 1=Discharging, 2=Idle, 3=Charging
                        let _ = get_full(rep, &mut full_ref);
                        let _ = get_rem(rep, &mut rem_ref);
                        let _ = get_st(rep, &mut status);

                        let read_i32 = |iref: *mut c_void| -> Option<i32> {
                            if iref.is_null() {
                                return None;
                            }
                            let vt = *(iref as *const *const usize);
                            let get_v: extern "system" fn(*mut c_void, *mut i32) -> i32 =
                                std::mem::transmute(*vt.add(6));
                            let mut val = 0i32;
                            (get_v(iref, &mut val) >= 0).then_some(val)
                        };
                        let full = read_i32(full_ref).unwrap_or(0);
                        let rem = read_i32(rem_ref).unwrap_or(0);
                        com_release(full_ref);
                        com_release(rem_ref);

                        if full > 0 && status != 0 {
                            let mut name = match vid {
                                0x3537 => "GameSir 手柄".to_string(),
                                0x2DC8 => "8BitDo 手柄".to_string(),
                                _ => "Xbox 无线控制器".to_string(),
                            };
                            let raw2 = com_qi(raw, &IID_RAW2);
                            if !raw2.is_null() {
                                // IRawGameController2: IInspectable (6) + SimpleHaptics(6) + DisplayName(7)
                                let r2vtbl = *(raw2 as *const *const usize);
                                let get_dn: extern "system" fn(*mut c_void, *mut *mut c_void) -> i32 =
                                    std::mem::transmute(*r2vtbl.add(7));
                                let mut dn = std::ptr::null_mut();
                                if get_dn(raw2, &mut dn) >= 0 && !dn.is_null() {
                                    let mut nlen = 0u32;
                                    let ptr = (api.get_buf)(dn, &mut nlen);
                                    if !ptr.is_null() && nlen > 0 && vid != 0x3537 && vid != 0x2DC8 {
                                        let s = String::from_utf16_lossy(std::slice::from_raw_parts(ptr, nlen as usize));
                                        if !s.trim().is_empty() {
                                            name = s.trim().to_string();
                                        }
                                    }
                                    (api.delete_str)(dn);
                                }
                                com_release(raw2);
                            }
                            let pct = ((rem.max(0) as i64 * 100 + full as i64 / 2) / full as i64)
                                .clamp(0, 100) as u8;
                            out.push(PolledDevice {
                                key: format!("xbox-wgi:{vid:04X}:{pid:04X}:{i}"),
                                plugin_id: wmon_core::config::XBOX_ID.into(),
                                name,
                                kind: Kind::Gamepad,
                                link: Link::Receiver24G,
                                reading: Some(Reading::new(pct).charging(status == 3)),
                            });
                        }
                        com_release(rep);
                    }
                    com_release(bat_info);
                }
                com_release(raw);
            }
        }
        com_release(list);
        com_release(statics);
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn voltage_interpolation_and_mapping_are_monotonic() {
        assert_eq!(logi_li_ion_pct(4200), 100);
        assert_eq!(logi_li_ion_pct(3500), 0);
        assert!(logi_li_ion_pct(3900) > logi_li_ion_pct(3750));
        assert_eq!(map_to_100(4, 0, 8), 50);
        assert_eq!(map_to_100(0x9A, 0x64, 0x9A), 100);
    }
}
