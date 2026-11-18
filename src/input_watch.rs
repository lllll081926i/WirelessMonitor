//! 输入唤醒：读不到电量时，等用户动一下设备再读一次。
//!
//! 无线设备休眠后接收器只会回缓存值或干脆不响应。挨个设备自动重试既慢又
//! 不准（重试也唤不醒它），所以改成：
//!
//! 1. 注册 Raw Input（`RIDEV_INPUTSINK`，即使窗口没焦点也能收到）；
//! 2. 收到鼠标按键 → 置「鼠标有动作」，收到键盘按键 → 置「键盘有动作」；
//! 3. 主循环 1 秒心跳里检查：哪台设备还没读到电量，且对应类别有动作，
//!    就立即单独读它一次，读完把标记清掉。
//!
//! 只关心「有没有动作」，不关心具体按了什么，也不拦截输入。

use std::cell::Cell;

use windows_sys::Win32::Foundation::{HWND, LPARAM, WPARAM};
use windows_sys::Win32::UI::Input::{
    GetRawInputData, RegisterRawInputDevices, HRAWINPUT, RAWINPUT, RAWINPUTDEVICE, RAWINPUTHEADER,
    RIDEV_INPUTSINK, RID_INPUT, RIM_TYPEKEYBOARD, RIM_TYPEMOUSE,
};
use windows_sys::Win32::UI::WindowsAndMessaging::{
    RI_MOUSE_LEFT_BUTTON_DOWN, RI_MOUSE_RIGHT_BUTTON_DOWN,
};

thread_local! {
    static MOUSE_ACTIVITY: Cell<bool> = const { Cell::new(false) };
    static KEY_ACTIVITY: Cell<bool> = const { Cell::new(false) };
}

/// 注册 Raw Input：鼠标 + 键盘，`RIDEV_INPUTSINK` 保证后台也能收到。
pub fn register(hwnd: HWND) {
    // HID usage page 1，usage 2 = 鼠标，6 = 键盘
    let devices = [
        RAWINPUTDEVICE {
            usUsagePage: 0x01,
            usUsage: 0x02,
            dwFlags: RIDEV_INPUTSINK,
            hwndTarget: hwnd,
        },
        RAWINPUTDEVICE {
            usUsagePage: 0x01,
            usUsage: 0x06,
            dwFlags: RIDEV_INPUTSINK,
            hwndTarget: hwnd,
        },
    ];
    unsafe {
        RegisterRawInputDevices(
            devices.as_ptr(),
            devices.len() as u32,
            std::mem::size_of::<RAWINPUTDEVICE>() as u32,
        );
    }
}

/// 处理 `WM_INPUT`。只记录「有没有动作」，不消费也不转发。
pub fn on_input(_wp: WPARAM, lp: LPARAM) {
    unsafe {
        let mut size = 0u32;
        let header_size = std::mem::size_of::<RAWINPUTHEADER>() as u32;
        let got = GetRawInputData(
            lp as HRAWINPUT,
            RID_INPUT,
            std::ptr::null_mut(),
            &mut size,
            header_size,
        );
        if got == u32::MAX || size == 0 {
            return;
        }
        // 用定长缓冲，避免每次输入事件都分配堆内存
        let mut buf = [0u64; 8]; // 64 字节，足够放 RAWINPUT 的鼠标/键盘数据
        if (size as usize) > std::mem::size_of_val(&buf) {
            return;
        }
        let mut size2 = size;
        let got = GetRawInputData(
            lp as HRAWINPUT,
            RID_INPUT,
            buf.as_mut_ptr() as *mut core::ffi::c_void,
            &mut size2,
            header_size,
        );
        if got == u32::MAX || size2 == 0 {
            return;
        }
        let raw = &*(buf.as_ptr() as *const RAWINPUT);
        match raw.header.dwType {
            RIM_TYPEMOUSE => {
                let mouse = &raw.data.mouse;
                let flags = mouse.Anonymous.Anonymous.usButtonFlags as u32;
                if flags & (RI_MOUSE_LEFT_BUTTON_DOWN | RI_MOUSE_RIGHT_BUTTON_DOWN) != 0 {
                    MOUSE_ACTIVITY.with(|c| c.set(true));
                }
            }
            RIM_TYPEKEYBOARD => {
                let kb = &raw.data.keyboard;
                // VKey == 0xFF 是键盘自身的伪按键（Break 码），忽略
                if kb.VKey != 0xFF {
                    KEY_ACTIVITY.with(|c| c.set(true));
                }
            }
            _ => {}
        }
    }
}

/// 取出并清空「鼠标有过按键」标记。
pub fn take_mouse_activity() -> bool {
    MOUSE_ACTIVITY.with(|c| c.replace(false))
}

/// 取出并清空「键盘有过输入」标记。
pub fn take_key_activity() -> bool {
    KEY_ACTIVITY.with(|c| c.replace(false))
}

/// 不取只查。
pub fn mouse_active() -> bool {
    MOUSE_ACTIVITY.with(|c| c.get())
}

pub fn key_active() -> bool {
    KEY_ACTIVITY.with(|c| c.get())
}

pub fn clear_mouse() {
    MOUSE_ACTIVITY.with(|c| c.set(false));
}

pub fn clear_key() {
    KEY_ACTIVITY.with(|c| c.set(false));
}
