//! 系统层封装：开机自启、任务栏深浅色（修正为 `SystemUsesLightTheme` 优先）、
//! 笔记本电源状态检测、进程内存采样、RawInput 唤醒监听。

use windows_sys::Win32::Foundation::{ERROR_SUCCESS, HWND, LPARAM};
use windows_sys::Win32::System::Power::{GetSystemPowerStatus, SYSTEM_POWER_STATUS};
use windows_sys::Win32::System::ProcessStatus::{K32GetProcessMemoryInfo, PROCESS_MEMORY_COUNTERS};
use windows_sys::Win32::System::Registry::{
    RegCloseKey, RegDeleteValueW, RegGetValueW, RegOpenKeyExW, RegSetValueExW, HKEY,
    HKEY_CURRENT_USER, KEY_SET_VALUE, REG_SZ, RRF_RT_REG_DWORD, RRF_RT_REG_SZ,
};
use windows_sys::Win32::System::Threading::GetCurrentProcess;
use windows_sys::Win32::UI::Input::{
    GetRawInputData, RegisterRawInputDevices, HRAWINPUT, RAWINPUT, RAWINPUTDEVICE, RAWINPUTHEADER,
    RAWKEYBOARD, RAWMOUSE, RIDEV_INPUTSINK, RIDEV_REMOVE, RID_INPUT, RIM_TYPEKEYBOARD,
    RIM_TYPEMOUSE,
};
use windows_sys::Win32::UI::WindowsAndMessaging::{
    RI_MOUSE_LEFT_BUTTON_DOWN, RI_MOUSE_RIGHT_BUTTON_DOWN,
};

use wmon_core::ThemeMode;

const RUN_KEY: &str = "Software\\Microsoft\\Windows\\CurrentVersion\\Run";
const RUN_VALUE: &str = "WirelessMonitor";

pub const WAKE_MOUSE: u8 = 1;
pub const WAKE_KEYBOARD: u8 = 2;

pub fn wide(s: &str) -> Vec<u16> {
    use std::os::windows::ffi::OsStrExt;
    std::ffi::OsStr::new(s)
        .encode_wide()
        .chain(std::iter::once(0))
        .collect()
}

fn exe_path() -> String {
    std::env::current_exe()
        .map(|p| p.to_string_lossy().to_string())
        .unwrap_or_default()
}

pub fn autostart_enabled() -> bool {
    let sub = wide(RUN_KEY);
    let value = wide(RUN_VALUE);
    let mut size = 0u32;
    let rc = unsafe {
        RegGetValueW(
            HKEY_CURRENT_USER,
            sub.as_ptr(),
            value.as_ptr(),
            RRF_RT_REG_SZ,
            std::ptr::null_mut(),
            std::ptr::null_mut(),
            &mut size,
        )
    };
    if rc != ERROR_SUCCESS || size < 2 {
        return false;
    }
    let mut buf = vec![0u16; (size as usize) / 2 + 1];
    let rc = unsafe {
        RegGetValueW(
            HKEY_CURRENT_USER,
            sub.as_ptr(),
            value.as_ptr(),
            RRF_RT_REG_SZ,
            std::ptr::null_mut(),
            buf.as_mut_ptr().cast(),
            &mut size,
        )
    };
    if rc != ERROR_SUCCESS {
        return false;
    }
    let end = buf.iter().position(|&c| c == 0).unwrap_or(buf.len());
    let current = String::from_utf16_lossy(&buf[..end]);
    current.eq_ignore_ascii_case(&format!("\"{}\"", exe_path()))
}

pub fn set_autostart(on: bool) {
    unsafe {
        let mut key: HKEY = std::ptr::null_mut();
        let sub = wide(RUN_KEY);
        if RegOpenKeyExW(HKEY_CURRENT_USER, sub.as_ptr(), 0, KEY_SET_VALUE, &mut key) != ERROR_SUCCESS
        {
            return;
        }
        let name = wide(RUN_VALUE);
        if on {
            let value = wide(&format!("\"{}\"", exe_path()));
            RegSetValueExW(
                key,
                name.as_ptr(),
                0,
                REG_SZ,
                value.as_ptr() as *const u8,
                (value.len() * 2) as u32,
            );
        } else {
            RegDeleteValueW(key, name.as_ptr());
        }
        RegCloseKey(key);
    }
}

/// 读取 Windows 任务栏是否为浅色。
///
/// **关键修正**：任务栏配色由 `SystemUsesLightTheme` 决定，而不是 `AppsUseLightTheme`！
/// 旧版顺序反了，导致「深色任务栏 + 浅色应用」下挂件误用深色文字与暗绿。
pub fn system_light_taskbar() -> bool {
    const SUBKEY: &[u16] = &[
        b'S' as u16, b'o' as u16, b'f' as u16, b't' as u16, b'w' as u16, b'a' as u16, b'r' as u16,
        b'e' as u16, b'\\' as u16, b'M' as u16, b'i' as u16, b'c' as u16, b'r' as u16, b'o' as u16,
        b's' as u16, b'o' as u16, b'f' as u16, b't' as u16, b'\\' as u16, b'W' as u16, b'i' as u16,
        b'n' as u16, b'd' as u16, b'o' as u16, b'w' as u16, b's' as u16, b'\\' as u16, b'C' as u16,
        b'u' as u16, b'r' as u16, b'r' as u16, b'e' as u16, b'n' as u16, b't' as u16, b'V' as u16,
        b'e' as u16, b'r' as u16, b's' as u16, b'i' as u16, b'o' as u16, b'n' as u16, b'\\' as u16,
        b'T' as u16, b'h' as u16, b'e' as u16, b'm' as u16, b'e' as u16, b's' as u16, b'\\' as u16,
        b'P' as u16, b'e' as u16, b'r' as u16, b's' as u16, b'o' as u16, b'n' as u16, b'a' as u16,
        b'l' as u16, b'i' as u16, b'z' as u16, b'e' as u16, 0,
    ];
    const SYSTEM: &[u16] = &[
        b'S' as u16, b'y' as u16, b's' as u16, b't' as u16, b'e' as u16, b'm' as u16, b'U' as u16,
        b's' as u16, b'e' as u16, b's' as u16, b'L' as u16, b'i' as u16, b'g' as u16, b'h' as u16,
        b't' as u16, b'T' as u16, b'h' as u16, b'e' as u16, b'm' as u16, b'e' as u16, 0,
    ];
    const APPS: &[u16] = &[
        b'A' as u16, b'p' as u16, b'p' as u16, b's' as u16, b'U' as u16, b's' as u16, b'e' as u16,
        b'L' as u16, b'i' as u16, b'g' as u16, b'h' as u16, b't' as u16, b'T' as u16, b'h' as u16,
        b'e' as u16, b'm' as u16, b'e' as u16, 0,
    ];
    if let Some(v) = read_dword_w(SUBKEY, SYSTEM) {
        return v != 0;
    }
    read_dword_w(SUBKEY, APPS).map(|v| v != 0).unwrap_or(false)
}

pub fn effective_light(mode: ThemeMode) -> bool {
    match mode {
        ThemeMode::Auto => system_light_taskbar(),
        ThemeMode::Light => true,
        ThemeMode::Dark => false,
    }
}

fn read_dword_w(sub: &[u16], value: &[u16]) -> Option<u32> {
    let mut data = 0u32;
    let mut size = std::mem::size_of::<u32>() as u32;
    let rc = unsafe {
        RegGetValueW(
            HKEY_CURRENT_USER,
            sub.as_ptr(),
            value.as_ptr(),
            RRF_RT_REG_DWORD,
            std::ptr::null_mut(),
            (&mut data as *mut u32).cast(),
            &mut size,
        )
    };
    (rc == ERROR_SUCCESS).then_some(data)
}

/// 当前主机是否正在使用电池供电（仅笔记本离电时返回 true）。
pub fn on_battery_power() -> bool {
    let mut st: SYSTEM_POWER_STATUS = unsafe { std::mem::zeroed() };
    if unsafe { GetSystemPowerStatus(&mut st) } == 0 {
        return false;
    }
    // ACLineStatus == 0 表示断开了交流电源，且 BatteryFlag != 128（有电池）
    st.ACLineStatus == 0 && (st.BatteryFlag & 128) == 0
}

/// 当前守护进程的私有内存占用（KB，与任务管理器口径一致）。
pub fn current_memory_kb() -> u32 {
    unsafe {
        let mut pmc: PROCESS_MEMORY_COUNTERS = std::mem::zeroed();
        pmc.cb = std::mem::size_of::<PROCESS_MEMORY_COUNTERS>() as u32;
        if K32GetProcessMemoryInfo(GetCurrentProcess(), &mut pmc, pmc.cb) != 0 {
            let bytes = if pmc.PagefileUsage > 0 {
                pmc.PagefileUsage
            } else {
                pmc.WorkingSetSize
            };
            (bytes / 1024) as u32
        } else {
            0
        }
    }
}

/// 动态注册/注销 RawInput 监听（只在有设备处于休眠待唤醒时开启，平时零开销）。
pub fn update_wake_watch(hwnd: HWND, mut registered: u8, wanted: u8) -> u8 {
    for (kind, usage) in [(WAKE_MOUSE, 0x02u16), (WAKE_KEYBOARD, 0x06u16)] {
        if (registered ^ wanted) & kind == 0 {
            continue;
        }
        let enabled = wanted & kind != 0;
        let device = RAWINPUTDEVICE {
            usUsagePage: 0x01,
            usUsage: usage,
            dwFlags: if enabled { RIDEV_INPUTSINK } else { RIDEV_REMOVE },
            hwndTarget: if enabled { hwnd } else { std::ptr::null_mut() },
        };
        if unsafe { RegisterRawInputDevices(&device, 1, std::mem::size_of::<RAWINPUTDEVICE>() as u32) } != 0 {
            registered ^= kind;
        }
    }
    registered
}

pub fn on_raw_input(lp: LPARAM, wanted: u8) -> u8 {
    unsafe {
        let mut raw: RAWINPUT = std::mem::zeroed();
        let mut size = std::mem::size_of::<RAWINPUT>() as u32;
        let header_size = std::mem::size_of::<RAWINPUTHEADER>() as u32;
        let got = GetRawInputData(
            lp as HRAWINPUT,
            RID_INPUT,
            (&mut raw as *mut RAWINPUT).cast(),
            &mut size,
            header_size,
        );
        if got == u32::MAX || got < header_size {
            return 0;
        }
        match raw.header.dwType {
            RIM_TYPEMOUSE
                if wanted & WAKE_MOUSE != 0
                    && got >= header_size + std::mem::size_of::<RAWMOUSE>() as u32 =>
            {
                let m = &raw.data.mouse;
                let flags = m.Anonymous.Anonymous.usButtonFlags as u32;
                let moved = m.lLastX != 0 || m.lLastY != 0;
                if moved || flags & (RI_MOUSE_LEFT_BUTTON_DOWN | RI_MOUSE_RIGHT_BUTTON_DOWN) != 0 {
                    WAKE_MOUSE
                } else {
                    0
                }
            }
            RIM_TYPEKEYBOARD
                if wanted & WAKE_KEYBOARD != 0
                    && got >= header_size + std::mem::size_of::<RAWKEYBOARD>() as u32
                    && raw.data.keyboard.VKey != 0xFF =>
            {
                WAKE_KEYBOARD
            }
            _ => 0,
        }
    }
}
