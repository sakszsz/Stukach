use std::sync::Mutex;
use std::sync::atomic::{AtomicBool, AtomicI32, AtomicIsize, AtomicU32, Ordering};
use std::time::Instant;
use windows_sys::Win32::Foundation::{HINSTANCE, HWND, LPARAM, LRESULT, POINT, WPARAM};
use windows_sys::Win32::System::LibraryLoader::GetModuleHandleW;
use windows_sys::Win32::UI::Input::KeyboardAndMouse::{
    GetAsyncKeyState, VK_CONTROL, VK_ESCAPE, VK_F6, VK_LBUTTON, VK_LCONTROL, VK_LMENU, VK_LSHIFT,
    VK_MBUTTON, VK_MENU, VK_RBUTTON, VK_RCONTROL, VK_RMENU, VK_RSHIFT, VK_SHIFT, VK_XBUTTON1,
    VK_XBUTTON2,
};
use windows_sys::Win32::UI::WindowsAndMessaging::{
    CallNextHookEx, GA_ROOT, GetAncestor, HC_ACTION, HHOOK, KBDLLHOOKSTRUCT, LLKHF_INJECTED,
    LLMHF_INJECTED, MSLLHOOKSTRUCT, PostMessageW, SetWindowsHookExW, UnhookWindowsHookEx,
    WH_KEYBOARD_LL, WH_MOUSE_LL, WM_APP, WM_KEYDOWN, WM_KEYUP, WM_LBUTTONDOWN, WM_LBUTTONUP,
    WM_MBUTTONDOWN, WM_MBUTTONUP, WM_MOUSEWHEEL, WM_RBUTTONDOWN, WM_RBUTTONUP, WM_SYSKEYDOWN,
    WM_SYSKEYUP, WM_XBUTTONDOWN, WM_XBUTTONUP, WindowFromPoint,
};

use crate::config::{Hotkey, Modifier, MouseButton};
use crate::recorder::RawRecordEvent;

pub const WM_APP_TOGGLE_CLICK: u32 = WM_APP + 2;
pub const WM_APP_PICKER_DONE: u32 = WM_APP + 3;
pub const WM_APP_PICKER_CANCEL: u32 = WM_APP + 4;
pub const WM_APP_SYNC_HOOKS: u32 = WM_APP + 5;
pub const WM_APP_HOLD_START: u32 = WM_APP + 6;
pub const WM_APP_HOLD_STOP: u32 = WM_APP + 7;
pub const WM_APP_RECORD_STOP: u32 = WM_APP + 8;
pub const WM_APP_RECORD_UPDATE: u32 = WM_APP + 9;

static MAIN_HWND: AtomicIsize = AtomicIsize::new(0);
static HOTKEY_ENABLED: AtomicBool = AtomicBool::new(true);
static HOLD_MODE: AtomicBool = AtomicBool::new(false);
static PICKER_ACTIVE: AtomicBool = AtomicBool::new(false);
static RECORD_ACTIVE: AtomicBool = AtomicBool::new(false);
static SWALLOW_NEXT_LBUTTON_UP: AtomicBool = AtomicBool::new(false);
static ACTIVE_MOD: AtomicI32 = AtomicI32::new(-1);
static ACTIVE_VK: AtomicU32 = AtomicU32::new(VK_F6 as u32);
static LAST_KEY_DOWN: AtomicBool = AtomicBool::new(false);
static KBD_HOOK: AtomicIsize = AtomicIsize::new(0);
static MOUSE_HOOK: AtomicIsize = AtomicIsize::new(0);
static RECORD_BUFFER: Mutex<Vec<RawRecordEvent>> = Mutex::new(Vec::new());

pub fn is_mouse_vk(vk: u32) -> bool {
    vk == VK_LBUTTON as u32
        || vk == VK_RBUTTON as u32
        || vk == VK_MBUTTON as u32
        || vk == VK_XBUTTON1 as u32
        || vk == VK_XBUTTON2 as u32
}

pub fn normalize_modifier(vk: u32) -> Option<Modifier> {
    if vk == VK_SHIFT as u32 || vk == VK_LSHIFT as u32 || vk == VK_RSHIFT as u32 {
        Some(Modifier::Shift)
    } else if vk == VK_CONTROL as u32 || vk == VK_LCONTROL as u32 || vk == VK_RCONTROL as u32 {
        Some(Modifier::Ctrl)
    } else if vk == VK_MENU as u32 || vk == VK_LMENU as u32 || vk == VK_RMENU as u32 {
        Some(Modifier::Alt)
    } else {
        None
    }
}

pub fn is_supported_key(vk: u32) -> bool {
    if is_mouse_vk(vk) {
        return true;
    }
    if normalize_modifier(vk).is_some() || vk == VK_ESCAPE as u32 {
        return false;
    }
    vk_name(vk).is_some()
}

pub fn vk_name(vk: u32) -> Option<String> {
    if (0x30..=0x39).contains(&vk) || (0x41..=0x5A).contains(&vk) {
        return Some((vk as u8 as char).to_string());
    }
    if (0x60..=0x69).contains(&vk) {
        return Some(format!("NUMPAD{}", vk - 0x60));
    }
    if (0x70..=0x87).contains(&vk) {
        return Some(format!("F{}", vk - 0x70 + 1));
    }
    let name = match vk {
        0x01 => "LMB",
        0x02 => "RMB",
        0x04 => "MMB",
        0x05 => "X1",
        0x06 => "X2",
        0x08 => "BACKSPACE",
        0x09 => "TAB",
        0x0D => "ENTER",
        0x13 => "PAUSE",
        0x14 => "CAPSLOCK",
        0x20 => "SPACE",
        0x21 => "PAGEUP",
        0x22 => "PAGEDOWN",
        0x23 => "END",
        0x24 => "HOME",
        0x25 => "LEFT",
        0x26 => "UP",
        0x27 => "RIGHT",
        0x28 => "DOWN",
        0x2C => "PRTSCR",
        0x2D => "INSERT",
        0x2E => "DELETE",
        0x6A => "MULTIPLY",
        0x6B => "ADD",
        0x6C => "SEPARATOR",
        0x6D => "SUBTRACT",
        0x6E => "DECIMAL",
        0x6F => "DIVIDE",
        0x90 => "NUMLOCK",
        0x91 => "SCROLLLOCK",
        0xBA => ";",
        0xBB => "=",
        0xBC => ",",
        0xBD => "-",
        0xBE => ".",
        0xBF => "/",
        0xC0 => "`",
        0xDB => "[",
        0xDC => "\\",
        0xDD => "]",
        0xDE => "'",
        _ => return None,
    };
    Some(name.to_string())
}

pub fn format_hotkey(hk: Hotkey) -> String {
    let key = vk_name(hk.vk).unwrap_or_else(|| format!("VK_{:#X}", hk.vk));
    match hk.modifier {
        Some(m) => format!("{} + {}", m.label(), key),
        None => key,
    }
}

pub fn init_hooks(main_hwnd: HWND, hotkey: Hotkey) {
    MAIN_HWND.store(main_hwnd as isize, Ordering::Release);
    set_active_hotkey(hotkey);
    set_hotkey_enabled(true);
    unsafe {
        let hmod = GetModuleHandleW(std::ptr::null()) as HINSTANCE;
        if KBD_HOOK.load(Ordering::Acquire) == 0 {
            let hook = SetWindowsHookExW(WH_KEYBOARD_LL, Some(kbd_hook_proc), hmod, 0);
            KBD_HOOK.store(hook as isize, Ordering::Release);
        }
    }
    sync_mouse_hook();
}

pub fn cleanup_hooks() {
    let kbd = KBD_HOOK.swap(0, Ordering::AcqRel);
    if kbd != 0 {
        unsafe {
            UnhookWindowsHookEx(kbd as HHOOK);
        }
    }
    let mouse = MOUSE_HOOK.swap(0, Ordering::AcqRel);
    if mouse != 0 {
        unsafe {
            UnhookWindowsHookEx(mouse as HHOOK);
        }
    }
}

pub fn set_hotkey_enabled(enabled: bool) {
    HOTKEY_ENABLED.store(enabled, Ordering::Release);
    if !enabled {
        LAST_KEY_DOWN.store(false, Ordering::Release);
    }
}

pub fn set_hold_mode(hold: bool) {
    HOLD_MODE.store(hold, Ordering::Release);
}

pub fn set_active_hotkey(hotkey: Hotkey) {
    let mod_vk = hotkey.modifier.map_or(-1, |m| m.vk());
    ACTIVE_MOD.store(mod_vk, Ordering::Release);
    ACTIVE_VK.store(hotkey.vk, Ordering::Release);
    LAST_KEY_DOWN.store(false, Ordering::Release);
    sync_mouse_hook();
}

pub fn set_picker_active(active: bool) {
    PICKER_ACTIVE.store(active, Ordering::Release);
    if active {
        SWALLOW_NEXT_LBUTTON_UP.store(false, Ordering::Release);
    }
    sync_mouse_hook();
}

pub fn start_recording() {
    if let Ok(mut buf) = RECORD_BUFFER.lock() {
        buf.clear();
    }
    RECORD_ACTIVE.store(true, Ordering::Release);
    sync_mouse_hook();
}

pub fn stop_recording_and_take() -> Vec<RawRecordEvent> {
    RECORD_ACTIVE.store(false, Ordering::Release);
    sync_mouse_hook();
    RECORD_BUFFER
        .lock()
        .map(|mut buf| std::mem::take(&mut *buf))
        .unwrap_or_default()
}

pub fn recorded_event_count() -> usize {
    RECORD_BUFFER.lock().map(|b| b.len()).unwrap_or(0)
}

pub fn sync_mouse_hook() {
    let need_mouse_hook = PICKER_ACTIVE.load(Ordering::Acquire)
        || RECORD_ACTIVE.load(Ordering::Acquire)
        || SWALLOW_NEXT_LBUTTON_UP.load(Ordering::Acquire)
        || is_mouse_vk(ACTIVE_VK.load(Ordering::Acquire));

    let cur = MOUSE_HOOK.load(Ordering::Acquire);
    if need_mouse_hook && cur == 0 {
        unsafe {
            let hmod = GetModuleHandleW(std::ptr::null()) as HINSTANCE;
            let hook = SetWindowsHookExW(WH_MOUSE_LL, Some(mouse_hook_proc), hmod, 0);
            MOUSE_HOOK.store(hook as isize, Ordering::Release);
        }
    } else if !need_mouse_hook && cur != 0 {
        let old = MOUSE_HOOK.swap(0, Ordering::AcqRel);
        if old != 0 {
            unsafe {
                UnhookWindowsHookEx(old as HHOOK);
            }
        }
    }
}

fn modifier_pressed(mod_vk: i32) -> bool {
    if mod_vk < 0 {
        return true;
    }
    unsafe { (GetAsyncKeyState(mod_vk) as u16 & 0x8000) != 0 }
}

fn push_record_event(ev: RawRecordEvent, hwnd: HWND) {
    if let Ok(mut buf) = RECORD_BUFFER.lock() {
        buf.push(ev);
    }
    if !hwnd.is_null() {
        unsafe {
            PostMessageW(hwnd, WM_APP_RECORD_UPDATE, 0, 0);
        }
    }
}

unsafe extern "system" fn kbd_hook_proc(ncode: i32, wparam: WPARAM, lparam: LPARAM) -> LRESULT {
    if ncode == HC_ACTION as i32 && lparam != 0 {
        let kbd = unsafe { &*(lparam as *const KBDLLHOOKSTRUCT) };
        if (kbd.flags & LLKHF_INJECTED) == 0 {
            let msg = wparam as u32;
            let is_down = msg == WM_KEYDOWN || msg == WM_SYSKEYDOWN;
            let is_up = msg == WM_KEYUP || msg == WM_SYSKEYUP;
            let hwnd = MAIN_HWND.load(Ordering::Acquire) as HWND;

            if PICKER_ACTIVE.load(Ordering::Acquire) {
                if is_down && kbd.vkCode == VK_ESCAPE as u32 {
                    PICKER_ACTIVE.store(false, Ordering::Release);
                    if !hwnd.is_null() {
                        unsafe {
                            PostMessageW(hwnd, WM_APP_PICKER_CANCEL, 0, 0);
                        }
                    }
                    return 1;
                }
            } else if RECORD_ACTIVE.load(Ordering::Acquire) {
                let active_vk = ACTIVE_VK.load(Ordering::Acquire);
                let active_mod = ACTIVE_MOD.load(Ordering::Acquire);
                let is_stop_key = kbd.vkCode == VK_ESCAPE as u32
                    || (!is_mouse_vk(active_vk)
                        && kbd.vkCode == active_vk
                        && modifier_pressed(active_mod));
                if is_down && is_stop_key {
                    RECORD_ACTIVE.store(false, Ordering::Release);
                    if !hwnd.is_null() {
                        unsafe {
                            PostMessageW(hwnd, WM_APP_RECORD_STOP, 0, 0);
                        }
                    }
                    return 1;
                }
                if normalize_modifier(kbd.vkCode).is_none() && is_supported_key(kbd.vkCode) {
                    let now = Instant::now();
                    if is_down {
                        push_record_event(
                            RawRecordEvent::KeyDown {
                                vk: kbd.vkCode,
                                time: now,
                            },
                            hwnd,
                        );
                    } else if is_up {
                        push_record_event(
                            RawRecordEvent::KeyUp {
                                vk: kbd.vkCode,
                                time: now,
                            },
                            hwnd,
                        );
                    }
                }
            } else if HOTKEY_ENABLED.load(Ordering::Acquire) {
                let active_vk = ACTIVE_VK.load(Ordering::Acquire);
                if !is_mouse_vk(active_vk) && kbd.vkCode == active_vk {
                    if is_down {
                        let active_mod = ACTIVE_MOD.load(Ordering::Acquire);
                        if modifier_pressed(active_mod)
                            && !LAST_KEY_DOWN.swap(true, Ordering::AcqRel)
                            && !hwnd.is_null()
                        {
                            let msg_id = if HOLD_MODE.load(Ordering::Acquire) {
                                WM_APP_HOLD_START
                            } else {
                                WM_APP_TOGGLE_CLICK
                            };
                            unsafe {
                                PostMessageW(hwnd, msg_id, 0, 0);
                            }
                        }
                    } else if is_up {
                        let was_down = LAST_KEY_DOWN.swap(false, Ordering::AcqRel);
                        if was_down && HOLD_MODE.load(Ordering::Acquire) && !hwnd.is_null() {
                            unsafe {
                                PostMessageW(hwnd, WM_APP_HOLD_STOP, 0, 0);
                            }
                        }
                    }
                }
            }
        }
    }
    unsafe { CallNextHookEx(std::ptr::null_mut(), ncode, wparam, lparam) }
}

unsafe extern "system" fn mouse_hook_proc(ncode: i32, wparam: WPARAM, lparam: LPARAM) -> LRESULT {
    if ncode == HC_ACTION as i32 && lparam != 0 {
        let ms = unsafe { &*(lparam as *const MSLLHOOKSTRUCT) };
        if (ms.flags & LLMHF_INJECTED) == 0 {
            let msg = wparam as u32;
            let hwnd = MAIN_HWND.load(Ordering::Acquire) as HWND;

            if PICKER_ACTIVE.load(Ordering::Acquire) && msg == WM_LBUTTONDOWN {
                PICKER_ACTIVE.store(false, Ordering::Release);
                SWALLOW_NEXT_LBUTTON_UP.store(true, Ordering::Release);
                if !hwnd.is_null() {
                    unsafe {
                        PostMessageW(
                            hwnd,
                            WM_APP_PICKER_DONE,
                            ms.pt.x as isize as usize,
                            ms.pt.y as isize,
                        );
                    }
                }
                return 1;
            }

            if msg == WM_LBUTTONUP && SWALLOW_NEXT_LBUTTON_UP.swap(false, Ordering::AcqRel) {
                if !hwnd.is_null() {
                    unsafe {
                        PostMessageW(hwnd, WM_APP_SYNC_HOOKS, 0, 0);
                    }
                }
                return 1;
            }

            if RECORD_ACTIVE.load(Ordering::Acquire) {
                let active_vk = ACTIVE_VK.load(Ordering::Acquire);
                let active_mod = ACTIVE_MOD.load(Ordering::Acquire);
                if is_mouse_vk(active_vk) {
                    let triggered_vk = match msg {
                        WM_MBUTTONDOWN => Some(VK_MBUTTON as u32),
                        WM_XBUTTONDOWN => match (ms.mouseData >> 16) as u16 {
                            1 => Some(VK_XBUTTON1 as u32),
                            2 => Some(VK_XBUTTON2 as u32),
                            _ => None,
                        },
                        _ => None,
                    };
                    if triggered_vk == Some(active_vk) && modifier_pressed(active_mod) {
                        RECORD_ACTIVE.store(false, Ordering::Release);
                        if !hwnd.is_null() {
                            unsafe {
                                PostMessageW(hwnd, WM_APP_RECORD_STOP, 0, 0);
                            }
                        }
                        return 1;
                    }
                }

                let now = Instant::now();
                let ev = match msg {
                    WM_LBUTTONDOWN => Some(RawRecordEvent::MouseDown {
                        x: ms.pt.x,
                        y: ms.pt.y,
                        button: MouseButton::Left,
                        time: now,
                    }),
                    WM_LBUTTONUP => Some(RawRecordEvent::MouseUp {
                        x: ms.pt.x,
                        y: ms.pt.y,
                        button: MouseButton::Left,
                        time: now,
                    }),
                    WM_RBUTTONDOWN => Some(RawRecordEvent::MouseDown {
                        x: ms.pt.x,
                        y: ms.pt.y,
                        button: MouseButton::Right,
                        time: now,
                    }),
                    WM_RBUTTONUP => Some(RawRecordEvent::MouseUp {
                        x: ms.pt.x,
                        y: ms.pt.y,
                        button: MouseButton::Right,
                        time: now,
                    }),
                    WM_MBUTTONDOWN => Some(RawRecordEvent::MouseDown {
                        x: ms.pt.x,
                        y: ms.pt.y,
                        button: MouseButton::Middle,
                        time: now,
                    }),
                    WM_MBUTTONUP => Some(RawRecordEvent::MouseUp {
                        x: ms.pt.x,
                        y: ms.pt.y,
                        button: MouseButton::Middle,
                        time: now,
                    }),
                    WM_MOUSEWHEEL => {
                        let delta = ((ms.mouseData >> 16) as u16) as i16;
                        Some(RawRecordEvent::Wheel {
                            x: ms.pt.x,
                            y: ms.pt.y,
                            delta,
                            time: now,
                        })
                    }
                    _ => None,
                };
                if let Some(event) = ev {
                    push_record_event(event, hwnd);
                }
            } else if HOTKEY_ENABLED.load(Ordering::Acquire) {
                let active_vk = ACTIVE_VK.load(Ordering::Acquire);
                if is_mouse_vk(active_vk) {
                    let down_vk = match msg {
                        WM_LBUTTONDOWN => Some(VK_LBUTTON as u32),
                        WM_RBUTTONDOWN => Some(VK_RBUTTON as u32),
                        WM_MBUTTONDOWN => Some(VK_MBUTTON as u32),
                        WM_XBUTTONDOWN => match (ms.mouseData >> 16) as u16 {
                            1 => Some(VK_XBUTTON1 as u32),
                            2 => Some(VK_XBUTTON2 as u32),
                            _ => None,
                        },
                        _ => None,
                    };
                    let up_vk = match msg {
                        WM_LBUTTONUP => Some(VK_LBUTTON as u32),
                        WM_RBUTTONUP => Some(VK_RBUTTON as u32),
                        WM_MBUTTONUP => Some(VK_MBUTTON as u32),
                        WM_XBUTTONUP => match (ms.mouseData >> 16) as u16 {
                            1 => Some(VK_XBUTTON1 as u32),
                            2 => Some(VK_XBUTTON2 as u32),
                            _ => None,
                        },
                        _ => None,
                    };

                    if down_vk == Some(active_vk) {
                        let active_mod = ACTIVE_MOD.load(Ordering::Acquire);
                        let is_primary =
                            active_vk == VK_LBUTTON as u32 || active_vk == VK_RBUTTON as u32;
                        let skip_own_ui =
                            is_primary && active_mod < 0 && point_over_window_tree(hwnd, ms.pt);
                        if !skip_own_ui && modifier_pressed(active_mod) && !hwnd.is_null() {
                            if HOLD_MODE.load(Ordering::Acquire) {
                                if !LAST_KEY_DOWN.swap(true, Ordering::AcqRel) {
                                    unsafe {
                                        PostMessageW(hwnd, WM_APP_HOLD_START, 0, 0);
                                    }
                                }
                            } else {
                                unsafe {
                                    PostMessageW(hwnd, WM_APP_TOGGLE_CLICK, 0, 0);
                                }
                            }
                        }
                    } else if up_vk == Some(active_vk) && HOLD_MODE.load(Ordering::Acquire) {
                        if LAST_KEY_DOWN.swap(false, Ordering::AcqRel) && !hwnd.is_null() {
                            unsafe {
                                PostMessageW(hwnd, WM_APP_HOLD_STOP, 0, 0);
                            }
                        }
                    }
                }
            }
        }
    }
    unsafe { CallNextHookEx(std::ptr::null_mut(), ncode, wparam, lparam) }
}

fn point_over_window_tree(main_hwnd: HWND, pt: POINT) -> bool {
    if main_hwnd.is_null() {
        return false;
    }
    unsafe {
        let target = WindowFromPoint(pt);
        if target.is_null() {
            return false;
        }
        let root = GetAncestor(target, GA_ROOT);
        target == main_hwnd || root == main_hwnd
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn supports_f12_mouse_and_combos() {
        assert!(is_supported_key(0x7B));
        assert!(is_supported_key(0x01));
        assert!(is_supported_key(0x02));
        assert!(is_supported_key(0x04));
        assert!(is_supported_key(0x05));
        assert!(is_supported_key(0x06));
        assert!(!is_supported_key(VK_ESCAPE as u32));
        assert!(!is_supported_key(0x11));

        assert_eq!(format_hotkey(Hotkey::default()), "F6");
        assert_eq!(
            format_hotkey(Hotkey {
                modifier: None,
                vk: VK_LBUTTON as u32
            }),
            "LMB"
        );
        assert_eq!(
            format_hotkey(Hotkey {
                modifier: Some(Modifier::Ctrl),
                vk: VK_RBUTTON as u32
            }),
            "Ctrl + RMB"
        );
        assert_eq!(
            format_hotkey(Hotkey {
                modifier: Some(Modifier::Ctrl),
                vk: 0x7B
            }),
            "Ctrl + F12"
        );
        assert_eq!(
            format_hotkey(Hotkey {
                modifier: Some(Modifier::Shift),
                vk: 0x05
            }),
            "Shift + X1"
        );
    }
}
