//! 蓝牙设备电量兜底。
//!
//! 不连蓝牙栈、不自己读 GATT：Windows 已经把电量放进设备的设备属性里了
//! （`DEVPKEY_Bluetooth_Battery`，就是「设置 → 蓝牙和设备」里显示的那个数）。
//! 这里只做三件事：
//!
//! 1. 枚举 `BTHENUM\` / `BTHLE\` 设备节点，按 ContainerId 归并成「一台设备」；
//! 2. 读电量属性、连接状态、Class of Device（用来判断是耳机/鼠标/键盘）；
//! 3. 过滤掉已断开的、有问题的节点，去掉服务节点名后缀。
//!
//! 电量来源本身覆盖两种标准通道：
//! * BLE GATT Battery Service `0x180F`（真无线、BLE 鼠标键盘）；
//! * 经典蓝牙 HFP 电量指示（头戴耳机）。

use std::collections::HashMap;

use windows_sys::core::GUID;
use windows_sys::Win32::Devices::DeviceAndDriverInstallation::{
    CM_Get_DevNode_PropertyW, CM_Get_DevNode_Status, CM_Get_Device_ID_ListW,
    CM_Get_Device_ID_List_SizeW, CM_Locate_DevNodeW, CM_DEVNODE_STATUS_FLAGS,
    CM_GETIDLIST_FILTER_ENUMERATOR, CM_GETIDLIST_FILTER_PRESENT, CM_LOCATE_DEVNODE_NORMAL,
    CM_PROB, CR_BUFFER_SMALL, CR_SUCCESS, DN_HAS_PROBLEM,
};
use windows_sys::Win32::Foundation::DEVPROPKEY;
use windows_sys::Win32::Devices::Properties::DEVPROPTYPE;

use crate::fallback::{Fallback, Taken, BT_ID};
use crate::plugin::{BatteryPlugin, DeviceState, Kind, Link, Reading};

// 设备属性类型（devpropdef.h）
const DEVPROP_TYPE_STRING: u32 = 0x12;
const DEVPROP_TYPE_BYTE: u32 = 0x03;
const DEVPROP_TYPE_BOOLEAN: u32 = 0x11;
const DEVPROP_TYPE_UINT32: u32 = 0x07;
const DEVPROP_TYPE_GUID: u32 = 0x0D;

const fn guid(d1: u32, d2: u16, d3: u16, d4: [u8; 8]) -> GUID {
    GUID {
        data1: d1,
        data2: d2,
        data3: d3,
        data4: d4,
    }
}

const fn key(fmtid: GUID, pid: u32) -> DEVPROPKEY {
    DEVPROPKEY { fmtid, pid }
}

/// 宽字符 + 结尾 NUL（cfgmgr32 的接口都要 `PCWSTR`）。
fn wide(s: &str) -> Vec<u16> {
    use std::os::windows::ffi::OsStrExt;
    std::ffi::OsStr::new(s)
        .encode_wide()
        .chain(std::iter::once(0))
        .collect()
}

/// DEVPKEY_Device_DeviceDesc
const KEY_DEVICE_DESC: DEVPROPKEY = key(
    guid(0xa45c254e, 0xdf1c, 0x4efd, [0x80, 0x20, 0x67, 0xd1, 0x46, 0xa8, 0x50, 0xe0]),
    2,
);
/// DEVPKEY_Device_FriendlyName
const KEY_FRIENDLY_NAME: DEVPROPKEY = key(
    guid(0xa45c254e, 0xdf1c, 0x4efd, [0x80, 0x20, 0x67, 0xd1, 0x46, 0xa8, 0x50, 0xe0]),
    14,
);
/// DEVPKEY_Device_ContainerId
const KEY_CONTAINER_ID: DEVPROPKEY = key(
    guid(0x8c7ed206, 0x3f8a, 0x4827, [0xb3, 0xab, 0xae, 0x9e, 0x1f, 0xae, 0xfc, 0x6c]),
    2,
);
/// 蓝牙电量（0..100）：Windows 从 Battery Service / HFP 读到的值
const KEY_BT_BATTERY: DEVPROPKEY = key(
    guid(0x104ea319, 0x6ee2, 0x4701, [0xbd, 0x47, 0x8d, 0xdb, 0xf4, 0x25, 0xbb, 0xe5]),
    2,
);
/// DEVPKEY_Device_IsConnected
const KEY_IS_CONNECTED: DEVPROPKEY = key(
    guid(0x83da6326, 0x97a6, 0x4088, [0x94, 0x53, 0xa1, 0x92, 0x3f, 0x57, 0x3b, 0x29]),
    15,
);
/// 蓝牙 Class of Device（DEVPKEY_Bluetooth_ClassOfDevice）
const KEY_CLASS_OF_DEVICE: DEVPROPKEY = key(
    guid(0x2bd67d8b, 0x8beb, 0x48d5, [0x87, 0xe0, 0x6c, 0xda, 0x34, 0x28, 0x04, 0x0a]),
    10,
);

/// 同一个 ContainerId 下的主设备节点信息（名字 / 类别 / 是否连接）。
#[derive(Default)]
struct MainNode {
    name: String,
    class: Option<u32>,
    connected: Option<bool>,
}

/// 带电量的服务节点。
struct BatteryNode {
    name: String,
    percent: u8,
    connected: bool,
}

pub struct BluetoothDevices;

/// 一个蓝牙设备节点（主设备或它的某个服务节点）。
pub struct Node {
    pub container: String,
    pub instance: String,
    pub is_main: bool,
    pub name: String,
    pub battery: Option<u8>,
    pub connected: Option<bool>,
    pub class: Option<u32>,
    pub problem: bool,
}

impl BluetoothDevices {
    /// 直接返回当前**已连接**的蓝牙设备（不发包、不唤醒设备）。
    ///
    /// 供 5 秒一次的快速探测使用。不做 `Taken` 去重 —— 调用方
    /// （`main.rs`）自己知道哪些名字已被厂商插件占用。
    pub fn poll_online(&self) -> Vec<DeviceState> {
        collect_connected()
    }
}

impl Fallback for BluetoothDevices {
    fn id(&self) -> &'static str {
        BT_ID
    }

    fn poll(&self, taken: &Taken, _plugins: &[Box<dyn BatteryPlugin>]) -> Vec<DeviceState> {
        let mut out = collect_connected();
        // 同一台设备可能既有 HID 集合（被插件认领）、又有蓝牙电量属性，
        // 名字已经出现过的不再重复上报。
        out.retain(|d| !taken.has_name(&d.name));
        out
    }
}

/// 扫一遍设备树，返回当前已连接、且能读到电量的蓝牙设备。
///
/// 这是蓝牙层唯一的实现，`Fallback::poll` 与 `poll_online` 共用，
/// 避免两处逻辑各改一半导致行为分叉。
fn collect_connected() -> Vec<DeviceState> {
    let mut out: Vec<DeviceState> = Vec::new();
    let mut mains: HashMap<String, MainNode> = HashMap::new();
    let mut batteries: HashMap<String, BatteryNode> = HashMap::new();

    for node in scan() {
        if node.is_main {
            let slot = mains.entry(node.container.clone()).or_default();
            if !node.name.is_empty() {
                slot.name = node.name.clone();
            }
            if node.class.is_some() {
                slot.class = node.class;
            }
            slot.connected = node.connected;
        }

        let Some(percent) = node.battery else { continue };
        if percent > 100 || node.problem {
            continue;
        }
        let connected = node.connected.unwrap_or(false);
        // 同一容器可能有多个服务节点都带电量：优先保留「已连接」那条。
        match batteries.get(&node.container) {
            Some(prev) if prev.connected && !connected => continue,
            _ => {
                let name = node.name.clone();
                batteries.insert(
                    node.container.clone(),
                    BatteryNode {
                        name,
                        percent,
                        connected,
                    },
                );
            }
        }
    }

    for (container, node) in batteries {
        let main = mains.get(&container);
        // 主节点说没连上就是没连上；没有主节点时用服务节点自己的状态。
        let connected = main.and_then(|m| m.connected).unwrap_or(node.connected);
        if !connected {
            continue;
        }
        let raw = main
            .map(|m| m.name.as_str())
            .filter(|n| !n.is_empty())
            .unwrap_or(node.name.as_str());
        let name = clean_name(raw);
        if name.is_empty() {
            continue;
        }
        if out.iter().any(|d| d.name.eq_ignore_ascii_case(&name)) {
            continue;
        }
        let kind = kind_for(&name, main.and_then(|m| m.class));
        out.push(DeviceState {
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
/// 枚举所有蓝牙设备节点（`--bt` 排错用）。
///
/// 用 `CM_Get_Device_ID_ListW` 按枚举器前缀过滤，只拿 `BTHENUM` / `BTHLE`
/// 下的设备。相比 `SetupDiGetClassDevsW(DIGCF_ALLCLASSES)`（会扫全机 300+ 个节点），
/// 这里只返回十几个，调用频率可以提到 5 秒一次。
///
/// 每个 ID 再用 `CM_Locate_DevNodeW` + `CM_Get_DevNode_PropertyW` 读属性，
/// 全程只用 cfgmgr32，不需要打开 HDEVINFO 集合。
pub fn scan() -> Vec<Node> {
    let mut nodes = Vec::new();
    for prefix in ["BTHENUM", "BTHLE", "BTHLEDEVICE"] {
        for instance in device_ids(prefix) {
            let Some(node) = read_node(&instance) else {
                continue;
            };
            nodes.push(node);
        }
    }
    nodes
}

/// 取某个枚举器下的全部设备实例 ID（只含当前在位且正常的）。
fn device_ids(prefix: &str) -> Vec<String> {
    let filter = wide(prefix);
    let flags = CM_GETIDLIST_FILTER_ENUMERATOR | CM_GETIDLIST_FILTER_PRESENT;

    let mut len = 0u32;
    unsafe {
        if CM_Get_Device_ID_List_SizeW(&mut len, filter.as_ptr(), flags) != CR_SUCCESS || len == 0 {
            return Vec::new();
        }
    }

    // 多串缓冲区：末尾双 NUL。预留余量，设备热插拔时列表可能变长。
    let mut buf = vec![0u16; len as usize + 64];
    unsafe {
        let cr = CM_Get_Device_ID_ListW(filter.as_ptr(), buf.as_mut_ptr(), buf.len() as u32, flags);
        if cr != CR_SUCCESS && cr != CR_BUFFER_SMALL {
            return Vec::new();
        }
    }

    let mut out = Vec::new();
    let mut i = 0usize;
    while i < buf.len() {
        if buf[i] == 0 {
            break;
        }
        let start = i;
        while i < buf.len() && buf[i] != 0 {
            i += 1;
        }
        out.push(String::from_utf16_lossy(&buf[start..i]));
        i += 1;
    }
    out
}

/// 读一个设备实例的全部属性。
fn read_node(instance: &str) -> Option<Node> {
    let id = wide(instance);
    let mut devinst = 0u32;
    unsafe {
        if CM_Locate_DevNodeW(&mut devinst, id.as_ptr(), CM_LOCATE_DEVNODE_NORMAL) != CR_SUCCESS {
            return None;
        }
    }

    let upper = instance.to_ascii_uppercase();
    let is_main = upper.starts_with("BTHENUM\\DEV_") || upper.starts_with("BTHLE\\DEV_");

    let (name, container, battery, connected, class, problem) = unsafe {
        (
            string_prop(devinst, &KEY_FRIENDLY_NAME)
                .or_else(|| string_prop(devinst, &KEY_DEVICE_DESC))
                .unwrap_or_default(),
            container_id(devinst).unwrap_or_else(|| instance.to_string()),
            byte_prop(devinst, &KEY_BT_BATTERY),
            bool_prop(devinst, &KEY_IS_CONNECTED),
            uint32_prop(devinst, &KEY_CLASS_OF_DEVICE),
            has_problem(devinst),
        )
    };

    Some(Node {
        container,
        instance: instance.to_string(),
        is_main,
        name,
        battery,
        connected,
        class,
        problem,
    })
}

/// 服务节点名会带后缀（`XXX Hands-Free AG`、`XXX Avrcp Transport`），去掉才认得出同一台设备。
fn clean_name(name: &str) -> String {
    let mut s = name.trim().to_string();
    const SUFFIXES: [&str; 7] = [
        " Hands-Free AG",
        " Hands-Free",
        " Avrcp Transport",
        " Stereo",
        " Audio Gateway",
        " LE",
        " (RFCOMM)",
    ];
    loop {
        let lower = s.to_lowercase();
        let mut trimmed = false;
        for suffix in SUFFIXES {
            if lower.ends_with(&suffix.to_lowercase()) && s.len() > suffix.len() {
                s.truncate(s.len() - suffix.len());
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

/// 名字优先、CoD 兜底的类别判断（轮询与 `--bt` 共用）。
///
/// PS / Xbox 手柄常把自己报成「外设-指针设备」，所以名字命中就不能再看 CoD。
pub fn kind_for(name: &str, class: Option<u32>) -> Kind {
    let kind = crate::names::kind_from_name(name).unwrap_or(Kind::Other);
    if kind == Kind::Other {
        class.map(kind_from_class).unwrap_or(Kind::Other)
    } else {
        kind
    }
}

/// Class of Device：bits 8..12 是大类，bits 2..7 是小类。
///
/// 小类的编码各家实现很乱（DualSense 报 `0x002508`，按规范像指针设备），
/// 所以只当兜底用，调用方应先用名字判断。
fn kind_from_class(class: u32) -> Kind {
    let major = (class >> 8) & 0x1F;
    let minor = (class >> 2) & 0x3F;
    match major {
        // 音频 / 视频：耳机、耳麦、音箱
        0x04 => Kind::Headset,
        // 外设：手柄（含 DualSense 这类报成 0x01/0x02 的）、键盘、鼠标
        0x05 => {
            let low = minor & 0x0F;
            if low == 0x01 || low == 0x02 {
                Kind::Gamepad
            } else {
                match minor >> 4 {
                    0x01 => Kind::Keyboard,
                    0x02 => Kind::Mouse,
                    _ => Kind::Other,
                }
            }
        }
        // 电脑：键盘 / 鼠标 / 手柄
        0x01 => match minor >> 4 {
            0x01 => Kind::Keyboard,
            0x02 => Kind::Mouse,
            0x04 => Kind::Gamepad,
            _ => Kind::Other,
        },
        _ => Kind::Other,
    }
}

/// 读任意设备属性，成功返回属性类型。
unsafe fn read_prop(devinst: u32, prop: &DEVPROPKEY, buf: &mut [u8]) -> Option<DEVPROPTYPE> {
    let mut ty: DEVPROPTYPE = 0;
    let mut need = buf.len() as u32;
    let cr = CM_Get_DevNode_PropertyW(devinst, prop, &mut ty, buf.as_mut_ptr(), &mut need, 0);
    if cr != CR_SUCCESS {
        None
    } else {
        Some(ty)
    }
}

unsafe fn string_prop(devinst: u32, prop: &DEVPROPKEY) -> Option<String> {
    let mut buf = [0u8; 512];
    let ty = read_prop(devinst, prop, &mut buf)?;
    if ty != DEVPROP_TYPE_STRING {
        return None;
    }
    let wide: Vec<u16> = buf
        .chunks_exact(2)
        .map(|c| u16::from_le_bytes([c[0], c[1]]))
        .take_while(|&c| c != 0)
        .collect();
    Some(String::from_utf16_lossy(&wide).trim().to_string())
}

unsafe fn byte_prop(devinst: u32, prop: &DEVPROPKEY) -> Option<u8> {
    let mut buf = [0u8; 8];
    let ty = read_prop(devinst, prop, &mut buf)?;
    if ty != DEVPROP_TYPE_BYTE {
        return None;
    }
    Some(buf[0])
}

unsafe fn bool_prop(devinst: u32, prop: &DEVPROPKEY) -> Option<bool> {
    let mut buf = [0u8; 8];
    let ty = read_prop(devinst, prop, &mut buf)?;
    if ty != DEVPROP_TYPE_BOOLEAN {
        return None;
    }
    Some(buf[0] != 0)
}

unsafe fn uint32_prop(devinst: u32, prop: &DEVPROPKEY) -> Option<u32> {
    let mut buf = [0u8; 8];
    let ty = read_prop(devinst, prop, &mut buf)?;
    if ty != DEVPROP_TYPE_UINT32 {
        return None;
    }
    Some(u32::from_le_bytes([buf[0], buf[1], buf[2], buf[3]]))
}

unsafe fn container_id(devinst: u32) -> Option<String> {
    let mut buf = [0u8; 24];
    let ty = read_prop(devinst, &KEY_CONTAINER_ID, &mut buf)?;
    if ty != DEVPROP_TYPE_GUID {
        return None;
    }
    let g: GUID = std::ptr::read_unaligned(buf.as_ptr() as *const GUID);
    Some(format!(
        "{:08X}-{:04X}-{:04X}-{:02X}{:02X}-{:02X}{:02X}{:02X}{:02X}{:02X}{:02X}",
        g.data1,
        g.data2,
        g.data3,
        g.data4[0],
        g.data4[1],
        g.data4[2],
        g.data4[3],
        g.data4[4],
        g.data4[5],
        g.data4[6],
        g.data4[7]
    ))
}
/// 设备节点有问题（驱动没起来 / 被禁用）时不读它的属性。
unsafe fn has_problem(devinst: u32) -> bool {
    let mut status: CM_DEVNODE_STATUS_FLAGS = 0;
    let mut problem: CM_PROB = 0;
    if CM_Get_DevNode_Status(&mut status, &mut problem, devinst, 0) != 0 {
        return false;
    }
    status & DN_HAS_PROBLEM != 0
}
