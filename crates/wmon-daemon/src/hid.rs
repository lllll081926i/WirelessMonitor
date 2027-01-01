//! HID 封装层 + 统一事务运行器（原 `hid.rs` + `probe.rs` 合并瘦身）。

use std::time::{Duration, Instant};

use windows_sys::Win32::Devices::DeviceAndDriverInstallation::{
    CM_Get_Device_Interface_ListW, CM_Get_Device_Interface_List_SizeW,
    CM_GET_DEVICE_INTERFACE_LIST_PRESENT,
};
use windows_sys::Win32::Devices::HumanInterfaceDevice::{
    HidD_FreePreparsedData, HidD_GetAttributes, HidD_GetFeature, HidD_GetHidGuid,
    HidD_GetInputReport, HidD_GetPreparsedData, HidD_GetProductString, HidD_SetFeature,
    HidP_Feature, HidP_GetCaps, HidP_GetUsageValue, HidP_GetValueCaps, HidP_Input,
    HIDD_ATTRIBUTES, HIDP_CAPS, HIDP_REPORT_TYPE, HIDP_STATUS_SUCCESS, HIDP_VALUE_CAPS,
    PHIDP_PREPARSED_DATA,
};
use windows_sys::Win32::Foundation::{
    CloseHandle, GetLastError, ERROR_IO_PENDING, GENERIC_READ, GENERIC_WRITE, HANDLE,
    INVALID_HANDLE_VALUE, WAIT_OBJECT_0,
};
use windows_sys::Win32::Storage::FileSystem::{
    CreateFileW, ReadFile, WriteFile, FILE_FLAG_OVERLAPPED, FILE_SHARE_READ, FILE_SHARE_WRITE,
    OPEN_EXISTING,
};
use windows_sys::Win32::System::IO::{CancelIo, GetOverlappedResult, OVERLAPPED};
use windows_sys::Win32::System::Threading::{CreateEventW, WaitForSingleObject};

use wmon_core::Reading;

#[derive(Clone, Debug)]
pub struct HidCollection {
    pub path: Vec<u16>,
    pub vid: u16,
    pub pid: u16,
    pub iface: Option<u8>,
    pub usage_page: u16,
    pub usage: u16,
    pub in_len: u16,
    pub out_len: u16,
    pub feat_len: u16,
}

impl HidCollection {
    pub fn is_vendor(&self) -> bool {
        self.usage_page >= 0xFF00
    }
}

fn parse_iface_from_path(path: &[u16]) -> Option<u8> {
    let s = String::from_utf16_lossy(path).to_ascii_lowercase();
    let idx = s.find("&mi_")?;
    let hex = s.get(idx + 4..idx + 6)?;
    u8::from_str_radix(hex, 16).ok()
}

pub fn interface_paths() -> Option<Vec<u16>> {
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
        .split_inclusive(|&u| u == 0)
        .take_while(|p| p.len() > 1 && p.last() == Some(&0))
        .filter_map(|p| unsafe { open_details(p) })
        .collect()
}

unsafe fn open_details(path: &[u16]) -> Option<HidCollection> {
    let h = CreateFileW(
        path.as_ptr(),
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
    let mut coll = HidCollection {
        path: path.to_vec(),
        vid: 0,
        pid: 0,
        iface: parse_iface_from_path(path),
        usage_page: 0,
        usage: 0,
        in_len: 0,
        out_len: 0,
        feat_len: 0,
    };
    if HidD_GetAttributes(h, &mut attrs) {
        coll.vid = attrs.VendorID;
        coll.pid = attrs.ProductID;
    }
    let mut pp: PHIDP_PREPARSED_DATA = 0;
    if HidD_GetPreparsedData(h, &mut pp) {
        let mut caps: HIDP_CAPS = std::mem::zeroed();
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
    (coll.vid != 0).then_some(coll)
}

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
        let ok = HidD_GetProductString(h, name.as_mut_ptr().cast(), (name.len() * 2 - 2) as u32);
        CloseHandle(h);
        if !ok {
            return String::new();
        }
        let end = name.iter().position(|&c| c == 0).unwrap_or(name.len());
        String::from_utf16_lossy(&name[..end]).trim().to_string()
    }
}

pub struct HidDev<'a> {
    handle: HANDLE,
    coll: &'a HidCollection,
    overlapped: bool,
    event: HANDLE,
    buf: Vec<u8>,
}

impl<'a> HidDev<'a> {
    pub fn open(coll: &'a HidCollection) -> Option<Self> {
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
        Some(Self {
            handle,
            coll,
            overlapped: true,
            event,
            buf: Vec::new(),
        })
    }

    pub fn open_read_only(coll: &'a HidCollection) -> Option<Self> {
        let handle = unsafe {
            CreateFileW(
                coll.path.as_ptr(),
                GENERIC_READ,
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
        Some(Self {
            handle,
            coll,
            overlapped: true,
            event,
            buf: Vec::new(),
        })
    }

    pub fn open_feature_only(coll: &'a HidCollection) -> Option<Self> {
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
        Some(Self {
            handle,
            coll,
            overlapped: false,
            event: std::ptr::null_mut(),
            buf: Vec::new(),
        })
    }

    fn scratch(&mut self, need: usize) -> &mut [u8] {
        if self.buf.len() < need {
            self.buf.resize(need, 0);
        } else {
            self.buf[..need].fill(0);
        }
        &mut self.buf[..need]
    }

    pub fn write(&mut self, data: &[u8], timeout_ms: u32) -> bool {
        if !self.overlapped || self.coll.out_len == 0 || data.is_empty() {
            return false;
        }
        let need = self.coll.out_len as usize;
        let mut ov: OVERLAPPED = unsafe { std::mem::zeroed() };
        ov.hEvent = self.event;
        let (handle, event) = (self.handle, self.event);
        let buf = self.scratch(need);
        let n = need.min(data.len());
        buf[..n].copy_from_slice(&data[..n]);
        unsafe {
            let mut written = 0u32;
            let rc = WriteFile(handle, buf.as_ptr(), need as u32, std::ptr::null_mut(), &mut ov);
            if rc == 0 && GetLastError() != ERROR_IO_PENDING {
                return false;
            }
            if WaitForSingleObject(event, timeout_ms) == WAIT_OBJECT_0 {
                GetOverlappedResult(handle, &ov, &mut written, 0) != 0
            } else {
                CancelIo(handle);
                GetOverlappedResult(handle, &ov, &mut written, 1) != 0
            }
        }
    }

    pub fn flush(&mut self) {
        for _ in 0..16 {
            if self.read_raw(0).is_none() {
                break;
            }
        }
    }

    pub fn read_raw(&mut self, timeout_ms: u32) -> Option<Vec<u8>> {
        if !self.overlapped || self.coll.in_len == 0 {
            return None;
        }
        let need = self.coll.in_len as usize;
        let mut ov: OVERLAPPED = unsafe { std::mem::zeroed() };
        ov.hEvent = self.event;
        let (handle, event) = (self.handle, self.event);
        let buf = self.scratch(need);
        unsafe {
            let mut got = 0u32;
            let rc = ReadFile(handle, buf.as_mut_ptr(), need as u32, std::ptr::null_mut(), &mut ov);
            if rc == 0 && GetLastError() != ERROR_IO_PENDING {
                return None;
            }
            let ok = if timeout_ms > 0 && WaitForSingleObject(event, timeout_ms) == WAIT_OBJECT_0 {
                GetOverlappedResult(handle, &ov, &mut got, 0) != 0
            } else {
                CancelIo(handle);
                GetOverlappedResult(handle, &ov, &mut got, 1) != 0
            };
            if !ok || got == 0 {
                return None;
            }
            Some(buf[..got as usize].to_vec())
        }
    }

    pub fn read(&mut self, timeout_ms: u32) -> Option<Vec<u8>> {
        let mut raw = self.read_raw(timeout_ms)?;
        if raw.first() == Some(&0) {
            raw.remove(0);
        }
        Some(raw)
    }

    pub fn set_feature(&mut self, data: &[u8]) -> bool {
        if self.coll.feat_len == 0 {
            return false;
        }
        let need = self.coll.feat_len as usize;
        let handle = self.handle;
        let buf = self.scratch(need);
        let n = need.min(data.len());
        buf[..n].copy_from_slice(&data[..n]);
        unsafe { HidD_SetFeature(handle, buf.as_ptr().cast(), need as u32) }
    }

    pub fn get_feature(&mut self, report_id: u8) -> Option<Vec<u8>> {
        if self.coll.feat_len == 0 {
            return None;
        }
        let need = self.coll.feat_len as usize;
        let handle = self.handle;
        let buf = self.scratch(need);
        buf[0] = report_id;
        unsafe { HidD_GetFeature(handle, buf.as_mut_ptr().cast(), need as u32) }
            .then(|| buf.to_vec())
    }
}

impl Drop for HidDev<'_> {
    fn drop(&mut self) {
        unsafe {
            CloseHandle(self.handle);
            if !self.event.is_null() {
                CloseHandle(self.event);
            }
        }
    }
}

// ---------------------------------------------------------------------------
// 统一 HID 事务执行器
// ---------------------------------------------------------------------------

#[derive(Clone, PartialEq, Eq, Debug)]
pub enum Reply {
    Data(Reading),
    Asleep,
    Foreign,
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum TxKind {
    OutputIntr,
    FeatureThenInput,
    Feature,
}

pub enum Outcome {
    Data(Reading),
    Asleep,
    Silence,
    Unavailable,
}

#[allow(clippy::too_many_arguments)]
pub fn transact(
    tx_coll: &HidCollection,
    rx_coll: Option<&HidCollection>,
    tx_kind: TxKind,
    feature_rid: u8,
    timeout_ms: u64,
    rounds: u32,
    payload: &[u8],
    parse: impl Fn(&[u8]) -> Reply,
) -> Outcome {
    let mut tx = match match tx_kind {
        TxKind::Feature | TxKind::FeatureThenInput => HidDev::open_feature_only(tx_coll),
        TxKind::OutputIntr => HidDev::open(tx_coll),
    } {
        Some(d) => d,
        None => return Outcome::Unavailable,
    };

    let mut rx = if tx_kind == TxKind::FeatureThenInput {
        match HidDev::open(rx_coll.unwrap_or(tx_coll)) {
            Some(d) => Some(d),
            None => return Outcome::Unavailable,
        }
    } else {
        None
    };

    for round in 0..rounds.max(1) {
        // 发包前清掉积压噪声帧
        let reader = rx.as_mut().unwrap_or(&mut tx);
        for _ in 0..8 {
            if reader.read(0).is_none() {
                break;
            }
        }

        let sent = match tx_kind {
            TxKind::Feature | TxKind::FeatureThenInput => tx.set_feature(payload),
            TxKind::OutputIntr => tx.write(payload, 200),
        };
        if !sent {
            if round + 1 < rounds.max(1) {
                std::thread::sleep(Duration::from_millis(20));
                continue;
            }
            return Outcome::Unavailable;
        }

        let deadline = Instant::now() + Duration::from_millis(timeout_ms);
        while Instant::now() < deadline {
            let ms = deadline.saturating_duration_since(Instant::now()).as_millis().max(1) as u32;
            let raw = match tx_kind {
                TxKind::Feature => tx.get_feature(feature_rid),
                TxKind::OutputIntr | TxKind::FeatureThenInput => {
                    rx.as_mut().unwrap_or(&mut tx).read(ms)
                }
            };
            let Some(raw) = raw else { break };
            match parse(&raw) {
                Reply::Data(r) => return Outcome::Data(r),
                Reply::Asleep => return Outcome::Asleep,
                Reply::Foreign if tx_kind == TxKind::Feature => {
                    // Feature 报告可能一直返回同一旧帧，避免在超时前忙等。
                    std::thread::sleep(Duration::from_millis(10));
                }
                Reply::Foreign => {}
            }
        }
    }

    Outcome::Silence
}

// ---------------------------------------------------------------------------
// 标准 HID 电量字段（0x06:0x20 / 0x85:0x65 / 0x85:0x66）
// ---------------------------------------------------------------------------

fn is_battery_usage(page: u16, usage: u16) -> bool {
    (page == 0x06 && usage == 0x20)
        || (page == 0x85 && (usage == 0x65 || usage == 0x66))
}

unsafe fn read_battery_in_pp(
    handle: HANDLE,
    pp: PHIDP_PREPARSED_DATA,
    caps: &HIDP_CAPS,
    report_type: HIDP_REPORT_TYPE,
    apple_quirk: bool,
) -> (Option<u8>, bool) {
    let (count, report_len) = if report_type == HidP_Feature {
        (caps.NumberFeatureValueCaps, caps.FeatureReportByteLength)
    } else {
        (caps.NumberInputValueCaps, caps.InputReportByteLength)
    };
    if count == 0 || report_len == 0 {
        return (None, false);
    }
    let mut value_caps = vec![HIDP_VALUE_CAPS::default(); count as usize];
    let mut len = count;
    if HidP_GetValueCaps(report_type, value_caps.as_mut_ptr(), &mut len, pp) != HIDP_STATUS_SUCCESS {
        return (None, false);
    }
    let mut saw_usage = false;
    let mut buf = vec![0u8; report_len as usize];
    for v in value_caps.iter().take(len as usize) {
        let (u_min, u_max) = if v.IsRange {
            (v.Anonymous.Range.UsageMin, v.Anonymous.Range.UsageMax)
        } else {
            let u = v.Anonymous.NotRange.Usage;
            (u, u)
        };
        for usage in u_min..=u_max {
            if !is_battery_usage(v.UsagePage, usage) {
                continue;
            }
            saw_usage = true;
            buf.fill(0);
            buf[0] = v.ReportID;
            let got = if report_type == HidP_Feature {
                HidD_GetFeature(handle, buf.as_mut_ptr().cast(), report_len as u32)
            } else {
                HidD_GetInputReport(handle, buf.as_mut_ptr().cast(), report_len as u32)
            };
            if !got {
                continue;
            }
            let mut raw = 0u32;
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
            let val = raw as i32;
            let pct = if apple_quirk && val <= 100 {
                val
            } else if v.LogicalMax > v.LogicalMin {
                (val - v.LogicalMin) * 100 / (v.LogicalMax - v.LogicalMin)
            } else if val <= 100 {
                val
            } else {
                continue;
            };
            return (Some(pct.clamp(0, 100) as u8), true);
        }
    }
    (None, saw_usage)
}

pub fn standard_battery(coll: &HidCollection) -> Option<u8> {
    if coll.feat_len == 0 && coll.in_len == 0 {
        return None;
    }
    let apple = coll.vid == 0x05AC;
    let dev = HidDev::open_feature_only(coll)?;
    unsafe {
        let mut pp: PHIDP_PREPARSED_DATA = 0;
        if !HidD_GetPreparsedData(dev.handle, &mut pp) {
            return None;
        }
        let result = (|| {
            let mut caps: HIDP_CAPS = std::mem::zeroed();
            if HidP_GetCaps(pp, &mut caps) != HIDP_STATUS_SUCCESS {
                return None;
            }
            if coll.feat_len > 0 {
                if let (Some(p), _) = read_battery_in_pp(dev.handle, pp, &caps, HidP_Feature, apple) {
                    return Some(p);
                }
            }
            if coll.in_len > 0 {
                let (p, saw) = read_battery_in_pp(dev.handle, pp, &caps, HidP_Input, apple);
                if p.is_some() {
                    return p;
                }
                if saw {
                    let h = CreateFileW(
                        coll.path.as_ptr(),
                        GENERIC_READ,
                        FILE_SHARE_READ | FILE_SHARE_WRITE,
                        std::ptr::null(),
                        OPEN_EXISTING,
                        0,
                        std::ptr::null_mut(),
                    );
                    if h != INVALID_HANDLE_VALUE {
                        let (p, _) = read_battery_in_pp(h, pp, &caps, HidP_Input, apple);
                        CloseHandle(h);
                        return p;
                    }
                }
            }
            None
        })();
        HidD_FreePreparsedData(pp);
        result
    }
}
