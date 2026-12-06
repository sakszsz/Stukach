use std::sync::Mutex;
use std::sync::atomic::{AtomicBool, AtomicIsize, AtomicU32, Ordering};
use std::time::Instant;
use windows_sys::Win32::Foundation::{HINSTANCE, HWND, LPARAM, LRESULT, POINT, WPARAM};
use windows_sys::Win32::System::LibraryLoader::GetModuleHandleW;
use windows_sys::Win32::UI::Input::KeyboardAndMouse::{
    GetAsyncKeyState, VK_CONTROL, VK_ESCAPE, VK_LBUTTON, VK_LCONTROL, VK_LMENU, VK_LSHIFT,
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

use crate::config::{
    AppConfig, Hotkey, KEY_MOD_ALT, KEY_MOD_CTRL, KEY_MOD_SHIFT, Modifier, MouseButton,
};
use crate::recorder::RawRecordEvent;

pub const WM_APP_PROFILE_TRIGGER: u32 = WM_APP + 2;
pub const WM_APP_PICKER_DONE: u32 = WM_APP + 3;
pub const WM_APP_PICKER_CANCEL: u32 = WM_APP + 4;
pub const WM_APP_SYNC_HOOKS: u32 = WM_APP + 5;
pub const WM_APP_PROFILE_HOLD_START: u32 = WM_APP + 6;
pub const WM_APP_PROFILE_HOLD_STOP: u32 = WM_APP + 7;
pub const WM_APP_RECORD_STOP: u32 = WM_APP + 8;
pub const WM_APP_RECORD_UPDATE: u32 = WM_APP + 9;
pub const WM_APP_GLOBAL_STOP: u32 = WM_APP + 11;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct ProfileBindSpec {
    pub profile_index: usize,
    pub hotkey: Hotkey,
    pub hold_mode: bool,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
struct HeldProfileKey {
    profile_index: usize,
    vk: u32,
    hold_mode: bool,
}

#[derive(Default)]
struct HookBinds {
    profiles: Vec<ProfileBindSpec>,
    stop: Option<Hotkey>,
    record_stop: Option<Hotkey>,
    held_profiles: Vec<HeldProfileKey>,
    stop_held: bool,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum BindAction {
    Stop,
    Profile(ProfileBindSpec),
}

static MAIN_HWND: AtomicIsize = AtomicIsize::new(0);
static HOTKEY_ENABLED: AtomicBool = AtomicBool::new(true);
static PICKER_ACTIVE: AtomicBool = AtomicBool::new(false);
static RECORD_ACTIVE: AtomicBool = AtomicBool::new(false);
static SWALLOW_NEXT_MOUSE_UP_VK: AtomicU32 = AtomicU32::new(0);
static ANY_MOUSE_BIND: AtomicBool = AtomicBool::new(false);
static KBD_HOOK: AtomicIsize = AtomicIsize::new(0);
static MOUSE_HOOK: AtomicIsize = AtomicIsize::new(0);
static HOOK_BINDS: Mutex<HookBinds> = Mutex::new(HookBinds {
    profiles: Vec::new(),
    stop: None,
    record_stop: None,
    held_profiles: Vec::new(),
    stop_held: false,
});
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

pub fn format_hotkey_opt(hk: Option<Hotkey>) -> String {
    match hk {
        Some(h) => format_hotkey(h),
        None => "None".to_string(),
    }
}

pub fn current_key_mods() -> u8 {
    let mut mods = 0u8;
    unsafe {
        if (GetAsyncKeyState(VK_CONTROL as i32) as u16 & 0x8000) != 0 {
            mods |= KEY_MOD_CTRL;
        }
        if (GetAsyncKeyState(VK_SHIFT as i32) as u16 & 0x8000) != 0 {
            mods |= KEY_MOD_SHIFT;
        }
        if (GetAsyncKeyState(VK_MENU as i32) as u16 & 0x8000) != 0 {
            mods |= KEY_MOD_ALT;
        }
    }
    mods
}

pub fn format_key_combo(mods: u8, vk: u32) -> String {
    let mut parts: Vec<&'static str> = Vec::new();
    if (mods & KEY_MOD_CTRL) != 0 {
        parts.push("Ctrl");
    }
    if (mods & KEY_MOD_SHIFT) != 0 {
        parts.push("Shift");
    }
    if (mods & KEY_MOD_ALT) != 0 {
        parts.push("Alt");
    }
    let key = vk_name(vk).unwrap_or_else(|| format!("VK_{vk:#X}"));
    if parts.is_empty() {
        key
    } else {
        format!("{} + {key}", parts.join(" + "))
    }
}

pub fn record_can_use_hotkey(hk: Hotkey) -> bool {
    let is_primary_mouse = hk.vk == VK_LBUTTON as u32 || hk.vk == VK_RBUTTON as u32;
    !(is_primary_mouse && hk.modifier.is_none())
}

pub fn init_hooks(main_hwnd: HWND, cfg: &AppConfig) {
    MAIN_HWND.store(main_hwnd as isize, Ordering::Release);
    sync_binds(cfg);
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
    if !enabled
        && let Ok(mut binds) = HOOK_BINDS.lock()
    {
        binds.held_profiles.clear();
        binds.stop_held = false;
    }
}

/// Synchronize all per-profile hotkeys and the global Stop hotkey into the low-level hooks.
pub fn sync_binds(cfg: &AppConfig) {
    let profiles: Vec<ProfileBindSpec> = cfg
        .profiles
        .iter()
        .enumerate()
        .filter_map(|(idx, p)| {
            p.hotkey.map(|hk| ProfileBindSpec {
                profile_index: idx,
                hotkey: hk,
                hold_mode: p.is_hold_mode_active(),
            })
        })
        .collect();
    let any_mouse = cfg.stop_hotkey.is_some_and(|h| is_mouse_vk(h.vk))
        || profiles.iter().any(|b| is_mouse_vk(b.hotkey.vk));
    let record_stop = cfg
        .profiles
        .get(cfg.active_tab)
        .and_then(|p| p.hotkey)
        .filter(|h| record_can_use_hotkey(*h))
        .or_else(|| cfg.stop_hotkey.filter(|h| record_can_use_hotkey(*h)));

    ANY_MOUSE_BIND.store(any_mouse, Ordering::Release);
    if let Ok(mut binds) = HOOK_BINDS.lock() {
        binds.profiles = profiles;
        binds.stop = cfg.stop_hotkey;
        binds.record_stop = record_stop;
        binds.held_profiles.clear();
        binds.stop_held = false;
    }
    sync_mouse_hook();
}

pub fn set_picker_active(active: bool) {
    PICKER_ACTIVE.store(active, Ordering::Release);
    if active {
        SWALLOW_NEXT_MOUSE_UP_VK.store(0, Ordering::Release);
    }
    sync_mouse_hook();
}

pub fn start_recording() {
    if let Ok(mut buf) = RECORD_BUFFER.lock() {
        buf.clear();
    }
    SWALLOW_NEXT_MOUSE_UP_VK.store(0, Ordering::Release);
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
        || SWALLOW_NEXT_MOUSE_UP_VK.load(Ordering::Acquire) != 0
        || ANY_MOUSE_BIND.load(Ordering::Acquire);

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

fn mod_matches_bits(m: Modifier, mods_bits: u8) -> bool {
    match m {
        Modifier::Ctrl => (mods_bits & KEY_MOD_CTRL) != 0,
        Modifier::Shift => (mods_bits & KEY_MOD_SHIFT) != 0,
        Modifier::Alt => (mods_bits & KEY_MOD_ALT) != 0,
    }
}

/// Choose the best matching bind on key/mouse down, preferring modified binds over unmodified ones.
fn match_bind_down(
    vk: u32,
    mods_bits: u8,
    over_own_ui: bool,
    binds: &HookBinds,
) -> Option<BindAction> {
    let primary_mouse = vk == VK_LBUTTON as u32 || vk == VK_RBUTTON as u32;
    let eligible = |hk: Hotkey| -> bool {
        if hk.vk != vk {
            return false;
        }
        !(primary_mouse && hk.modifier.is_none() && over_own_ui)
    };

    // Pass 1: binds with explicit modifier (e.g., Ctrl+F1 beats bare F1)
    if let Some(stop) = binds.stop
        && stop.modifier.is_some_and(|m| mod_matches_bits(m, mods_bits))
        && eligible(stop)
    {
        return Some(BindAction::Stop);
    }
    if let Some(&spec) = binds.profiles.iter().find(|spec| {
        spec.hotkey
            .modifier
            .is_some_and(|m| mod_matches_bits(m, mods_bits))
            && eligible(spec.hotkey)
    }) {
        return Some(BindAction::Profile(spec));
    }

    // Pass 2: bare unmodified binds
    if let Some(stop) = binds.stop
        && stop.modifier.is_none()
        && eligible(stop)
    {
        return Some(BindAction::Stop);
    }
    binds
        .profiles
        .iter()
        .find(|spec| spec.hotkey.modifier.is_none() && eligible(spec.hotkey))
        .copied()
        .map(BindAction::Profile)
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

fn record_stop_matches(vk: u32, mods_bits: u8, binds: &HookBinds) -> bool {
    let check = |hk: Hotkey| {
        hk.vk == vk && hk.modifier.is_none_or(|m| mod_matches_bits(m, mods_bits))
    };
    binds.record_stop.is_some_and(check) || binds.stop.is_some_and(|s| record_can_use_hotkey(s) && check(s))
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
                let mods_bits = current_key_mods();
                let is_stop_key = kbd.vkCode == VK_ESCAPE as u32
                    || HOOK_BINDS
                        .try_lock()
                        .is_ok_and(|b| record_stop_matches(kbd.vkCode, mods_bits, &b));
                if is_down && is_stop_key {
                    RECORD_ACTIVE.store(false, Ordering::Release);
                    if !hwnd.is_null() {
                        unsafe {
                            PostMessageW(hwnd, WM_APP_RECORD_STOP, 0, 0);
                        }
                    }
                    return 1;
                }
                if is_supported_key(kbd.vkCode) {
                    let now = Instant::now();
                    if is_down {
                        push_record_event(
                            RawRecordEvent::KeyDown {
                                vk: kbd.vkCode,
                                mods: mods_bits,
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
            } else if HOTKEY_ENABLED.load(Ordering::Acquire)
                && !is_mouse_vk(kbd.vkCode)
                && let Ok(mut binds) = HOOK_BINDS.try_lock()
            {
                if is_down {
                    let mods_bits = current_key_mods();
                    match match_bind_down(kbd.vkCode, mods_bits, false, &binds) {
                        Some(BindAction::Stop) => {
                            if !binds.stop_held && !hwnd.is_null() {
                                binds.stop_held = true;
                                unsafe {
                                    PostMessageW(hwnd, WM_APP_GLOBAL_STOP, 0, 0);
                                }
                            }
                        }
                        Some(BindAction::Profile(spec)) => {
                            let already = binds
                                .held_profiles
                                .iter()
                                .any(|h| h.vk == kbd.vkCode);
                            if !already && !hwnd.is_null() {
                                binds.held_profiles.push(HeldProfileKey {
                                    profile_index: spec.profile_index,
                                    vk: kbd.vkCode,
                                    hold_mode: spec.hold_mode,
                                });
                                let msg_id = if spec.hold_mode {
                                    WM_APP_PROFILE_HOLD_START
                                } else {
                                    WM_APP_PROFILE_TRIGGER
                                };
                                unsafe {
                                    PostMessageW(hwnd, msg_id, spec.profile_index, 0);
                                }
                            }
                        }
                        None => {}
                    }
                } else if is_up {
                    if binds.stop.is_some_and(|s| s.vk == kbd.vkCode) {
                        binds.stop_held = false;
                    }
                    let mut i = 0;
                    while i < binds.held_profiles.len() {
                        if binds.held_profiles[i].vk == kbd.vkCode {
                            let removed = binds.held_profiles.remove(i);
                            if removed.hold_mode && !hwnd.is_null() {
                                unsafe {
                                    PostMessageW(
                                        hwnd,
                                        WM_APP_PROFILE_HOLD_STOP,
                                        removed.profile_index,
                                        0,
                                    );
                                }
                            }
                        } else {
                            i += 1;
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
            let up_vk = mouse_msg_up_vk(msg, ms.mouseData);

            if PICKER_ACTIVE.load(Ordering::Acquire) && msg == WM_LBUTTONDOWN {
                PICKER_ACTIVE.store(false, Ordering::Release);
                SWALLOW_NEXT_MOUSE_UP_VK.store(VK_LBUTTON as u32, Ordering::Release);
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

            if let Some(uvk) = up_vk
                && SWALLOW_NEXT_MOUSE_UP_VK
                    .compare_exchange(uvk, 0, Ordering::AcqRel, Ordering::Acquire)
                    .is_ok()
            {
                if !hwnd.is_null() {
                    unsafe {
                        PostMessageW(hwnd, WM_APP_SYNC_HOOKS, 0, 0);
                    }
                }
                return 1;
            }

            if RECORD_ACTIVE.load(Ordering::Acquire) {
                let down_vk = mouse_msg_down_vk(msg, ms.mouseData);
                if let Some(dvk) = down_vk {
                    let mods_bits = current_key_mods();
                    let stop_rec = HOOK_BINDS
                        .try_lock()
                        .is_ok_and(|b| record_stop_matches(dvk, mods_bits, &b));
                    if stop_rec {
                        RECORD_ACTIVE.store(false, Ordering::Release);
                        SWALLOW_NEXT_MOUSE_UP_VK.store(dvk, Ordering::Release);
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
            } else if HOTKEY_ENABLED.load(Ordering::Acquire) && ANY_MOUSE_BIND.load(Ordering::Acquire)
            {
                let down_vk = mouse_msg_down_vk(msg, ms.mouseData);

                if let Some(dvk) = down_vk
                    && let Ok(mut binds) = HOOK_BINDS.try_lock()
                {
                    let mods_bits = current_key_mods();
                    let over_own = point_over_window_tree(hwnd, ms.pt);
                    match match_bind_down(dvk, mods_bits, over_own, &binds) {
                        Some(BindAction::Stop) => {
                            if !binds.stop_held && !hwnd.is_null() {
                                binds.stop_held = true;
                                unsafe {
                                    PostMessageW(hwnd, WM_APP_GLOBAL_STOP, 0, 0);
                                }
                            }
                        }
                        Some(BindAction::Profile(spec)) => {
                            if spec.hold_mode {
                                let already =
                                    binds.held_profiles.iter().any(|h| h.vk == dvk);
                                if !already && !hwnd.is_null() {
                                    binds.held_profiles.push(HeldProfileKey {
                                        profile_index: spec.profile_index,
                                        vk: dvk,
                                        hold_mode: true,
                                    });
                                    unsafe {
                                        PostMessageW(
                                            hwnd,
                                            WM_APP_PROFILE_HOLD_START,
                                            spec.profile_index,
                                            0,
                                        );
                                    }
                                }
                            } else if !hwnd.is_null() {
                                unsafe {
                                    PostMessageW(
                                        hwnd,
                                        WM_APP_PROFILE_TRIGGER,
                                        spec.profile_index,
                                        0,
                                    );
                                }
                            }
                        }
                        None => {}
                    }
                } else if let Some(uvk) = up_vk
                    && let Ok(mut binds) = HOOK_BINDS.try_lock()
                {
                    if binds.stop.is_some_and(|s| s.vk == uvk) {
                        binds.stop_held = false;
                    }
                    let mut i = 0;
                    while i < binds.held_profiles.len() {
                        if binds.held_profiles[i].vk == uvk {
                            let removed = binds.held_profiles.remove(i);
                            if removed.hold_mode && !hwnd.is_null() {
                                unsafe {
                                    PostMessageW(
                                        hwnd,
                                        WM_APP_PROFILE_HOLD_STOP,
                                        removed.profile_index,
                                        0,
                                    );
                                }
                            }
                        } else {
                            i += 1;
                        }
                    }
                }
            }
        }
    }
    unsafe { CallNextHookEx(std::ptr::null_mut(), ncode, wparam, lparam) }
}

fn mouse_msg_down_vk(msg: u32, mouse_data: u32) -> Option<u32> {
    match msg {
        WM_LBUTTONDOWN => Some(VK_LBUTTON as u32),
        WM_RBUTTONDOWN => Some(VK_RBUTTON as u32),
        WM_MBUTTONDOWN => Some(VK_MBUTTON as u32),
        WM_XBUTTONDOWN => match (mouse_data >> 16) as u16 {
            1 => Some(VK_XBUTTON1 as u32),
            2 => Some(VK_XBUTTON2 as u32),
            _ => None,
        },
        _ => None,
    }
}

fn mouse_msg_up_vk(msg: u32, mouse_data: u32) -> Option<u32> {
    match msg {
        WM_LBUTTONUP => Some(VK_LBUTTON as u32),
        WM_RBUTTONUP => Some(VK_RBUTTON as u32),
        WM_MBUTTONUP => Some(VK_MBUTTON as u32),
        WM_XBUTTONUP => match (mouse_data >> 16) as u16 {
            1 => Some(VK_XBUTTON1 as u32),
            2 => Some(VK_XBUTTON2 as u32),
            _ => None,
        },
        _ => None,
    }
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
        assert_eq!(format_hotkey_opt(None), "None");
        assert_eq!(
            format_hotkey(Hotkey {
                modifier: Some(Modifier::Ctrl),
                vk: VK_RBUTTON as u32
            }),
            "Ctrl + RMB"
        );
        assert_eq!(format_key_combo(KEY_MOD_CTRL | KEY_MOD_ALT, 0x43), "Ctrl + Alt + C");
        assert!(!record_can_use_hotkey(Hotkey {
            modifier: None,
            vk: VK_LBUTTON as u32,
        }));
        assert!(record_can_use_hotkey(Hotkey {
            modifier: Some(Modifier::Ctrl),
            vk: VK_LBUTTON as u32,
        }));
    }

    #[test]
    fn prefers_modified_binds_and_routes_stop_bind() {
        let binds = HookBinds {
            profiles: vec![
                ProfileBindSpec {
                    profile_index: 0,
                    hotkey: Hotkey {
                        modifier: None,
                        vk: 0x70, // F1
                    },
                    hold_mode: false,
                },
                ProfileBindSpec {
                    profile_index: 1,
                    hotkey: Hotkey {
                        modifier: Some(Modifier::Ctrl),
                        vk: 0x70, // Ctrl + F1
                    },
                    hold_mode: true,
                },
            ],
            stop: Some(Hotkey {
                modifier: None,
                vk: 0x76, // F7
            }),
            record_stop: None,
            held_profiles: Vec::new(),
            stop_held: false,
        };

        assert_eq!(
            match_bind_down(0x70, 0, false, &binds),
            Some(BindAction::Profile(binds.profiles[0]))
        );
        assert_eq!(
            match_bind_down(0x70, KEY_MOD_CTRL, false, &binds),
            Some(BindAction::Profile(binds.profiles[1]))
        );
        assert_eq!(
            match_bind_down(0x76, 0, false, &binds),
            Some(BindAction::Stop)
        );
    }
}
