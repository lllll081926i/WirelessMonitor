//! HID 封装层：枚举集合 / 打开设备 / 收发报表。
//!
//! 完全照搬原 C++ 项目 `src/hid.cpp` 的做法：
//! 1. `SetupDiGetClassDevsW` + `HidD_GetHidGuid` 枚举全部 HID 接口；
//! 2. 每个接口打开一次零权限句柄，取 `HIDD_ATTRIBUTES` 与 `HIDP_CAPS`；
//! 3. 读写走 `ReadFile` / `WriteFile` + `FILE_FLAG_OVERLAPPED` 与超时；
//! 4. 特征报表走 `HidD_SetFeature` / `HidD_GetFeature`。

use std::ffi::c_void;

use windows_sys::Win32::Devices::DeviceAndDriverInstallation::{
    SetupDiDestroyDeviceInfoList, SetupDiEnumDeviceInterfaces, SetupDiGetClassDevsW,
    SetupDiGetDeviceInterfaceDetailW, DIGCF_DEVICEINTERFACE, DIGCF_PRESENT,
    SP_DEVICE_INTERFACE_DATA, SP_DEVICE_INTERFACE_DETAIL_DATA_W, HDEVINFO,
};
use windows_sys::Win32::Devices::HumanInterfaceDevice::{
    HidD_FreePreparsedData, HidD_GetAttributes, HidD_GetFeature, HidD_GetHidGuid,
    HidD_GetInputReport, HidD_GetPreparsedData, HidD_GetProductString, HidD_SetFeature,
    HidP_GetCaps, HidP_GetUsageValue, HidP_GetValueCaps, HIDD_ATTRIBUTES, HIDP_CAPS,
    HIDP_STATUS_SUCCESS, HIDP_VALUE_CAPS, HidP_Feature, HidP_Input, HIDP_REPORT_TYPE,
};
use windows_sys::Win32::Foundation::{
    CloseHandle, GetLastError, ERROR_IO_PENDING, GENERIC_READ, GENERIC_WRITE, HANDLE,
    INVALID_HANDLE_VALUE, WAIT_OBJECT_0,
};
use windows_sys::Win32::Storage::FileSystem::{
    CreateFileW, ReadFile, WriteFile, FILE_FLAG_OVERLAPPED, FILE_SHARE_READ, FILE_SHARE_WRITE,
    OPEN_EXISTING,
};
use windows_sys::Win32::System::IO::{GetOverlappedResult, OVERLAPPED};
use windows_sys::Win32::System::Threading::{CreateEventW, WaitForSingleObject};

/// 一个 HID 集合（同一个接收器通常暴露 5~8 个）。
#[derive(Clone, Debug)]
pub struct HidCollection {
    /// 设备接口路径（以 0 结尾的 UTF-16）。
    pub path: Vec<u16>,
    pub vid: u16,
    pub pid: u16,
    pub version: u16,
    pub usage_page: u16,
    pub usage: u16,
    pub in_len: u16,
    pub out_len: u16,
    pub feat_len: u16,
    /// 接口编号（从路径里的 `&mi_xx` 解析，取不到为 -1）。
    pub iface: i32,
}

impl HidCollection {
    pub fn path_string(&self) -> String {
        let end = self.path.iter().position(|&c| c == 0).unwrap_or(self.path.len());
        String::from_utf16_lossy(&self.path[..end])
    }

    /// 该集合是否有可能承载厂商自定义命令（自定义 usage page）。
    pub fn is_vendor(&self) -> bool {
        self.usage_page >= 0xFF00
    }
}

/// 枚举系统中所有 HID 集合。
///
/// 用 `CM_Get_Device_Interface_ListW`（cfgmgr32）拿设备接口列表，
/// 比 SetupAPI 的 `SetupDiGetClassDevsW` 轻很多 —— 后者会把整个设备树
/// 拉进来（实测会连 setupapi + 一堆 DEVPKEY 缓存一起常驻 4MB 以上）。
pub fn enumerate() -> Vec<HidCollection> {
    interface_paths().map_or_else(Vec::new, |paths| enumerate_paths(&paths))
}

pub fn interface_paths() -> Option<Vec<u16>> {
    use windows_sys::Win32::Devices::DeviceAndDriverInstallation::{
        CM_Get_Device_Interface_ListW, CM_Get_Device_Interface_List_SizeW,
        CM_GET_DEVICE_INTERFACE_LIST_PRESENT,
    };

    unsafe {
        let mut guid = std::mem::zeroed();
        HidD_GetHidGuid(&mut guid);

        let mut size = 0u32;
        if CM_Get_Device_Interface_List_SizeW(
            &mut size,
            &guid,
            std::ptr::null(),
            CM_GET_DEVICE_INTERFACE_LIST_PRESENT,
        ) != 0
            || size == 0
        {
            return None;
        }

        let mut buf = vec![0u16; size as usize];
        if CM_Get_Device_Interface_ListW(
            &guid,
            std::ptr::null(),
            buf.as_mut_ptr(),
            size,
            CM_GET_DEVICE_INTERFACE_LIST_PRESENT,
        ) != 0
        {
            return None;
        }
        Some(buf)
    }
}

pub fn enumerate_paths(paths: &[u16]) -> Vec<HidCollection> {
    paths
        .split_inclusive(|&unit| unit == 0)
        .take_while(|path| path.len() > 1 && path.last() == Some(&0))
        .filter_map(|path| unsafe { open_details(path) })
        .collect()
}

/// 零权限打开一个接口，读属性与 HID 能力后立即关闭。
unsafe fn open_details(path: &[u16]) -> Option<HidCollection> {
    let mut coll = HidCollection {
        path: path.to_vec(),
        vid: 0,
        pid: 0,
        version: 0,
        usage_page: 0,
        usage: 0,
        in_len: 0,
        out_len: 0,
        feat_len: 0,
        iface: parse_iface_path(path),
    };

    let h = CreateFileW(
        coll.path.as_ptr(),
        0,
        FILE_SHARE_READ | FILE_SHARE_WRITE,
        std::ptr::null(),
        OPEN_EXISTING,
        0,
        std::ptr::null_mut(),
    );
    if h == INVALID_HANDLE_VALUE {
        return None;
    }
    let mut attrs: HIDD_ATTRIBUTES = std::mem::zeroed();
    attrs.Size = std::mem::size_of::<HIDD_ATTRIBUTES>() as u32;
    if HidD_GetAttributes(h, &mut attrs) {
        coll.vid = attrs.VendorID;
        coll.pid = attrs.ProductID;
        coll.version = attrs.VersionNumber;
    }
    let mut pp: isize = 0;
    if HidD_GetPreparsedData(h, &mut pp) {
        let mut caps: HIDP_CAPS = std::mem::zeroed();
        // HidP_GetCaps 成功时返回 HIDP_STATUS_SUCCESS = 0x00110000，不是 0
        if HidP_GetCaps(pp, &mut caps) == HIDP_STATUS_SUCCESS {
            coll.usage = caps.Usage;
            coll.usage_page = caps.UsagePage;
            coll.in_len = caps.InputReportByteLength;
            coll.out_len = caps.OutputReportByteLength;
            coll.feat_len = caps.FeatureReportByteLength;
        }
        HidD_FreePreparsedData(pp);
    }
    CloseHandle(h);

    if coll.vid == 0 {
        return None;
    }
    Some(coll)
}

/// 从接口路径里解析接口号（`...&mi_01&col02\...`）。
fn parse_iface_path(path: &[u16]) -> i32 {
    let s: String = path
        .iter()
        .take_while(|&&c| c != 0)
        .map(|&c| c as u8 as char)
        .collect();
    let lower = s.to_ascii_lowercase();
    match lower.find("&mi_") {
        Some(i) => i32::from_str_radix(&lower[i + 4..].chars().take(2).collect::<String>(), 16)
            .unwrap_or(-1),
        None => -1,
    }
}

/// 旧的 SetupAPI 枚举（保留作对比 / 排错用，正常流程不再调用）。
#[allow(dead_code)]
pub fn enumerate_setupapi() -> Vec<HidCollection> {
    let mut out = Vec::new();
    unsafe {
        let mut guid = std::mem::zeroed();
        HidD_GetHidGuid(&mut guid);
        let set: HDEVINFO = SetupDiGetClassDevsW(
            &guid,
            std::ptr::null(),
            std::ptr::null_mut(),
            DIGCF_PRESENT | DIGCF_DEVICEINTERFACE,
        );
        if set == -1isize {
            return out;
        }

        let mut index = 0u32;
        loop {
            let mut ifd: SP_DEVICE_INTERFACE_DATA = std::mem::zeroed();
            ifd.cbSize = std::mem::size_of::<SP_DEVICE_INTERFACE_DATA>() as u32;
            if SetupDiEnumDeviceInterfaces(set, std::ptr::null(), &guid, index, &mut ifd) == 0 {
                break;
            }
            index += 1;

            let mut need = 0u32;
            SetupDiGetDeviceInterfaceDetailW(
                set,
                &ifd,
                std::ptr::null_mut(),
                0,
                &mut need,
                std::ptr::null_mut(),
            );
            if need == 0 {
                continue;
            }
            let mut raw = vec![0u8; need as usize];
            let detail = raw.as_mut_ptr() as *mut SP_DEVICE_INTERFACE_DETAIL_DATA_W;
            (*detail).cbSize = std::mem::size_of::<SP_DEVICE_INTERFACE_DETAIL_DATA_W>() as u32;
            if SetupDiGetDeviceInterfaceDetailW(
                set,
                &ifd,
                detail,
                need,
                std::ptr::null_mut(),
                std::ptr::null_mut(),
            ) == 0
            {
                continue;
            }

            // DevicePath 紧跟 cbSize（偏移 4），读到第一个 0 为止。
            let mut path: Vec<u16> = Vec::new();
            let base = raw.as_ptr().add(4) as *const u16;
            let mut i = 0usize;
            loop {
                let c = *base.add(i);
                if c == 0 {
                    break;
                }
                path.push(c);
                i += 1;
            }
            path.push(0);

            if let Some(coll) = open_details(&path) {
                out.push(coll);
            }
        }
        SetupDiDestroyDeviceInfoList(set);
    }
    out
}

/// 从 `...&mi_01&col02\...` 里解析出接口号。（旧 SetupAPI 路径专用）
#[allow(dead_code)]
fn parse_iface(raw: &[u8], len: u32) -> i32 {
    let p = raw.as_ptr() as *const u16;
    let mut s = String::new();
    let chars = (len as usize).saturating_sub(4) / 2;
    for i in 0..chars {
        let c = unsafe { *p.add(2 + i) };
        if c == 0 {
            break;
        }
        s.push(c as u8 as char);
    }
    let lower = s.to_ascii_lowercase();
    match lower.find("&mi_") {
        Some(i) => i32::from_str_radix(&lower[i + 4..].chars().take(2).collect::<String>(), 16)
            .unwrap_or(-1),
        None => -1,
    }
}

/// 一个已打开的 HID 设备。
///
/// # 为什么自带事件对象与缓冲
///
/// 每天要读几百帧：每帧都 `CreateEvent` → `Wait` → `CloseHandle` 会白白
/// 产生三次内核对象操作（句柄表抖动），而 `vec![0u8; N]` 也会每次都走分配器。
/// 两者叠加在内核调用密集的轮询路径上，是纯开销。
///
/// 现在事件对象在打开时建一次、关闭时销毁；读写缓冲复用同一块内存。
pub struct HidDev {
    handle: HANDLE,
    coll: HidCollection,
    overlapped: bool,
    /// 重叠 I/O 用的手动重置事件。`overlapped` 为真时必然非空。
    event: HANDLE,
    /// 读写复用缓冲（长度 = `max(in_len, out_len, feat_len)`）。
    buf: Vec<u8>,
}

impl HidDev {
    /// 读写方式打开（可用 ReadFile/WriteFile）。对应 C++ `HidDev::Open`。
    pub fn open(coll: &HidCollection) -> Option<Self> {
        let handle = unsafe {
            CreateFileW(
                coll.path.as_ptr(),
                GENERIC_READ | GENERIC_WRITE,
                FILE_SHARE_READ | FILE_SHARE_WRITE,
                std::ptr::null(),
                OPEN_EXISTING,
                FILE_FLAG_OVERLAPPED,
                std::ptr::null_mut(),
            )
        };
        if handle == INVALID_HANDLE_VALUE {
            return None;
        }
        let event = unsafe { CreateEventW(std::ptr::null(), 1, 0, std::ptr::null()) };
        if event.is_null() {
            unsafe { CloseHandle(handle) };
            return None;
        }
        Some(HidDev {
            handle,
            coll: coll.clone(),
            overlapped: true,
            event,
            buf: Vec::new(),
        })
    }

    /// 只打开特征报表通道（部分集合不允许同步读写）。对应 `OpenFeatureOnly`。
    pub fn open_feature_only(coll: &HidCollection) -> Option<Self> {
        let handle = unsafe {
            CreateFileW(
                coll.path.as_ptr(),
                0,
                FILE_SHARE_READ | FILE_SHARE_WRITE,
                std::ptr::null(),
                OPEN_EXISTING,
                0,
                std::ptr::null_mut(),
            )
        };
        if handle == INVALID_HANDLE_VALUE {
            return None;
        }
        Some(HidDev {
            handle,
            coll: coll.clone(),
            overlapped: false,
            event: std::ptr::null_mut(),
            buf: Vec::new(),
        })
    }

    pub fn coll(&self) -> &HidCollection {
        &self.coll
    }

    /// 懒分配并按需扩容的复用缓冲。
    ///
    /// 一次查询里读、写、Feature 长短不一，统一共用一块；
    /// 上次已够长就不再分配。
    fn scratch(&mut self, need: usize) -> &mut [u8] {
        if self.buf.len() < need {
            self.buf.resize(need, 0);
        } else {
            // 复用前必须清零：上一次读回的数据会污染本次解析
            self.buf[..need].fill(0);
        }
        &mut self.buf[..need]
    }

    /// 写一帧输出报表（缓冲补齐到 `OutputReportByteLength`）。
    pub fn write(&mut self, data: &[u8], timeout_ms: u32) -> bool {
        if !self.overlapped || self.coll.out_len == 0 || data.is_empty() {
            return false;
        }
        let need = self.coll.out_len as usize;
        let mut ov: OVERLAPPED = unsafe { std::mem::zeroed() };
        ov.hEvent = self.event;
        let handle = self.handle;
        let event = self.event;
        let buf = self.scratch(need);
        let n = need.min(data.len());
        buf[..n].copy_from_slice(&data[..n]);
        unsafe {
            let mut written = 0u32;
            let rc = WriteFile(
                handle,
                buf.as_ptr(),
                need as u32,
                std::ptr::null_mut(),
                &mut ov,
            );
            if rc == 0 && GetLastError() != ERROR_IO_PENDING {
                return false;
            }
            if WaitForSingleObject(event, timeout_ms) == WAIT_OBJECT_0 {
                GetOverlappedResult(handle, &ov, &mut written, 0) != 0
            } else {
                cancel_io(handle);
                GetOverlappedResult(handle, &ov, &mut written, 1) != 0
            }
        }
    }

    /// 阻塞读一帧输入报表。`timeout_ms == 0` 表示不等待。
    ///
    /// 返回值去掉开头的 0 字节（hidapi 语义），与原 C++ 的 `HidDev::Read` 一致。
    pub fn read(&mut self, timeout_ms: u32) -> Option<Vec<u8>> {
        if !self.overlapped || self.coll.in_len == 0 {
            return None;
        }
        let need = self.coll.in_len as usize;
        let mut ov: OVERLAPPED = unsafe { std::mem::zeroed() };
        ov.hEvent = self.event;
        let handle = self.handle;
        let event = self.event;
        let buf = self.scratch(need);
        unsafe {
            let mut got = 0u32;
            let rc = ReadFile(
                handle,
                buf.as_mut_ptr(),
                need as u32,
                std::ptr::null_mut(),
                &mut ov,
            );
            if rc == 0 && GetLastError() != ERROR_IO_PENDING {
                return None;
            }
            let ok = if timeout_ms > 0 && WaitForSingleObject(event, timeout_ms) == WAIT_OBJECT_0 {
                GetOverlappedResult(handle, &ov, &mut got, 0) != 0
            } else {
                cancel_io(handle);
                GetOverlappedResult(handle, &ov, &mut got, 1) != 0
            };
            if !ok || got == 0 {
                return None;
            }
            let skip = if buf[0] == 0 { 1 } else { 0 };
            Some(buf[skip..got as usize].to_vec())
        }
    }

    pub fn flush(&self) {
        use windows_sys::Win32::Devices::HumanInterfaceDevice::HidD_FlushQueue;
        unsafe {
            HidD_FlushQueue(self.handle);
        }
    }

    /// 下发特征报表（缓冲补齐到 `FeatureReportByteLength`）。
    pub fn set_feature(&mut self, data: &[u8]) -> bool {
        if self.coll.feat_len == 0 {
            return false;
        }
        let need = self.coll.feat_len as usize;
        let handle = self.handle;
        let buf = self.scratch(need);
        let n = need.min(data.len());
        buf[..n].copy_from_slice(&data[..n]);
        unsafe { HidD_SetFeature(handle, buf.as_ptr() as *const c_void, need as u32) }
    }

    /// 读特征报表（`report_id` 写入缓冲首字节，语义与 hidapi 一致）。
    pub fn get_feature(&mut self, report_id: u8, length: u16) -> Option<Vec<u8>> {
        let len = if length == 0 { self.coll.feat_len } else { length };
        if len == 0 {
            return None;
        }
        let need = len as usize;
        let handle = self.handle;
        let buf = self.scratch(need);
        buf[0] = report_id;
        let ok = unsafe { HidD_GetFeature(handle, buf.as_mut_ptr() as *mut c_void, need as u32) };
        if ok {
            Some(buf.to_vec())
        } else {
            None
        }
    }
}

impl Drop for HidDev {
    fn drop(&mut self) {
        unsafe {
            CloseHandle(self.handle);
            if !self.event.is_null() {
                CloseHandle(self.event);
            }
        }
    }
}

unsafe fn cancel_io(handle: HANDLE) {
    use windows_sys::Win32::System::IO::CancelIo;
    CancelIo(handle);
}

/// 读设备的产品名（会临时开一次句柄）。对应 C++ `HidProduct`。
pub fn product_string(coll: &HidCollection) -> String {
    unsafe {
        let h = CreateFileW(
            coll.path.as_ptr(),
            0,
            FILE_SHARE_READ | FILE_SHARE_WRITE,
            std::ptr::null(),
            OPEN_EXISTING,
            0,
            std::ptr::null_mut(),
        );
        if h == INVALID_HANDLE_VALUE {
            return String::new();
        }
        let mut name = [0u16; 128];
        let ok = HidD_GetProductString(
            h,
            name.as_mut_ptr() as *mut c_void,
            (name.len() * 2 - 2) as u32,
        );
        CloseHandle(h);
        if !ok {
            return String::new();
        }
        let end = name.iter().position(|&c| c == 0).unwrap_or(name.len());
        String::from_utf16_lossy(&name[..end]).trim().to_string()
    }
}

/// 十六进制路径摘要，用于稳定标识。
pub fn hex4(v: u16) -> String {
    format!("{:04X}", v)
}

// ---------------------------------------------------------------------------
// HID 标准电量字段（通用兜底）
// ---------------------------------------------------------------------------

/// HID 规范里表示「电量」的几个标准 usage：
///
/// * `0x06:0x20` —— Generic Device Controls / Battery Strength（占满电量的百分比）
/// * `0x85:0x65` —— Battery System / Absolute State Of Charge
/// * `0x85:0x66` —— Battery System / Remaining Capacity
///
/// 这三处是各操作系统（Windows 的 hidclass、Linux 的 hid-input）都认的标准位置，
/// 不依赖任何厂商私有协议。
fn is_battery_usage(page: u16, usage: u16) -> bool {
    (page == 0x06 && usage == 0x20) || (page == 0x85 && usage == 0x65) || (page == 0x85 && usage == 0x66)
}

impl HidDev {
    /// 在一种报表类型里找标准电量字段并读一次。
    ///
    /// 值按 `LogicalMin..LogicalMax` 归一化到 0..100：
    /// 大多数设备声明 0..100，也见过声明 0..255 却直接给百分比的产品（苹果）。
    fn read_standard_battery(&self, report_type: HIDP_REPORT_TYPE, apple_quirk: bool) -> Option<u8> {
        unsafe {
            let mut pp: windows_sys::Win32::Devices::HumanInterfaceDevice::PHIDP_PREPARSED_DATA = 0;
            if !HidD_GetPreparsedData(self.handle, &mut pp) {
                return None;
            }
            let result = (|| {
                let mut caps: HIDP_CAPS = std::mem::zeroed();
                if HidP_GetCaps(pp, &mut caps) != HIDP_STATUS_SUCCESS {
                    return None;
                }
                let (count, report_len) = if report_type == HidP_Feature {
                    (caps.NumberFeatureValueCaps, caps.FeatureReportByteLength)
                } else {
                    (caps.NumberInputValueCaps, caps.InputReportByteLength)
                };
                if count == 0 || report_len == 0 {
                    return None;
                }

                let mut value_caps = vec![HIDP_VALUE_CAPS::default(); count as usize];
                let mut len = count;
                if HidP_GetValueCaps(report_type, value_caps.as_mut_ptr(), &mut len, pp)
                    != HIDP_STATUS_SUCCESS
                {
                    return None;
                }

                for v in value_caps.iter().take(len as usize) {
                    let (usage_min, usage_max) = if v.IsRange {
                        let r = &v.Anonymous.Range;
                        (r.UsageMin, r.UsageMax)
                    } else {
                        let u = v.Anonymous.NotRange.Usage;
                        (u, u)
                    };
                    for usage in usage_min..=usage_max {
                        if !is_battery_usage(v.UsagePage, usage) {
                            continue;
                        }
                        let mut buf = vec![0u8; report_len as usize];
                        buf[0] = v.ReportID;
                        let got = if report_type == HidP_Feature {
                            HidD_GetFeature(self.handle, buf.as_mut_ptr() as *mut c_void, report_len as u32)
                        } else {
                            HidD_GetInputReport(self.handle, buf.as_mut_ptr() as *mut c_void, report_len as u32)
                        };
                        if !got {
                            continue;
                        }
                        let mut raw: u32 = 0;
                        if HidP_GetUsageValue(
                            report_type,
                            v.UsagePage,
                            v.LinkCollection,
                            usage,
                            &mut raw,
                            pp,
                            buf.as_ptr(),
                            report_len as u32,
                        ) != HIDP_STATUS_SUCCESS
                        {
                            continue;
                        }
                        let value = raw as i32;
                        let pct = if apple_quirk && value <= 100 {
                            value
                        } else if v.LogicalMax > v.LogicalMin {
                            (value - v.LogicalMin) * 100 / (v.LogicalMax - v.LogicalMin)
                        } else if value <= 100 {
                            value
                        } else {
                            continue;
                        };
                        return Some(pct.clamp(0, 100) as u8);
                    }
                }
                None
            })();
            HidD_FreePreparsedData(pp);
            result
        }
    }
}

/// 用 HID 标准电量字段读一次百分比（通用兜底，不认厂商协议）。
///
/// 先试特征报表（零权限句柄即可，绝大多数设备走这条），
/// 再试用读句柄读输入报表（部分设备只在输入报表里推电量）。
pub fn standard_battery(coll: &HidCollection) -> Option<u8> {
    let apple_quirk = coll.vid == 0x05AC;
    if let Some(dev) = HidDev::open_feature_only(coll) {
        if let Some(pct) = dev.read_standard_battery(HidP_Feature, apple_quirk) {
            return Some(pct);
        }
    }
    if let Some(dev) = HidDev::open(coll) {
        if let Some(pct) = dev.read_standard_battery(HidP_Input, apple_quirk) {
            return Some(pct);
        }
    }
    None
}
