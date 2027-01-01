//! 国产与客制化公模协议族 + 专用国产手柄 + 雷柏被动监听 + 安全未知设备自动识别引擎。

use std::collections::{BTreeMap, BTreeSet, HashMap};
use std::fs;
use std::path::PathBuf;
use std::time::{Duration, Instant, SystemTime, UNIX_EPOCH};

use wmon_core::{Kind, Link, Reading};

use crate::discovery::PolledDevice;
use crate::hid::{self, HidCollection, HidDev};
use crate::proto::{CompxEncoding, ProtoKind};

// ===========================================================================
// 1. 飞智 (Flydigi) / 北通 (BEITONG) / 八位堂 (8BitDo) 无线手柄
// ===========================================================================

pub fn poll_dedicated_chinese_gamepads(
    collections: &[HidCollection],
    claimed: &mut BTreeSet<(u16, u16)>,
    out: &mut Vec<PolledDevice>,
) {
    poll_flydigi(collections, claimed, out);
    poll_beitong(collections, claimed, out);
    poll_eightbitdo(collections, claimed, out);
}

fn poll_flydigi(
    collections: &[HidCollection],
    claimed: &mut BTreeSet<(u16, u16)>,
    out: &mut Vec<PolledDevice>,
) {
    struct Model {
        pid: u16,
        rid: u8,
        ids: &'static [u8],
        name: &'static str,
        step: u8,
        max_lvl: u8,
    }
    const MODELS: &[Model] = &[
        Model { pid: 0x2401, rid: 0x00, ids: &[130], name: "飞智 黑武士 5 Pro", step: 20, max_lvl: 5 },
        Model { pid: 0x2501, rid: 0x03, ids: &[128, 129, 133, 134, 135], name: "飞智 八爪鱼 5", step: 20, max_lvl: 5 },
        Model { pid: 0x2502, rid: 0x00, ids: &[149, 150, 152], name: "飞智 八爪鱼 6", step: 10, max_lvl: 10 },
    ];
    for m in MODELS {
        if claimed.contains(&(0x37D7, m.pid)) {
            continue;
        }
        let Some(c) = collections.iter().find(|c| {
            c.vid == 0x37D7 && c.pid == m.pid && c.usage_page == 0xFFA0 && c.usage == 1 && c.in_len >= 12 && c.out_len >= 6
        }) else {
            continue;
        };
        let Some(mut d) = HidDev::open(c) else { continue };
        d.flush();
        let read_reply = |dev: &mut HidDev<'_>, cmd: u8| -> Option<Vec<u8>> {
            let end = Instant::now() + Duration::from_millis(650);
            while Instant::now() < end {
                let Some(mut r) = dev.read(120) else { continue };
                if r.len() >= 4 && r[0] == 0x04 && r[1] == 0x5A && r[2] == 0xA5 {
                    r.remove(0);
                }
                if r.len() >= 5 && r[0] == 0x5A && r[1] == 0xA5 && r[2] == cmd {
                    return Some(r);
                }
            }
            None
        };
        if !d.write(&[m.rid, 0x5A, 0xA5, 0x07, 0, 0], 200) {
            continue;
        }
        let modern = read_reply(&mut d, 0x07).is_some_and(|r| r[3] == 1 && r[4] == 0);
        if !d.write(&[m.rid, 0x5A, 0xA5, 0x01, 2, 0], 200) {
            continue;
        }
        let Some(r) = read_reply(&mut d, 0x01) else { continue };
        if r.len() < 12 || !m.ids.contains(&r[5]) {
            continue;
        }
        let lvl = r[11] & 0x0F;
        let state = r[11] >> 4;
        if state > 2 || lvl > m.max_lvl {
            continue;
        }
        let wireless = r[6] == if modern { 1 } else { 2 };
        let pct = if state == 2 { 100 } else { (lvl * m.step).min(100) };
        out.push(PolledDevice {
            key: format!("flydigi:{:04X}", m.pid),
            plugin_id: "flydigi-hid".into(),
            name: m.name.into(),
            kind: Kind::Gamepad,
            link: if wireless { Link::Receiver24G } else { Link::Wired },
            reading: Some(Reading::new(pct).charging(state == 1)),
        });
        claimed.insert((0x37D7, m.pid));
    }
}

fn beitong_enc(x: u8) -> u8 {
    const NIB: [u8; 16] = [0x0, 0xA, 0x6, 0xF, 0x1, 0xC, 0x2, 0x9, 0xE, 0x3, 0x7, 0xD, 0x4, 0xB, 0x5, 0x8];
    (NIB[(x >> 4) as usize] << 4) | ((x & 0x0F) ^ 0x08)
}

fn beitong_dec(x: u8) -> u8 {
    const NIB: [u8; 16] = [0x0, 0xA, 0x6, 0xF, 0x1, 0xC, 0x2, 0x9, 0xE, 0x3, 0x7, 0xD, 0x4, 0xB, 0x5, 0x8];
    let hi = NIB.iter().position(|&v| v == (x >> 4)).unwrap_or(0) as u8;
    (hi << 4) | ((x & 0x0F) ^ 0x08)
}

fn poll_beitong(
    collections: &[HidCollection],
    claimed: &mut BTreeSet<(u16, u16)>,
    out: &mut Vec<PolledDevice>,
) {
    for c in collections {
        let is_bt = (c.vid == 0x20BC && matches!(c.pid, 0x5128 | 0x515C | 0x5130 | 0x5146 | 0x5145))
            || (c.vid == 0x20DD && matches!(c.pid, 0x5146 | 0x5145));
        if !is_bt || claimed.contains(&(c.vid, c.pid)) {
            continue;
        }
        if c.usage_page != 0x00FF || c.usage != 0x0003 || c.out_len < 3 || c.in_len < 5 {
            continue;
        }
        let Some(mut d) = HidDev::open(c) else { continue };
        let plain = c.pid == 0x5130;
        let dec = |x: u8| if plain { x } else { beitong_dec(x) };
        let req_cmd = if plain { 0x15 } else { beitong_enc(0x15) };
        let end = Instant::now() + Duration::from_millis(750);
        let mut got = None;
        while Instant::now() < end && got.is_none() {
            d.flush();
            if !d.write(&[0x02, req_cmd], 150) {
                break;
            }
            for _ in 0..4 {
                let Some(r) = d.read_raw(140) else { break };
                if r.len() >= 5 && r[0] == 0x02 && dec(r[1]) == 0x15 {
                    let lvl = dec(r[2]);
                    let st = dec(r[4]) & 0x0F;
                    if lvl <= 100 && (!plain || r[2..].iter().any(|&b| b != 0)) {
                        got = Some(Reading::new(lvl).charging(st == 1 || st == 2));
                        break;
                    }
                }
            }
        }
        if let Some(reading) = got {
            let name = match c.pid {
                0x5128 => "北通 鲲鹏 20",
                0x515C => "北通 鲲鹏 40D",
                0x5130 => "北通 鲲鹏 70",
                _ => "北通 鲲鹏 40",
            };
            out.push(PolledDevice {
                key: format!("beitong:{:04X}", c.pid),
                plugin_id: "beitong-hid".into(),
                name: name.into(),
                kind: Kind::Gamepad,
                link: if c.pid == 0x5145 { Link::Wired } else { Link::Receiver24G },
                reading: Some(reading),
            });
            claimed.insert((c.vid, c.pid));
        }
    }
}

fn poll_eightbitdo(
    collections: &[HidCollection],
    claimed: &mut BTreeSet<(u16, u16)>,
    out: &mut Vec<PolledDevice>,
) {
    // 8BitDo Retro 87 机械键盘 (`2DC8:202E` 接收器 / `2DC8:2028` 有线)
    for c in collections {
        if c.vid != 0x2DC8 || !matches!(c.pid, 0x202E | 0x2028) || claimed.contains(&(c.vid, c.pid)) {
            continue;
        }
        if c.usage_page != 0xFFA0 || c.out_len < 16 || c.in_len < 16 {
            continue;
        }
        let Some(mut d) = HidDev::open(c) else { continue };
        d.flush();
        if d.write(&[0x00, 0x81, 0x04, 0x0B], 200) {
            if let Some(r) = d.read(450) {
                if r.len() >= 6 && r[0] == 0x81 && r[1] == 0x04 && r[4] <= 100 {
                    let chg = r[5] == 1;
                    out.push(PolledDevice {
                        key: "8bitdo:retro87".into(),
                        plugin_id: "8bitdo-hid".into(),
                        name: "8BitDo Retro 87 机械键盘".into(),
                        kind: Kind::Keyboard,
                        link: if c.pid == 0x2028 { Link::Wired } else { Link::Receiver24G },
                        reading: Some(Reading::new(r[4]).charging(chg)),
                    });
                    claimed.insert((c.vid, c.pid));
                }
            }
        }
    }
}

// ===========================================================================
// 2. 雷柏 Rapoo VT 被动监听（VID 0x24AE，纯只读不发包）
// ===========================================================================

pub fn poll_rapoo_passive(
    collections: &[HidCollection],
    claimed: &mut BTreeSet<(u16, u16)>,
    out: &mut Vec<PolledDevice>,
) {
    const LEGACY_BB_PIDS: &[u16] = &[
        0x1215, 0x4415, 0x1233, 0x4433, 0x1244, 0x185A, 0x1200, 0x1205, 0x1211, 0x1214,
        0x1227, 0x1230, 0x1231, 0x1235, 0x1213, 0x1845, 0x184B, 0x1861,
    ];
    for c in collections {
        if c.vid != 0x24AE || claimed.contains(&(c.vid, c.pid)) {
            continue;
        }
        if c.usage_page != 0xFF00 || c.usage != 0x0002 {
            continue;
        }
        let is_nrf54 = matches!(c.in_len, 13 | 16 | 19);
        let is_bb = c.in_len == 7 && LEGACY_BB_PIDS.contains(&c.pid);
        if !is_nrf54 && !is_bb {
            continue;
        }
        let Some(mut d) = HidDev::open_read_only(c) else { continue };
        let end = Instant::now() + Duration::from_millis(650);
        let mut reading = None;
        while Instant::now() < end {
            let Some(r) = d.read_raw(120) else { continue };
            if is_nrf54 && r.len() >= 9 && r[0] == 0x07 && r[8] <= 100 && r[8] > 0 {
                let chg = r[7] == 0x01 || r[7] == 0x02;
                reading = Some(Reading::new(r[8]).charging(chg));
                break;
            }
            if is_bb && r.len() >= 7 && r[0] == 0xBB && r[1] == 0xB0 && r[6] <= 100 {
                let chg = r[5] == 0x02;
                reading = Some(Reading::new(r[6]).charging(chg));
                break;
            }
        }
        if let Some(reading) = reading {
            let prod = hid::product_string(c);
            let name = if prod.is_empty() {
                format!("雷柏 VT 鼠标 ({:04X})", c.pid)
            } else {
                prod
            };
            out.push(PolledDevice {
                key: format!("rapoo:{:04X}", c.pid),
                plugin_id: "rapoo-vt".into(),
                name,
                kind: Kind::Mouse,
                link: if c.pid >= 0x4000 { Link::Wired } else { Link::Receiver24G },
                reading: Some(reading),
            });
            claimed.insert((c.vid, c.pid));
        }
    }
}

// ===========================================================================
// 3. 未知设备安全公模自动识别引擎（默认关闭，仅精确 HID 布局匹配 + 记忆 + 退避）
// ===========================================================================

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
enum AutoFamily {
    Compx17,
    Evision,
    DriverCore,
    Launcher,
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

impl AutoFamily {
    fn tag(self) -> &'static str {
        match self {
            Self::Compx17 => "compx17",
            Self::Evision => "evision",
            Self::DriverCore => "drivercore",
            Self::Launcher => "launcher",
            Self::AtkBitmouse => "bitmouse",
            Self::AtkHoltek => "holtek",
            Self::NearLink => "nearlink",
            Self::Icarus => "icarus",
            Self::BlkHeadset => "blk",
            Self::AirohaRace => "race",
            Self::Semico => "semico",
            Self::SonixFefc => "sonix-fefc",
            Self::MchoseG3 => "yjx",
            Self::Raigor => "raigor",
        }
    }

    fn from_tag(s: &str) -> Option<Self> {
        match s {
            "compx17" => Some(Self::Compx17),
            "evision" => Some(Self::Evision),
            "drivercore" => Some(Self::DriverCore),
            "launcher" => Some(Self::Launcher),
            "bitmouse" => Some(Self::AtkBitmouse),
            "holtek" => Some(Self::AtkHoltek),
            "nearlink" => Some(Self::NearLink),
            "icarus" => Some(Self::Icarus),
            "blk" => Some(Self::BlkHeadset),
            "race" => Some(Self::AirohaRace),
            "semico" => Some(Self::Semico),
            "sonix-fefc" => Some(Self::SonixFefc),
            "yjx" => Some(Self::MchoseG3),
            "raigor" => Some(Self::Raigor),
            _ => None,
        }
    }

    fn proto(self) -> ProtoKind {
        match self {
            Self::Compx17 => ProtoKind::Compx17 {
                encoding: CompxEncoding::Percent,
                check_connect: true,
            },
            Self::Evision => ProtoKind::Weisheng,
            Self::DriverCore => ProtoKind::Sinowealth65,
            Self::Launcher => ProtoKind::Nordic64,
            Self::AtkBitmouse => ProtoKind::AtkBitmouse,
            Self::AtkHoltek => ProtoKind::AtkHoltek,
            Self::NearLink => ProtoKind::NearLink,
            Self::Icarus => ProtoKind::Icarus,
            Self::BlkHeadset => ProtoKind::BlkHeadset,
            Self::AirohaRace => ProtoKind::AirohaRace,
            Self::Semico => ProtoKind::Semico,
            Self::SonixFefc => ProtoKind::SonixFefc,
            Self::MchoseG3 => ProtoKind::MchoseG3,
            Self::Raigor => ProtoKind::Raigor,
        }
    }

    fn default_kind(self) -> Kind {
        match self {
            Self::BlkHeadset | Self::AirohaRace => Kind::Headset,
            Self::Evision | Self::Semico | Self::SonixFefc => Kind::Keyboard,
            _ => Kind::Mouse,
        }
    }

    /// 严格精确的 HID 集合签名检查（绝不使用宽泛的 `feat_len >= N` 盲扫）。
    fn matches_exact(self, c: &HidCollection) -> bool {
        match self {
            Self::Compx17 => c.usage_page == 0xFF02 && c.usage == 0x0002 && c.feat_len == 17,
            Self::Evision => c.usage_page == 0xFF1C && c.usage == 0x0092 && c.in_len == 64 && c.out_len == 64,
            Self::DriverCore => c.usage_page == 0xFFFF && c.usage == 0x0000 && c.in_len == 0 && c.out_len == 0 && c.feat_len == 65,
            Self::Launcher => c.usage_page == 0xFF0A && c.usage == 0x0001 && c.in_len == 65 && c.out_len == 65,
            Self::AtkBitmouse => c.usage_page == 0xFF05 && c.usage == 0x0001 && c.in_len == 64 && c.out_len == 64,
            Self::AtkHoltek => c.usage_page == 0xFF10 && c.usage == 0x0001 && c.in_len == 65 && c.out_len == 65 && c.feat_len == 9,
            Self::NearLink => c.usage_page == 0xFFA0 && c.usage == 0x0002 && c.in_len == 64 && c.out_len == 64,
            Self::Icarus => c.usage_page == 0xFFB2 && c.usage == 0x0001 && c.in_len == 64 && c.out_len == 64,
            Self::BlkHeadset => c.vid != 0x36F9 && c.usage_page == 0xFF90 && c.usage == 0x0001 && matches!(c.in_len, 64 | 65) && c.in_len == c.out_len && c.feat_len == 0,
            Self::AirohaRace => !matches!(c.vid, 0x413C | 0x03F0 | 0x0951) && c.usage_page == 0xFF13 && c.usage == 0x0001 && c.in_len == 62 && c.out_len == 62,
            Self::Semico => c.iface == Some(0) && c.usage_page == 0xFF02 && c.usage == 0x0002 && c.in_len == 65 && c.out_len == 65,
            Self::SonixFefc => c.usage_page == 0xFF80 && c.usage == 0x0001 && c.in_len == 33 && c.out_len == 33,
            Self::MchoseG3 => c.usage_page == 0xFF01 && c.usage == 0x0010 && c.in_len == 65 && c.out_len == 65,
            Self::Raigor => c.usage_page == 0xFFB5 && c.usage == 0x0001 && c.in_len == 8 && c.out_len == 8,
        }
    }

    const ALL: [Self; 14] = [
        Self::Compx17,
        Self::Evision,
        Self::DriverCore,
        Self::Launcher,
        Self::AtkBitmouse,
        Self::AtkHoltek,
        Self::NearLink,
        Self::Icarus,
        Self::BlkHeadset,
        Self::AirohaRace,
        Self::Semico,
        Self::SonixFefc,
        Self::MchoseG3,
        Self::Raigor,
    ];
}

#[derive(Default)]
struct MemoryEntry {
    family: Option<AutoFamily>,
    fails: u32,
    next_try_unix: u64,
}

#[derive(Default)]
pub struct AutoDetector {
    loaded: bool,
    mem: HashMap<(u16, u16), MemoryEntry>,
}

impl AutoDetector {
    fn path() -> Option<PathBuf> {
        let base = std::env::var_os("LOCALAPPDATA")?;
        Some(PathBuf::from(base).join("WirelessMonitor").join("autodetect.tsv"))
    }

    fn ensure_loaded(&mut self) {
        if self.loaded {
            return;
        }
        self.loaded = true;
        let Some(p) = Self::path() else { return };
        let Ok(text) = fs::read_to_string(p) else { return };
        for line in text.lines() {
            let parts: Vec<&str> = line.split('\t').collect();
            if parts.len() < 4 {
                continue;
            }
            let (Ok(vid), Ok(pid)) = (u16::from_str_radix(parts[0], 16), u16::from_str_radix(parts[1], 16)) else {
                continue;
            };
            self.mem.insert(
                (vid, pid),
                MemoryEntry {
                    family: AutoFamily::from_tag(parts[2]),
                    fails: parts[3].parse().unwrap_or(0),
                    next_try_unix: parts.get(4).and_then(|s| s.parse().ok()).unwrap_or(0),
                },
            );
        }
    }

    fn save(&self) {
        let Some(p) = Self::path() else { return };
        if let Some(dir) = p.parent() {
            let _ = fs::create_dir_all(dir);
        }
        let mut out = String::new();
        for ((vid, pid), e) in &self.mem {
            out.push_str(&format!(
                "{vid:04X}\t{pid:04X}\t{}\t{}\t{}\n",
                e.family.map(|f| f.tag()).unwrap_or("-"),
                e.fails,
                e.next_try_unix,
            ));
        }
        let _ = fs::write(p, out);
    }

    pub fn poll_unknown(
        &mut self,
        unclaimed: &[HidCollection],
        claimed_vp: &BTreeSet<(u16, u16)>,
        taken_names: &[String],
    ) -> Vec<PolledDevice> {
        self.ensure_loaded();
        let now = SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .map(|d| d.as_secs())
            .unwrap_or(0);

        let mut by_vp: BTreeMap<(u16, u16), Vec<&HidCollection>> = BTreeMap::new();
        for c in unclaimed {
            if c.vid != 0 && !claimed_vp.contains(&(c.vid, c.pid)) {
                by_vp.entry((c.vid, c.pid)).or_default().push(c);
            }
        }

        let mut out = Vec::new();
        let mut dirty = false;

        for ((vid, pid), members) in by_vp {
            // 跳过游戏手柄（避免干扰摇杆/震动固件）
            if members.iter().any(|c| c.usage_page == 0x01 && matches!(c.usage, 0x04 | 0x05)) {
                continue;
            }
            let name = members
                .iter()
                .map(|c| hid::product_string(c))
                .find(|s| !s.is_empty())
                .unwrap_or_else(|| format!("无线设备 ({vid:04X}:{pid:04X})"));
            let low_name = name.to_ascii_lowercase();
            if low_name.contains("bootloader") || low_name.contains("updater") || low_name.contains("dfu") {
                continue;
            }
            if taken_names.contains(&low_name) {
                continue;
            }

            if let Some(entry) = self.mem.get(&(vid, pid)) {
                if entry.family.is_none() && now < entry.next_try_unix {
                    continue;
                }
            }

            let known_fam = self.mem.get(&(vid, pid)).and_then(|e| e.family);
            let candidates: Vec<AutoFamily> = match known_fam {
                Some(f) => vec![f],
                None => AutoFamily::ALL
                    .into_iter()
                    .filter(|f| members.iter().any(|c| f.matches_exact(c)))
                    .collect(),
            };
            if candidates.is_empty() {
                continue;
            }

            let mut matched = None;
            let owned: Vec<HidCollection> = members.iter().map(|c| (*c).clone()).collect();
            for fam in candidates {
                let proto = fam.proto();
                if let Some(ep) = proto.bind(&owned) {
                    if let Some(rd) = proto.poll_channel(&ep, false) {
                        if rd.percent.is_some() {
                            matched = Some((fam, rd));
                            break;
                        }
                    }
                }
            }

            if let Some((fam, rd)) = matched {
                let entry = self.mem.entry((vid, pid)).or_default();
                if entry.family != Some(fam) || entry.fails != 0 {
                    entry.family = Some(fam);
                    entry.fails = 0;
                    entry.next_try_unix = 0;
                    dirty = true;
                }
                let kind = wmon_core::names::kind_from_name(&name).unwrap_or_else(|| fam.default_kind());
                out.push(PolledDevice {
                    key: format!("auto:{vid:04X}:{pid:04X}"),
                    plugin_id: format!("auto-{}", fam.tag()),
                    name,
                    kind,
                    link: Link::Receiver24G,
                    reading: Some(rd.note(format!("自动识别 · {}", fam.tag()))),
                });
            } else if known_fam.is_none() {
                let entry = self.mem.entry((vid, pid)).or_default();
                entry.fails = entry.fails.saturating_add(1);
                // 指数退避：5m -> 15m -> 1h -> 6h -> 24h
                let backoff = match entry.fails {
                    1 => 300,
                    2 => 900,
                    3 => 3600,
                    4 => 21_600,
                    _ => 86_400,
                };
                entry.next_try_unix = now.saturating_add(backoff);
                dirty = true;
            }
        }

        if dirty {
            self.save();
        }
        out
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn beitong_nibble_cipher_roundtrip() {
        for b in 0u8..=255 {
            assert_eq!(beitong_dec(beitong_enc(b)), b);
        }
        assert_eq!(beitong_enc(0x15), 0xAD);
    }
}
