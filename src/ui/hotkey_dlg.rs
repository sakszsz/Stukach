use std::mem::size_of;
use std::sync::OnceLock;
use windows_sys::Win32::Foundation::{HINSTANCE, HWND, LPARAM, LRESULT, RECT, WPARAM};
use windows_sys::Win32::Graphics::Gdi::{COLOR_BTNFACE, DeleteObject, HFONT};
use windows_sys::Win32::System::LibraryLoader::GetModuleHandleW;
use windows_sys::Win32::UI::HiDpi::{AdjustWindowRectExForDpi, GetDpiForWindow};
use windows_sys::Win32::UI::Input::KeyboardAndMouse::{
    EnableWindow, GetAsyncKeyState, VK_ESCAPE, VK_LBUTTON, VK_MBUTTON, VK_RBUTTON, VK_XBUTTON1,
    VK_XBUTTON2,
};
use windows_sys::Win32::UI::WindowsAndMessaging::{
    BS_PUSHBUTTON, CreateWindowExW, DefWindowProcW, DestroyWindow, DispatchMessageW, ES_CENTER,
    ES_READONLY, GetDlgItem, GetMessageW, GetWindowLongPtrW, GetWindowRect, GWLP_USERDATA,
    IDC_ARROW, IsDialogMessageW, LoadCursorW, MSG, RegisterClassExW, SW_SHOW, SetForegroundWindow,
    SetWindowLongPtrW, ShowWindow, TranslateMessage, WM_CLOSE, WM_COMMAND, WM_CONTEXTMENU,
    WM_KEYDOWN, WM_KEYUP, WM_LBUTTONDOWN, WM_LBUTTONUP, WM_MBUTTONDOWN, WM_RBUTTONDOWN,
    WM_RBUTTONUP, WM_SYSKEYDOWN, WM_SYSKEYUP, WM_XBUTTONDOWN, WNDCLASSEXW, WS_CAPTION,
    WS_EX_CLIENTEDGE, WS_EX_DLGMODALFRAME, WS_EX_TOPMOST, WS_OVERLAPPED, WS_SYSMENU, WS_TABSTOP,
};

use crate::config::{Hotkey, Modifier};
use crate::hotkey::{
    format_hotkey, is_mouse_vk, is_supported_key, normalize_modifier, vk_name,
};
use crate::ui::controls::create_ctrl;
use crate::win_util::{create_ui_font, scale_px, set_window_text, to_wide};

const ID_HK_BTN_START: i32 = 601;
const ID_HK_EDIT_KEY: i32 = 602;
const ID_HK_BTN_OK: i32 = 603;
const ID_HK_BTN_CANCEL: i32 = 604;

static HOTKEY_CLASS_REG: OnceLock<()> = OnceLock::new();

struct HotkeyDlgState {
    btn_start: HWND,
    edit_key: HWND,
    btn_ok: HWND,
    capturing: bool,
    allow_mouse_and_mods: bool,
    pending_mod: Option<Modifier>,
    candidate: Hotkey,
    previous: Hotkey,
    accepted: bool,
    closed: bool,
    font: HFONT,
}

pub fn open_hotkey_dialog(parent: HWND, current: Hotkey, topmost: bool) -> Option<Hotkey> {
    open_key_modal(parent, "Hotkey setting", current, topmost, true, false)
}

pub fn open_macro_key_dialog(parent: HWND, current_vk: u32, topmost: bool) -> Option<u32> {
    let cur = Hotkey {
        modifier: None,
        vk: current_vk,
    };
    open_key_modal(parent, "Pick key", cur, topmost, false, true).map(|hk| hk.vk)
}

fn open_key_modal(
    parent: HWND,
    title_str: &str,
    current: Hotkey,
    topmost: bool,
    allow_mouse_and_mods: bool,
    auto_start_capture: bool,
) -> Option<Hotkey> {
    let hinst = unsafe { GetModuleHandleW(std::ptr::null()) as HINSTANCE };
    let class_name = to_wide("StukachHotkeyDlg");

    HOTKEY_CLASS_REG.get_or_init(|| unsafe {
        let wc = WNDCLASSEXW {
            cbSize: size_of::<WNDCLASSEXW>() as u32,
            style: 0,
            lpfnWndProc: Some(hotkey_dlg_proc),
            cbClsExtra: 0,
            cbWndExtra: size_of::<isize>() as i32,
            hInstance: hinst,
            hIcon: std::ptr::null_mut(),
            hCursor: LoadCursorW(std::ptr::null_mut(), IDC_ARROW),
            hbrBackground: (COLOR_BTNFACE + 1) as _,
            lpszMenuName: std::ptr::null(),
            lpszClassName: class_name.as_ptr(),
            hIconSm: std::ptr::null_mut(),
        };
        RegisterClassExW(&wc);
    });

    let dpi = unsafe { GetDpiForWindow(parent) }.max(96);
    let dlg_cw = scale_px(284, dpi);
    let dlg_ch = scale_px(110, dpi);
    let style = WS_OVERLAPPED | WS_CAPTION | WS_SYSMENU;
    let ex_style = WS_EX_DLGMODALFRAME | if topmost { WS_EX_TOPMOST } else { 0 };

    let mut rc = RECT {
        left: 0,
        top: 0,
        right: dlg_cw,
        bottom: dlg_ch,
    };
    unsafe {
        AdjustWindowRectExForDpi(&mut rc, style, 0, ex_style, dpi);
    }
    let w = rc.right - rc.left;
    let h = rc.bottom - rc.top;

    let mut parent_rc = unsafe { std::mem::zeroed::<RECT>() };
    unsafe {
        GetWindowRect(parent, &mut parent_rc);
    }
    let x = parent_rc.left + ((parent_rc.right - parent_rc.left) - w) / 2;
    let y = parent_rc.top + ((parent_rc.bottom - parent_rc.top) - h) / 2;

    let title = to_wide(title_str);
    let font = create_ui_font(dpi);
    let mut dlg_state = HotkeyDlgState {
        btn_start: std::ptr::null_mut(),
        edit_key: std::ptr::null_mut(),
        btn_ok: std::ptr::null_mut(),
        capturing: auto_start_capture,
        allow_mouse_and_mods,
        pending_mod: None,
        candidate: current,
        previous: current,
        accepted: false,
        closed: false,
        font,
    };

    let dlg_hwnd = unsafe {
        CreateWindowExW(
            ex_style,
            class_name.as_ptr(),
            title.as_ptr(),
            style,
            x,
            y,
            w,
            h,
            parent,
            std::ptr::null_mut(),
            hinst,
            std::ptr::null(),
        )
    };
    if dlg_hwnd.is_null() {
        unsafe {
            DeleteObject(font as _);
        }
        return None;
    }

    dlg_state.btn_start = create_ctrl(
        dlg_hwnd,
        hinst,
        font,
        dpi,
        "BUTTON",
        if allow_mouse_and_mods {
            "Start / Stop"
        } else {
            "Change Key"
        },
        BS_PUSHBUTTON as u32 | WS_TABSTOP,
        0,
        14,
        14,
        120,
        32,
        ID_HK_BTN_START,
    );
    let init_label = if auto_start_capture {
        "Press key...".to_string()
    } else if allow_mouse_and_mods {
        format_hotkey(current)
    } else {
        vk_name(current.vk).unwrap_or_else(|| "SPACE".to_string())
    };
    dlg_state.edit_key = create_ctrl(
        dlg_hwnd,
        hinst,
        font,
        dpi,
        "EDIT",
        &init_label,
        ES_READONLY as u32 | ES_CENTER as u32,
        WS_EX_CLIENTEDGE,
        144,
        19,
        126,
        22,
        ID_HK_EDIT_KEY,
    );
    dlg_state.btn_ok = create_ctrl(
        dlg_hwnd,
        hinst,
        font,
        dpi,
        "BUTTON",
        "OK",
        BS_PUSHBUTTON as u32 | WS_TABSTOP,
        0,
        50,
        62,
        84,
        32,
        ID_HK_BTN_OK,
    );
    create_ctrl(
        dlg_hwnd,
        hinst,
        font,
        dpi,
        "BUTTON",
        "Cancel",
        BS_PUSHBUTTON as u32 | WS_TABSTOP,
        0,
        150,
        62,
        84,
        32,
        ID_HK_BTN_CANCEL,
    );

    if auto_start_capture {
        unsafe {
            EnableWindow(dlg_state.btn_start, 0);
            EnableWindow(dlg_state.btn_ok, 0);
        }
    }

    unsafe {
        SetWindowLongPtrW(dlg_hwnd, GWLP_USERDATA, &mut dlg_state as *mut _ as isize);
        EnableWindow(parent, 0);
        ShowWindow(dlg_hwnd, SW_SHOW);
        SetForegroundWindow(dlg_hwnd);

        let mut msg = std::mem::zeroed::<MSG>();
        let cancel_hwnd = GetDlgItem(dlg_hwnd, ID_HK_BTN_CANCEL);
        let mut swallow_lbutton_up = false;
        let mut swallow_rbutton_up = false;
        while !dlg_state.closed && GetMessageW(&mut msg, std::ptr::null_mut(), 0, 0) > 0 {
            if swallow_lbutton_up && msg.message == WM_LBUTTONUP {
                swallow_lbutton_up = false;
                continue;
            }
            if swallow_rbutton_up {
                if msg.message == WM_RBUTTONUP {
                    swallow_rbutton_up = false;
                    continue;
                }
                if msg.message == WM_CONTEXTMENU {
                    continue;
                }
            }
            if dlg_state.capturing {
                match msg.message {
                    WM_KEYDOWN | WM_SYSKEYDOWN => {
                        handle_capture_key(&mut dlg_state, msg.wParam as u32);
                        continue;
                    }
                    WM_KEYUP | WM_SYSKEYUP => {
                        if dlg_state.allow_mouse_and_mods
                            && normalize_modifier(msg.wParam as u32).is_some()
                        {
                            dlg_state.pending_mod = current_held_modifier();
                            let label = match dlg_state.pending_mod {
                                Some(m) => format!("{} + ...", m.label()),
                                None => "Press key/mouse...".to_string(),
                            };
                            set_window_text(dlg_state.edit_key, &label);
                        }
                        continue;
                    }
                    WM_LBUTTONDOWN if dlg_state.allow_mouse_and_mods && msg.hwnd != cancel_hwnd => {
                        handle_capture_mouse(&mut dlg_state, VK_LBUTTON as u32);
                        swallow_lbutton_up = true;
                        continue;
                    }
                    WM_RBUTTONDOWN if dlg_state.allow_mouse_and_mods => {
                        handle_capture_mouse(&mut dlg_state, VK_RBUTTON as u32);
                        swallow_rbutton_up = true;
                        continue;
                    }
                    WM_MBUTTONDOWN if dlg_state.allow_mouse_and_mods => {
                        handle_capture_mouse(&mut dlg_state, VK_MBUTTON as u32);
                        continue;
                    }
                    WM_XBUTTONDOWN if dlg_state.allow_mouse_and_mods => {
                        let xbtn = ((msg.wParam >> 16) & 0xFFFF) as u16;
                        if xbtn == 1 {
                            handle_capture_mouse(&mut dlg_state, VK_XBUTTON1 as u32);
                        } else if xbtn == 2 {
                            handle_capture_mouse(&mut dlg_state, VK_XBUTTON2 as u32);
                        }
                        continue;
                    }
                    _ => {}
                }
            } else if msg.message == WM_KEYDOWN && msg.wParam as u32 == VK_ESCAPE as u32 {
                dlg_state.closed = true;
                DestroyWindow(dlg_hwnd);
                break;
            }

            if IsDialogMessageW(dlg_hwnd, &msg) == 0 {
                TranslateMessage(&msg);
                DispatchMessageW(&msg);
            }
        }

        EnableWindow(parent, 1);
        SetForegroundWindow(parent);
        if !dlg_state.font.is_null() {
            DeleteObject(dlg_state.font as _);
        }
    }

    if dlg_state.accepted {
        Some(dlg_state.candidate)
    } else {
        None
    }
}

fn current_held_modifier() -> Option<Modifier> {
    let candidates = [Modifier::Ctrl, Modifier::Shift, Modifier::Alt];
    candidates
        .into_iter()
        .find(|&m| unsafe { (GetAsyncKeyState(m.vk()) as u16 & 0x8000) != 0 })
}

fn handle_capture_key(st: &mut HotkeyDlgState, vk: u32) {
    if vk == VK_ESCAPE as u32 {
        st.capturing = false;
        st.pending_mod = None;
        st.candidate = st.previous;
        set_window_text(st.edit_key, &format_hotkey(st.previous));
        unsafe {
            EnableWindow(st.btn_start, 1);
            EnableWindow(st.btn_ok, 1);
        }
        return;
    }
    if let Some(m) = normalize_modifier(vk) {
        if st.allow_mouse_and_mods {
            st.pending_mod = Some(m);
            set_window_text(st.edit_key, &format!("{} + ...", m.label()));
        } else {
            finish_capture(
                st,
                Hotkey {
                    modifier: None,
                    vk: m.vk() as u32,
                },
            );
        }
        return;
    }
    if is_supported_key(vk) && (st.allow_mouse_and_mods || !is_mouse_vk(vk)) {
        let modifier = if st.allow_mouse_and_mods {
            current_held_modifier().or(st.pending_mod)
        } else {
            None
        };
        finish_capture(st, Hotkey { modifier, vk });
    }
}

fn handle_capture_mouse(st: &mut HotkeyDlgState, vk: u32) {
    let modifier = current_held_modifier().or(st.pending_mod);
    finish_capture(st, Hotkey { modifier, vk });
}

fn finish_capture(st: &mut HotkeyDlgState, hk: Hotkey) {
    st.capturing = false;
    st.pending_mod = None;
    st.candidate = hk;
    st.previous = hk;
    let label = if st.allow_mouse_and_mods {
        format_hotkey(hk)
    } else {
        vk_name(hk.vk).unwrap_or_else(|| format!("VK_{:#X}", hk.vk))
    };
    set_window_text(st.edit_key, &label);
    unsafe {
        EnableWindow(st.btn_start, 1);
        EnableWindow(st.btn_ok, 1);
    }
}

unsafe extern "system" fn hotkey_dlg_proc(
    hwnd: HWND,
    msg: u32,
    wparam: WPARAM,
    lparam: LPARAM,
) -> LRESULT {
    let ptr = unsafe { GetWindowLongPtrW(hwnd, GWLP_USERDATA) as *mut HotkeyDlgState };
    if ptr.is_null() {
        return unsafe { DefWindowProcW(hwnd, msg, wparam, lparam) };
    }
    let st = unsafe { &mut *ptr };

    match msg {
        WM_COMMAND => {
            let id = (wparam & 0xFFFF) as i32;
            let code = ((wparam >> 16) & 0xFFFF) as u32;
            if code == 0 {
                match id {
                    ID_HK_BTN_START => {
                        st.capturing = true;
                        st.pending_mod = None;
                        let msg_txt = if st.allow_mouse_and_mods {
                            "Press key/mouse..."
                        } else {
                            "Press key..."
                        };
                        set_window_text(st.edit_key, msg_txt);
                        unsafe {
                            EnableWindow(st.btn_start, 0);
                            EnableWindow(st.btn_ok, 0);
                        }
                    }
                    ID_HK_BTN_OK => {
                        st.accepted = true;
                        st.closed = true;
                        unsafe {
                            DestroyWindow(hwnd);
                        }
                    }
                    ID_HK_BTN_CANCEL => {
                        st.accepted = false;
                        st.closed = true;
                        unsafe {
                            DestroyWindow(hwnd);
                        }
                    }
                    _ => {}
                }
            }
            0
        }
        WM_CLOSE => {
            st.accepted = false;
            st.closed = true;
            unsafe {
                DestroyWindow(hwnd);
            }
            0
        }
        _ => unsafe { DefWindowProcW(hwnd, msg, wparam, lparam) },
    }
}
