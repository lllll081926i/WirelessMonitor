//! 输入唤醒：读不到电量时，等用户动一下设备再读一次。
//!
//! 无线设备休眠后接收器只会回缓存值或干脆不响应。挨个设备自动重试既慢又
//! 不准（重试也唤不醒它），所以改成：
//!
//! 只注册等待唤醒的设备类别。收到对应输入后标记活动，由一次性计时器触发补读。
//!
//! 只关心「有没有动作」，不关心具体按了什么，也不拦截输入。

use windows_sys::Win32::Foundation::{HWND, LPARAM};
use windows_sys::Win32::UI::Input::{
    GetRawInputData, RegisterRawInputDevices, HRAWINPUT, RAWINPUT, RAWINPUTDEVICE, RAWINPUTHEADER,
    RAWKEYBOARD, RAWMOUSE, RIDEV_INPUTSINK, RIDEV_REMOVE, RID_INPUT, RIM_TYPEKEYBOARD,
    RIM_TYPEMOUSE,
};
use windows_sys::Win32::UI::WindowsAndMessaging::{
    RI_MOUSE_LEFT_BUTTON_DOWN, RI_MOUSE_RIGHT_BUTTON_DOWN,
};

pub const MOUSE: u8 = 1;
pub const KEYBOARD: u8 = 2;

pub fn update_registration(hwnd: HWND, mut registered: u8, wanted: u8) -> u8 {
    for (kind, usage) in [(MOUSE, 0x02), (KEYBOARD, 0x06)] {
        if (registered ^ wanted) & kind == 0 {
            continue;
        }
        let enabled = wanted & kind != 0;
        let device = RAWINPUTDEVICE {
            usUsagePage: 0x01,
            usUsage: usage,
            dwFlags: if enabled {
                RIDEV_INPUTSINK
            } else {
                RIDEV_REMOVE
            },
            hwndTarget: if enabled { hwnd } else { std::ptr::null_mut() },
        };
        if unsafe {
            RegisterRawInputDevices(&device, 1, std::mem::size_of::<RAWINPUTDEVICE>() as u32)
        } != 0
        {
            registered ^= kind;
        }
    }
    registered
}

/// 处理 `WM_INPUT`。只记录「有没有动作」，不消费也不转发。
pub fn on_input(lp: LPARAM, wanted: u8) -> u8 {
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
                if wanted & MOUSE != 0
                    && got >= header_size + std::mem::size_of::<RAWMOUSE>() as u32 =>
            {
                let mouse = &raw.data.mouse;
                let flags = mouse.Anonymous.Anonymous.usButtonFlags as u32;
                let moved = mouse.lLastX != 0 || mouse.lLastY != 0;
                if moved || flags & (RI_MOUSE_LEFT_BUTTON_DOWN | RI_MOUSE_RIGHT_BUTTON_DOWN) != 0 {
                    MOUSE
                } else {
                    0
                }
            }
            RIM_TYPEKEYBOARD
                if wanted & KEYBOARD != 0
                    && got >= header_size + std::mem::size_of::<RAWKEYBOARD>() as u32 =>
            {
                let kb = &raw.data.keyboard;
                if kb.VKey != 0xFF {
                    KEYBOARD
                } else {
                    0
                }
            }
            _ => 0,
        }
    }
}
