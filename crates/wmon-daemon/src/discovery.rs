//! 设备发现层：厂商逻辑设备聚合（多通道合并）+ 蓝牙 / 标准 HID / XInput 通用兜底。

use std::collections::{BTreeMap, BTreeSet, HashMap};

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

use crate::drivers;
use crate::hid::{self, HidCollection};
use crate::plugins::Registry;
use crate::proto::{Endpoint, ProtoKind};
use crate::sys::wide;

pub use wmon_core::config::{is_fallback, BT_ID, HID_ID, XBOX_ID};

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
struct Claimed {
    id: String,
    kind: Kind,
    proto: ProtoKind,
    wired: Option<Endpoint>,
    receiver: Option<Endpoint>,
    name: String,
}

impl Claimed {
    fn read_with(&self, query: impl Fn(&Endpoint, bool) -> Option<Reading>) -> (Link, Option<Reading>) {
        let wired = self.wired.is_some();
        let mut reading = self.wired.as_ref().and_then(|ep| query(ep, true));
        // 休眠和超时都有可能返回无电量的 Reading，仍需尝试接收器。
        if reading.as_ref().and_then(|r| r.percent).is_none() {
            if let Some(ep) = &self.receiver {
                reading = query(ep, false).or(reading);
            }
        }
        if self.proto == ProtoKind::Weisheng {
            if let Some(r) = &mut reading {
                r.charging = wired && r.percent.is_some();
            }
        }
        // 连接方式表示物理接线状态，切换查询端点不会改变插线状态。
        (if wired { Link::Wired } else { Link::Receiver24G }, reading)
    }
}

/// 缓存的 HID 清单（接口路径未变时不重新枚举打开几十个句柄）。
#[derive(Default)]
pub struct Inventory {
    paths: Option<Vec<u16>>,
    registry: Registry,
    unclaimed: Vec<HidCollection>,
    claimed: Vec<Claimed>,
    claimed_vp: BTreeSet<(u16, u16)>,
    auto_detector: drivers::families::AutoDetector,
    pub auto_detect_enabled: bool,
}

impl Inventory {
    pub fn refresh(&mut self, force: bool) {
        let Some(paths) = hid::interface_paths() else { return };
        if !force && self.paths.as_ref() == Some(&paths) {
            return;
        }
        let colls = hid::enumerate_paths(&paths);
        if force || self.paths.is_none() {
            self.registry = Registry::load();
        }
        (self.claimed, self.unclaimed) = claim_logical(colls, &self.registry, hid::product_string);
        self.claimed_vp.clear();
        for c in &self.claimed {
            if let Some(ep) = &c.wired {
                self.claimed_vp.insert((ep.tx.vid, ep.tx.pid));
            }
            if let Some(ep) = &c.receiver {
                self.claimed_vp.insert((ep.tx.vid, ep.tx.pid));
            }
        }
        self.paths = Some(paths);
    }

    pub fn has_gamepads(&self) -> bool {
        self.claimed.iter().any(|c| c.kind == Kind::Gamepad)
            || self.unclaimed.iter().any(|c| {
                (c.vid == 0x054C && matches!(c.pid, 0x05C4 | 0x09CC | 0x0BA0 | 0x0CE6 | 0x0DF2))
                    || matches!(c.vid, 0x37D7 | 0x20BC | 0x20DD | 0x2DC8)
            })
    }

    pub fn poll_all_vendors(&mut self) -> Vec<PolledDevice> {
        let mut out = poll_claimed(self.claimed.iter());
        let mut flagship_vp = self.claimed_vp.clone();
        let extra = drivers::poll_flagship(&self.unclaimed, &mut flagship_vp);
        for d in extra {
            if !out.iter().any(|x| x.key == d.key) {
                out.push(d);
            }
        }
        out.sort_by(|a, b| a.kind.order().cmp(&b.kind.order()).then_with(|| a.name.cmp(&b.name)));
        out
    }

    pub fn poll_plugins(&self, ids: &[String]) -> Vec<PolledDevice> {
        poll_claimed(
            self.claimed
                .iter()
                .filter(|c| ids.iter().any(|id| id == &c.id)),
        )
    }

    pub fn poll_gamepads(&self) -> Vec<PolledDevice> {
        let mut out = poll_claimed(self.claimed.iter().filter(|c| c.kind == Kind::Gamepad));
        let mut vp = self.claimed_vp.clone();
        drivers::flagship::poll_playstation(&self.unclaimed, &mut vp, &mut out);
        drivers::families::poll_dedicated_chinese_gamepads(&self.unclaimed, &mut vp, &mut out);
        out
    }

    pub fn poll_fallbacks(&mut self, vendor_states: &[PolledDevice]) -> Vec<PolledDevice> {
        let mut seen_names: Vec<String> = vendor_states
            .iter()
            .map(|s| s.name.trim().to_lowercase())
            .collect();
        let mut out = Vec::new();
        let mut claimed_vp = self.claimed_vp.clone();
        // 大厂通用驱动已识别的 VID:PID 不再交给标准 HID / 自动探测重复扫
        for d in vendor_states {
            if let Some(hex) = d.key.split(':').nth(1) {
                if let Ok(pid) = u16::from_str_radix(hex, 16) {
                    let vid = match d.plugin_id.as_str() {
                        "logitech-hidpp" => 0x046D,
                        "razer-hid" => 0x1532,
                        "playstation-hid" => 0x054C,
                        "corsair-hid" | "corsair-bragi" => 0x1B1C,
                        "steelseries-hid" => 0x1038,
                        "hyperx-hid" => 0x03F0,
                        "flydigi-hid" => 0x37D7,
                        "beitong-hid" => 0x20BC,
                        "rapoo-vt" => 0x24AE,
                        _ => 0,
                    };
                    if vid != 0 {
                        claimed_vp.insert((vid, pid));
                    }
                }
            }
        }

        // 1. 蓝牙（BLE GATT 0x180F / 经典蓝牙 HFP + TWS RFCOMM 多仓）
        for d in poll_bluetooth() {
            let low = d.name.trim().to_lowercase();
            if !seen_names.contains(&low) {
                seen_names.push(low);
                out.push(d);
            }
        }
        // 2. 标准 HID 电量字段
        for d in poll_standard_hid(&self.unclaimed, &claimed_vp, &seen_names) {
            let low = d.name.trim().to_lowercase();
            if !seen_names.contains(&low) {
                seen_names.push(low);
                out.push(d);
            }
        }
        // 3. Xbox：优先 WinRT Windows.Gaming.Input 真实 1% 电量，再以 XInput 兜底
        let wgi = drivers::flagship::poll_xbox_wgi(&claimed_vp);
        let has_wgi = !wgi.is_empty();
        for d in wgi {
            let low = d.name.trim().to_lowercase();
            if !seen_names.contains(&low) {
                seen_names.push(low);
                out.push(d);
            }
        }
        if !has_wgi {
            for d in poll_xbox(&seen_names) {
                let low = d.name.trim().to_lowercase();
                if !seen_names.contains(&low) {
                    seen_names.push(low);
                    out.push(d);
                }
            }
        }
        // 4. 可选：未知外设安全公模协议族自动探测（默认关闭，仅精确布局匹配）
        if self.auto_detect_enabled {
            for d in self.auto_detector.poll_unknown(&self.unclaimed, &claimed_vp, &seen_names) {
                let low = d.name.trim().to_lowercase();
                if !seen_names.contains(&low) {
                    seen_names.push(low);
                    out.push(d);
                }
            }
        }
        out
    }
}

/// 生成完整硬件诊断报告（供 `--dump` CLI 与设置中心一键导出，零隐私泄露）。
pub fn dump_diagnostics() -> String {
    let mut out = String::with_capacity(4096);
    out.push_str("=== WirelessMonitor 硬件诊断报告 ===\n");
    out.push_str(&format!("版本: {}\n\n", env!("CARGO_PKG_VERSION")));
    out.push_str("--- 1. HID 设备集合 ---\n");
    if let Some(paths) = hid::interface_paths() {
        for c in hid::enumerate_paths(&paths) {
            let iface = c
                .iface
                .map(|m| format!("MI_{m:02X}"))
                .unwrap_or_else(|| "MI_--".into());
            out.push_str(&format!(
                "{:04X}:{:04X}  {}  页={:04X} 用途={:04X}  输入={} 输出={} 特征={}  {}\n",
                c.vid,
                c.pid,
                iface,
                c.usage_page,
                c.usage,
                c.in_len,
                c.out_len,
                c.feat_len,
                hid::product_string(&c)
            ));
        }
    } else {
        out.push_str("(无法枚举 HID 接口)\n");
    }
    out.push_str("\n--- 2. 已识别无线设备与电量 ---\n");
    let mut inv = Inventory {
        auto_detect_enabled: true,
        ..Inventory::default()
    };
    inv.refresh(true);
    let mut all = inv.poll_all_vendors();
    all.extend(inv.poll_fallbacks(&all));
    if all.is_empty() {
        out.push_str("(当前未发现无线设备)\n");
    } else {
        for d in all {
            let pct = d
                .reading
                .as_ref()
                .and_then(|r| r.percent)
                .map(|p| format!("{p}%"))
                .unwrap_or_else(|| "未读到".into());
            let chg = if d.reading.as_ref().is_some_and(|r| r.charging) { " 充电中" } else { "" };
            let sub = d
                .reading
                .as_ref()
                .and_then(|r| r.sub_cells.as_deref())
                .map(|s| format!(" ({s})"))
                .unwrap_or_default();
            out.push_str(&format!(
                "{}  [{} | {} | {}]  {}{}{}\n",
                d.name,
                d.plugin_id,
                d.kind.label(),
                d.link.label(),
                pct,
                chg,
                sub
            ));
        }
    }
    out
}

/// 将属于同一逻辑设备的全部集合（含 2.4G 与 USB 有线）合并为一个 `Claimed`。
fn claim_logical(
    collections: Vec<HidCollection>,
    registry: &Registry,
    product: impl Fn(&HidCollection) -> String,
) -> (Vec<Claimed>, Vec<HidCollection>) {
    let mut groups: BTreeMap<(u16, u16), Vec<HidCollection>> = BTreeMap::new();
    for c in collections {
        if c.vid != 0 {
            groups.entry((c.vid, c.pid)).or_default().push(c);
        }
    }
    let mut out = Vec::new();
    for spec in registry.specs() {
        let (mut wired, mut receiver) = (None, None);
        let mut name = None;
        for p in spec.pids {
            let slot = if p.link == Link::Wired { &mut wired } else { &mut receiver };
            if slot.is_some() {
                continue;
            }
            let last_pid = if p.pid == 0 { u16::MAX } else { p.pid };
            let binding = groups.range((p.vid, p.pid)..=(p.vid, last_pid))
                .find_map(|(&key, members)| spec.proto.bind(members).map(|ep| (key, ep)));
            let Some((key, ep)) = binding else { continue };
            *slot = Some(ep);
            // 只有绑定成功的这一组 VID:PID 才退出标准 HID 兜底。
            for c in groups.remove(&key).unwrap() {
                if name.as_ref().is_some_and(|(preferred, _)| *preferred) {
                    break;
                }
                let candidate = product(&c);
                if !candidate.is_empty() {
                    let lower = candidate.to_ascii_lowercase();
                    let preferred = !lower.contains("dongle") && !lower.contains("receiver");
                    if name.is_none() || preferred {
                        name = Some((preferred, candidate));
                    }
                }
            }
        }
        if wired.is_some() || receiver.is_some() {
            out.push(Claimed {
                id: spec.id.into(),
                kind: spec.kind,
                proto: spec.proto,
                wired,
                receiver,
                name: name.filter(|(preferred, _)| *preferred)
                    .map(|(_, s)| s).unwrap_or_else(|| spec.fallback_name.into()),
            });
        }
    }
    (out, groups.into_values().flatten().collect())
}

fn poll_one(c: &Claimed) -> PolledDevice {
    let (link, reading) = c.read_with(|ep, wired| c.proto.poll_channel(ep, wired));
    PolledDevice {
        key: c.id.clone(),
        plugin_id: c.id.clone(),
        name: c.name.clone(),
        kind: c.kind,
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

fn poll_standard_hid(
    collections: &[HidCollection],
    claimed_vp: &BTreeSet<(u16, u16)>,
    taken: &[String],
) -> Vec<PolledDevice> {
    let mut by_vp: BTreeMap<(u16, u16), Vec<&HidCollection>> = BTreeMap::new();
    for c in collections {
        if c.vid != 0 && !claimed_vp.contains(&(c.vid, c.pid)) {
            by_vp.entry((c.vid, c.pid)).or_default().push(c);
        }
    }
    let mut out = Vec::new();
    for members in by_vp.into_values() {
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
    bt_addr: Option<u64>,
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
                    if b.len() >= 24 && b[..12].eq_ignore_ascii_case(b"BTHENUM\\DEV_") {
                        if let Some(hex) = inst.get(12..24) {
                            if let Ok(addr) = u64::from_str_radix(hex, 16) {
                                if addr != 0 {
                                    slot.bt_addr = Some(addr);
                                }
                            }
                        }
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

    // 收集已连接的经典蓝牙设备地址，对 Nothing / Sony / Galaxy Buds / Soundcore 补充多仓 RFCOMM 电量
    let connected_classic: Vec<(u64, String)> = mains
        .values()
        .filter_map(|m| {
            if m.connected == Some(true) {
                let addr = m.bt_addr?;
                let cleaned = clean_bt_name(&m.name);
                (!cleaned.is_empty()).then_some((addr, cleaned))
            } else {
                None
            }
        })
        .collect();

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

    // 用 RFCOMM 多仓读取结果升级已有蓝牙条目或补充 Windows 未暴露电量的蓝牙耳机
    for rich in drivers::bt_audio::enrich_bt_audio(&connected_classic) {
        if let Some(existing) = out.iter_mut().find(|d| d.name.eq_ignore_ascii_case(&rich.name)) {
            existing.reading = rich.reading;
            existing.kind = Kind::Headset;
        } else {
            out.push(rich);
        }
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

#[cfg(test)]
mod tests {
    use super::*;

    fn keyboard(pid: u16) -> HidCollection {
        HidCollection {
            path: vec![], vid: 0x320F, pid, iface: Some(0), usage_page: 0xFF1C, usage: 146,
            in_len: 9, out_len: 8, feat_len: 0,
        }
    }

    #[test]
    fn wired_timeout_uses_receiver_and_preserves_charging() {
        let (claimed, rest) = claim_logical(
            vec![keyboard(0x5088), keyboard(0x5055)], &Registry::default(), |_| String::new(),
        );
        assert!(rest.is_empty());
        assert_eq!(claimed.len(), 1);
        let (link, reading) = claimed[0].read_with(|_, wired| {
            if wired { Some(Reading::default().online(Some(false))) } else { Some(Reading::new(79)) }
        });
        assert_eq!(link, Link::Wired);
        assert_eq!(reading, Some(Reading::new(79).charging(true)));
        let (_, primary) = claimed[0].read_with(|_, wired| {
            assert!(wired);
            Some(Reading::new(80))
        });
        assert_eq!(primary.unwrap().percent, Some(80));
    }

    #[test]
    fn unusable_endpoints_and_unrelated_gamesir_pid_keep_standard_fallback() {
        let mut short = keyboard(0x5055);
        short.out_len = 1;
        let unrelated = HidCollection { vid: 0x3537, pid: 8, ..keyboard(0) };
        let gamepad = HidCollection { vid: 0x3537, pid: 9, usage_page: 0xFFA0, usage: 1,
            in_len: 32, out_len: 32, ..keyboard(0) };
        let (claimed, rest) = claim_logical(
            vec![short, unrelated, gamepad, keyboard(0x5088)], &Registry::default(), |_| String::new(),
        );
        assert_eq!(claimed.len(), 2);
        assert!(claimed.iter().all(|c| c.wired.is_none()));
        assert_eq!(rest.iter().map(|c| c.pid).collect::<Vec<_>>(), [0x5055, 8]);
    }
}
