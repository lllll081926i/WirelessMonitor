//! 设备发现层：厂商逻辑设备聚合（多通道合并）+ 蓝牙 / 标准 HID / XInput 通用兜底。

use std::collections::{BTreeMap, HashMap};

use windows_sys::core::GUID;
use windows_sys::Win32::Devices::DeviceAndDriverInstallation::{
    CM_Get_DevNode_PropertyW, CM_Get_DevNode_Status, CM_Get_Device_ID_ListW,
    CM_Get_Device_ID_List_SizeW, CM_Locate_DevNodeW, CM_DEVNODE_STATUS_FLAGS,
    CM_GETIDLIST_FILTER_ENUMERATOR, CM_GETIDLIST_FILTER_PRESENT, CM_LOCATE_DEVNODE_NORMAL,
    CM_PROB, CR_BUFFER_SMALL, CR_SUCCESS, DN_HAS_PROBLEM,
};
use windows_sys::Win32::Devices::Properties::DEVPROPTYPE;
use windows_sys::Win32::Foundation::DEVPROPKEY;
use windows_sys::Win32::UI::Input::XboxController::{
    XInputGetBatteryInformation, XInputGetState, BATTERY_DEVTYPE_GAMEPAD, BATTERY_DEVTYPE_HEADSET,
    BATTERY_LEVEL_EMPTY, BATTERY_LEVEL_LOW, BATTERY_LEVEL_MEDIUM, BATTERY_TYPE_ALKALINE,
    BATTERY_TYPE_NIMH, XINPUT_BATTERY_INFORMATION, XINPUT_STATE,
};

use wmon_core::config::DeviceRecord;
use wmon_core::{Kind, Link, Reading};

use crate::hid::{self, HidCollection};
use crate::proto::{self, LogicalSpec};
use crate::sys::wide;

pub const BT_ID: &str = "bt-battery";
pub const HID_ID: &str = "hid-battery";
pub const XBOX_ID: &str = "xbox";

pub fn is_fallback(id: &str) -> bool {
    id == BT_ID || id == HID_ID || id == XBOX_ID
}

/// 一轮探测产出的单台设备结果。
#[derive(Clone, Debug)]
pub struct PolledDevice {
    pub key: String,
    pub plugin_id: String,
    pub name: String,
    pub kind: Kind,
    pub link: Link,
    pub reading: Option<Reading>,
}

/// 一台被厂商逻辑规范认领的设备（已将 2.4G + 有线集合合并）。
pub struct Claimed {
    pub spec: &'static LogicalSpec,
    pub collections: Vec<HidCollection>,
    pub name: String,
}

/// 缓存的 HID 清单（接口路径未变时不重新枚举打开几十个句柄）。
#[derive(Default)]
pub struct Inventory {
    paths: Option<Vec<u16>>,
    collections: Vec<HidCollection>,
    claimed: Vec<Claimed>,
}

impl Inventory {
    pub fn refresh(&mut self, force: bool) {
        let Some(paths) = hid::interface_paths() else { return };
        if !force && self.paths.as_ref() == Some(&paths) {
            return;
        }
        let colls = hid::enumerate_paths(&paths);
        self.claimed = claim_logical(&colls);
        self.collections = colls;
        self.paths = Some(paths);
    }

    pub fn has_gamepads(&self) -> bool {
        self.claimed.iter().any(|c| c.spec.kind == Kind::Gamepad)
    }

    pub fn poll_all_vendors(&self) -> Vec<PolledDevice> {
        poll_claimed(self.claimed.iter())
    }

    pub fn poll_plugins(&self, ids: &[String]) -> Vec<PolledDevice> {
        poll_claimed(
            self.claimed
                .iter()
                .filter(|c| ids.iter().any(|id| id == c.spec.id)),
        )
    }

    pub fn poll_gamepads(&self) -> Vec<PolledDevice> {
        poll_claimed(self.claimed.iter().filter(|c| c.spec.kind == Kind::Gamepad))
    }

    pub fn poll_fallbacks(&self, vendor_states: &[PolledDevice]) -> Vec<PolledDevice> {
        let mut seen_names: Vec<String> = vendor_states
            .iter()
            .map(|s| s.name.trim().to_lowercase())
            .collect();
        let mut out = Vec::new();

        // 1. 蓝牙（BLE GATT 0x180F / 经典蓝牙 HFP）
        for d in poll_bluetooth() {
            let low = d.name.trim().to_lowercase();
            if !seen_names.contains(&low) {
                seen_names.push(low);
                out.push(d);
            }
        }
        // 2. 标准 HID 电量字段
        for d in poll_standard_hid(&self.collections, &seen_names) {
            let low = d.name.trim().to_lowercase();
            if !seen_names.contains(&low) {
                seen_names.push(low);
                out.push(d);
            }
        }
        // 3. XInput（Xbox 手柄与耳机）
        for d in poll_xbox(&seen_names) {
            let low = d.name.trim().to_lowercase();
            if !seen_names.contains(&low) {
                seen_names.push(low);
                out.push(d);
            }
        }
        out
    }
}

/// 将属于同一逻辑设备的全部集合（含 2.4G 与 USB 有线）合并为一个 `Claimed`。
pub fn claim_logical(collections: &[HidCollection]) -> Vec<Claimed> {
    let mut grouped: BTreeMap<usize, Vec<HidCollection>> = BTreeMap::new();
    for c in collections {
        if c.vid == 0 {
            continue;
        }
        if let Some(idx) = proto::SPECS.iter().position(|s| s.match_pid(c).is_some()) {
            grouped.entry(idx).or_default().push(c.clone());
        }
    }
    let mut out = Vec::new();
    for (idx, members) in grouped {
        let spec = &proto::SPECS[idx];
        if !spec.has_endpoint(&members) {
            continue;
        }
        // 优先取设备实际产品名（若同时插着接收器与有线，优先取更干净的名字，不含 Dongle 后缀优先）
        let mut names: Vec<String> = members
            .iter()
            .map(hid::product_string)
            .filter(|s| !s.is_empty())
            .collect();
        names.sort_by_key(|n| {
            let l = n.to_lowercase();
            usize::from(l.contains("dongle") || l.contains("receiver"))
        });
        let name = names
            .into_iter()
            .next()
            .unwrap_or_else(|| spec.fallback_name.to_string());
        out.push(Claimed {
            spec,
            collections: members,
            name,
        });
    }
    out
}

fn poll_one(c: &Claimed) -> PolledDevice {
    let (link, reading, _) = c.spec.poll(&c.collections, 1);
    PolledDevice {
        key: c.spec.id.to_string(),
        plugin_id: c.spec.id.to_string(),
        name: c.name.clone(),
        kind: c.spec.kind,
        link,
        reading,
    }
}

fn poll_claimed<'a>(iter: impl Iterator<Item = &'a Claimed>) -> Vec<PolledDevice> {
    let list: Vec<&Claimed> = iter.collect();
    let mut states: Vec<PolledDevice> = if list.len() <= 1 {
        list.into_iter().map(poll_one).collect()
    } else {
        std::thread::scope(|s| {
            let handles: Vec<_> = list.into_iter().map(|c| s.spawn(move || poll_one(c))).collect();
            handles.into_iter().filter_map(|h| h.join().ok()).collect()
        })
    };
    states.sort_by(|a, b| a.kind.order().cmp(&b.kind.order()).then_with(|| a.name.cmp(&b.name)));
    states
}

// ---------------------------------------------------------------------------
// 标准 HID 电量兜底
// ---------------------------------------------------------------------------

fn poll_standard_hid(collections: &[HidCollection], taken: &[String]) -> Vec<PolledDevice> {
    let mut by_vp: BTreeMap<(u16, u16), Vec<&HidCollection>> = BTreeMap::new();
    for c in collections {
        if c.vid != 0 {
            by_vp.entry((c.vid, c.pid)).or_default().push(c);
        }
    }
    let mut out = Vec::new();
    for ((vid, pid), members) in by_vp {
        if proto::is_claimed_vid_pid(vid, pid) {
            continue;
        }
        let mut percent = None;
        for c in &members {
            if matches!(c.usage_page, 0x01 | 0x84 | 0x85) || (c.feat_len == 0 && c.in_len == 0) {
                continue;
            }
            if let Some(p) = hid::standard_battery(c) {
                percent = Some(p);
                break;
            }
        }
        let Some(percent) = percent else { continue };
        let name = members
            .iter()
            .map(|c| hid::product_string(c))
            .find(|s| !s.is_empty())
            .unwrap_or_else(|| "无线设备".to_string());
        if taken.contains(&name.trim().to_lowercase()) {
            continue;
        }
        let kind = kind_from_hid(&members, &name);
        out.push(PolledDevice {
            key: DeviceRecord::fallback_key(HID_ID, &name),
            plugin_id: HID_ID.to_string(),
            name,
            kind,
            link: Link::Hid,
            reading: Some(Reading::new(percent)),
        });
    }
    out
}

fn kind_from_hid(members: &[&HidCollection], name: &str) -> Kind {
    let (mut m, mut k, mut g) = (false, false, false);
    for c in members {
        if c.usage_page == 0x01 {
            match c.usage {
                0x02 => m = true,
                0x04 | 0x05 => g = true,
                0x06 => k = true,
                _ => {}
            }
        }
    }
    if m {
        Kind::Mouse
    } else if g {
        Kind::Gamepad
    } else if k {
        Kind::Keyboard
    } else {
        wmon_core::names::kind_from_name(name).unwrap_or(Kind::Other)
    }
}

// ---------------------------------------------------------------------------
// Xbox 手柄（XInput）兜底
// ---------------------------------------------------------------------------

fn poll_xbox(taken: &[String]) -> Vec<PolledDevice> {
    if taken.iter().any(|n| n.contains("xbox")) {
        return Vec::new();
    }
    let mut out = Vec::new();
    for user in 0..4u32 {
        let mut st: XINPUT_STATE = unsafe { std::mem::zeroed() };
        if unsafe { XInputGetState(user, &mut st) } != 0 {
            continue;
        }
        for (dev_ty, label, kind) in [
            (BATTERY_DEVTYPE_GAMEPAD, format!("Xbox 控制器 {}", user + 1), Kind::Gamepad),
            (BATTERY_DEVTYPE_HEADSET, format!("Xbox 耳机 {}", user + 1), Kind::Headset),
        ] {
            let mut bat: XINPUT_BATTERY_INFORMATION = unsafe { std::mem::zeroed() };
            if unsafe { XInputGetBatteryInformation(user, dev_ty, &mut bat) } == 0 {
                if let Some(pct) = xbox_percent(bat.BatteryType, bat.BatteryLevel) {
                    out.push(PolledDevice {
                        key: DeviceRecord::fallback_key(XBOX_ID, &label),
                        plugin_id: XBOX_ID.to_string(),
                        name: label,
                        kind,
                        link: Link::Receiver24G,
                        reading: Some(Reading::new(pct).note("XInput 四档")),
                    });
                }
            }
        }
    }
    out
}

fn xbox_percent(ty: u8, lvl: u8) -> Option<u8> {
    if ty != BATTERY_TYPE_ALKALINE && ty != BATTERY_TYPE_NIMH {
        return None;
    }
    Some(match lvl {
        BATTERY_LEVEL_EMPTY => 5,
        BATTERY_LEVEL_LOW => 25,
        BATTERY_LEVEL_MEDIUM => 60,
        _ => 100,
    })
}

// ---------------------------------------------------------------------------
// 蓝牙电量兜底（cfgmgr32）
// ---------------------------------------------------------------------------

const DEVPROP_TYPE_STRING: u32 = 0x12;
const DEVPROP_TYPE_BYTE: u32 = 0x03;
const DEVPROP_TYPE_BOOLEAN: u32 = 0x11;
const DEVPROP_TYPE_UINT32: u32 = 0x07;
const DEVPROP_TYPE_GUID: u32 = 0x0D;

const fn guid(data1: u32, data2: u16, data3: u16, data4: [u8; 8]) -> GUID {
    GUID { data1, data2, data3, data4 }
}
const fn prop_key(fmtid: GUID, pid: u32) -> DEVPROPKEY {
    DEVPROPKEY { fmtid, pid }
}

const KEY_DEVICE_DESC: DEVPROPKEY = prop_key(guid(0xa45c254e, 0xdf1c, 0x4efd, [0x80, 0x20, 0x67, 0xd1, 0x46, 0xa8, 0x50, 0xe0]), 2);
const KEY_FRIENDLY_NAME: DEVPROPKEY = prop_key(guid(0xa45c254e, 0xdf1c, 0x4efd, [0x80, 0x20, 0x67, 0xd1, 0x46, 0xa8, 0x50, 0xe0]), 14);
const KEY_CONTAINER_ID: DEVPROPKEY = prop_key(guid(0x8c7ed206, 0x3f8a, 0x4827, [0xb3, 0xab, 0xae, 0x9e, 0x1f, 0xae, 0xfc, 0x6c]), 2);
const KEY_BT_BATTERY: DEVPROPKEY = prop_key(guid(0x104ea319, 0x6ee2, 0x4701, [0xbd, 0x47, 0x8d, 0xdb, 0xf4, 0x25, 0xbb, 0xe5]), 2);
const KEY_IS_CONNECTED: DEVPROPKEY = prop_key(guid(0x83da6326, 0x97a6, 0x4088, [0x94, 0x53, 0xa1, 0x92, 0x3f, 0x57, 0x3b, 0x29]), 15);
const KEY_CLASS_OF_DEVICE: DEVPROPKEY = prop_key(guid(0x2bd67d8b, 0x8beb, 0x48d5, [0x87, 0xe0, 0x6c, 0xda, 0x34, 0x28, 0x04, 0x0a]), 10);

#[derive(Default)]
struct BtMain {
    name: String,
    class: Option<u32>,
    connected: Option<bool>,
}

struct BtBat {
    name: String,
    percent: u8,
    connected: bool,
}

pub fn poll_bluetooth() -> Vec<PolledDevice> {
    let mut mains: HashMap<String, BtMain> = HashMap::new();
    let mut bats: HashMap<String, BtBat> = HashMap::new();

    for prefix in ["BTHENUM", "BTHLE", "BTHLEDEVICE"] {
        for inst in bt_device_ids(prefix) {
            let id = wide(&inst);
            let mut dev = 0u32;
            if unsafe { CM_Locate_DevNodeW(&mut dev, id.as_ptr(), CM_LOCATE_DEVNODE_NORMAL) } != CR_SUCCESS {
                continue;
            }
            let b = inst.as_bytes();
            let is_main = (b.len() >= 12 && b[..12].eq_ignore_ascii_case(b"BTHENUM\\DEV_"))
                || (b.len() >= 10 && b[..10].eq_ignore_ascii_case(b"BTHLE\\DEV_"));
            let battery = unsafe { byte_prop(dev, &KEY_BT_BATTERY) };
            if !is_main && battery.is_none() {
                continue;
            }
            let connected = unsafe { bool_prop(dev, &KEY_IS_CONNECTED) };
            let container = unsafe { container_id(dev) }.unwrap_or_else(|| inst.clone());
            if is_main {
                let slot = mains.entry(container.clone()).or_default();
                slot.connected = connected;
                if connected == Some(true) {
                    if let Some(n) = unsafe { string_prop(dev, &KEY_FRIENDLY_NAME).or_else(|| string_prop(dev, &KEY_DEVICE_DESC)) } {
                        if !n.is_empty() {
                            slot.name = n;
                        }
                    }
                    if let Some(c) = unsafe { uint32_prop(dev, &KEY_CLASS_OF_DEVICE) } {
                        slot.class = Some(c);
                    }
                }
            }
            let Some(percent) = battery else { continue };
            if percent > 100 || unsafe { has_problem(dev) } {
                continue;
            }
            let conn = connected.unwrap_or(false);
            if matches!(bats.get(&container), Some(prev) if prev.connected && !conn) {
                continue;
            }
            let name = unsafe {
                string_prop(dev, &KEY_FRIENDLY_NAME)
                    .or_else(|| string_prop(dev, &KEY_DEVICE_DESC))
                    .unwrap_or_default()
            };
            bats.insert(container, BtBat { name, percent, connected: conn });
        }
    }

    let mut out: Vec<PolledDevice> = Vec::new();
    for (container, node) in bats {
        let main = mains.get(&container);
        if !main.and_then(|m| m.connected).unwrap_or(node.connected) {
            continue;
        }
        let raw = main
            .map(|m| m.name.as_str())
            .filter(|s| !s.is_empty())
            .unwrap_or(node.name.as_str());
        let name = clean_bt_name(raw);
        if name.is_empty() || out.iter().any(|d| d.name.eq_ignore_ascii_case(&name)) {
            continue;
        }
        let kind = wmon_core::names::kind_from_name(&name)
            .unwrap_or_else(|| main.and_then(|m| m.class).map(kind_from_cod).unwrap_or(Kind::Other));
        out.push(PolledDevice {
            key: DeviceRecord::fallback_key(BT_ID, &name),
            plugin_id: BT_ID.to_string(),
            name,
            kind,
            link: Link::Bluetooth,
            reading: Some(Reading::new(node.percent).online(Some(true))),
        });
    }
    out.sort_by(|a, b| a.name.cmp(&b.name));
    out
}

fn bt_device_ids(prefix: &str) -> Vec<String> {
    let filter = wide(prefix);
    let flags = CM_GETIDLIST_FILTER_ENUMERATOR | CM_GETIDLIST_FILTER_PRESENT;
    let mut len = 0u32;
    if unsafe { CM_Get_Device_ID_List_SizeW(&mut len, filter.as_ptr(), flags) } != CR_SUCCESS || len == 0 {
        return Vec::new();
    }
    let mut buf = vec![0u16; len as usize + 64];
    let cr = unsafe { CM_Get_Device_ID_ListW(filter.as_ptr(), buf.as_mut_ptr(), buf.len() as u32, flags) };
    if cr != CR_SUCCESS && cr != CR_BUFFER_SMALL {
        return Vec::new();
    }
    let mut out = Vec::new();
    let mut i = 0;
    while i < buf.len() && buf[i] != 0 {
        let s = i;
        while i < buf.len() && buf[i] != 0 {
            i += 1;
        }
        out.push(String::from_utf16_lossy(&buf[s..i]));
        i += 1;
    }
    out
}

fn clean_bt_name(name: &str) -> String {
    const SUFFIXES: [&str; 7] = [
        " hands-free ag", " hands-free", " avrcp transport", " stereo", " audio gateway", " le", " (rfcomm)",
    ];
    let mut s = name.trim().to_string();
    loop {
        let lower = s.to_lowercase();
        let mut trimmed = false;
        for suf in SUFFIXES {
            if lower.ends_with(suf) && s.len() > suf.len() {
                s.truncate(s.len() - suf.len());
                s = s.trim_end().to_string();
                trimmed = true;
                break;
            }
        }
        if !trimmed {
            return s;
        }
    }
}

fn kind_from_cod(class: u32) -> Kind {
    let major = (class >> 8) & 0x1F;
    let minor = (class >> 2) & 0x3F;
    match major {
        0x04 => Kind::Headset,
        0x05 => match (minor & 0x0F, minor >> 4) {
            (0x01 | 0x02, _) => Kind::Gamepad,
            (_, 0x01) => Kind::Keyboard,
            (_, 0x02) => Kind::Mouse,
            _ => Kind::Other,
        },
        0x01 => match minor >> 4 {
            0x01 => Kind::Keyboard,
            0x02 => Kind::Mouse,
            0x04 => Kind::Gamepad,
            _ => Kind::Other,
        },
        _ => Kind::Other,
    }
}

unsafe fn read_prop(dev: u32, prop: &DEVPROPKEY, buf: &mut [u8]) -> Option<DEVPROPTYPE> {
    let mut ty: DEVPROPTYPE = 0;
    let mut need = buf.len() as u32;
    (CM_Get_DevNode_PropertyW(dev, prop, &mut ty, buf.as_mut_ptr(), &mut need, 0) == CR_SUCCESS).then_some(ty)
}

unsafe fn string_prop(dev: u32, prop: &DEVPROPKEY) -> Option<String> {
    let mut buf = [0u8; 512];
    if read_prop(dev, prop, &mut buf)? != DEVPROP_TYPE_STRING {
        return None;
    }
    #[allow(clippy::chunks_exact_to_as_chunks)]
    let w: Vec<u16> = buf
        .chunks_exact(2)
        .map(|c| u16::from_le_bytes([c[0], c[1]]))
        .take_while(|&c| c != 0)
        .collect();
    Some(String::from_utf16_lossy(&w).trim().to_string())
}

unsafe fn byte_prop(dev: u32, prop: &DEVPROPKEY) -> Option<u8> {
    let mut buf = [0u8; 8];
    (read_prop(dev, prop, &mut buf)? == DEVPROP_TYPE_BYTE).then_some(buf[0])
}

unsafe fn bool_prop(dev: u32, prop: &DEVPROPKEY) -> Option<bool> {
    let mut buf = [0u8; 8];
    (read_prop(dev, prop, &mut buf)? == DEVPROP_TYPE_BOOLEAN).then_some(buf[0] != 0)
}

unsafe fn uint32_prop(dev: u32, prop: &DEVPROPKEY) -> Option<u32> {
    let mut buf = [0u8; 8];
    (read_prop(dev, prop, &mut buf)? == DEVPROP_TYPE_UINT32)
        .then(|| u32::from_le_bytes([buf[0], buf[1], buf[2], buf[3]]))
}

unsafe fn container_id(dev: u32) -> Option<String> {
    let mut buf = [0u8; 24];
    if read_prop(dev, &KEY_CONTAINER_ID, &mut buf)? != DEVPROP_TYPE_GUID {
        return None;
    }
    let g: GUID = std::ptr::read_unaligned(buf.as_ptr().cast());
    Some(format!(
        "{:08X}-{:04X}-{:04X}-{:02X}{:02X}-{:02X}{:02X}{:02X}{:02X}{:02X}{:02X}",
        g.data1, g.data2, g.data3, g.data4[0], g.data4[1], g.data4[2], g.data4[3], g.data4[4],
        g.data4[5], g.data4[6], g.data4[7]
    ))
}

unsafe fn has_problem(dev: u32) -> bool {
    let (mut status, mut prob): (CM_DEVNODE_STATUS_FLAGS, CM_PROB) = (0, 0);
    CM_Get_DevNode_Status(&mut status, &mut prob, dev, 0) == 0 && (status & DN_HAS_PROBLEM) != 0
}
