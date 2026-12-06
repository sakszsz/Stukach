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
    BN_CLICKED, BS_PUSHBUTTON, CreateWindowExW, DefWindowProcW, DestroyWindow, DispatchMessageW,
    ES_CENTER, ES_READONLY, GetDlgItem, GetMessageW, GetWindowLongPtrW, GetWindowRect,
    GWLP_USERDATA, IDC_ARROW, IsDialogMessageW, IsWindow, LoadCursorW, MSG, RegisterClassExW,
    SW_SHOW, SetForegroundWindow, SetWindowLongPtrW, ShowWindow, TranslateMessage, WM_CLOSE,
    WM_COMMAND, WM_CONTEXTMENU, WM_KEYDOWN, WM_KEYUP, WM_LBUTTONDOWN, WM_LBUTTONUP,
    WM_MBUTTONDOWN, WM_RBUTTONDOWN, WM_RBUTTONUP, WM_SYSKEYDOWN, WM_SYSKEYUP, WM_XBUTTONDOWN,
    WNDCLASSEXW, WS_CAPTION, WS_EX_CLIENTEDGE, WS_EX_DLGMODALFRAME, WS_EX_TOPMOST, WS_GROUP,
    WS_OVERLAPPED, WS_SYSMENU, WS_TABSTOP,
};

use crate::config::{Hotkey, KEY_MOD_ALT, KEY_MOD_CTRL, KEY_MOD_SHIFT, Modifier, SwitchBindMode};
use crate::hotkey::{
    current_key_mods, format_hotkey_opt, format_key_combo, is_mouse_vk, is_supported_key,
    normalize_modifier,
};
use crate::ui::controls::{UiFactory, is_checked, set_check, set_enabled};
use crate::win_util::{create_ui_font, scale_px, set_window_text, show_error, to_wide};

const ID_HK_BTN_START: i32 = 601;
const ID_HK_EDIT_KEY: i32 = 602;
const ID_HK_BTN_OK: i32 = 603;
const ID_HK_BTN_CANCEL: i32 = 604;
const ID_HK_BTN_CLEAR: i32 = 605;

const ID_HS_BTN_PROF_SET: i32 = 610;
const ID_HS_BTN_PROF_CLR: i32 = 611;
const ID_HS_EDIT_PROF: i32 = 612;
const ID_HS_BTN_STOP_SET: i32 = 613;
const ID_HS_BTN_STOP_CLR: i32 = 614;
const ID_HS_EDIT_STOP: i32 = 615;
const ID_HS_RADIO_DIRECT: i32 = 616;
const ID_HS_RADIO_STOP_FIRST: i32 = 617;
const ID_HS_BTN_OK: i32 = 618;
const ID_HS_BTN_CANCEL: i32 = 619;

static HOTKEY_CLASS_REG: OnceLock<()> = OnceLock::new();
static HOTKEY_SETTINGS_CLASS_REG: OnceLock<()> = OnceLock::new();

#[derive(Clone, Copy)]
struct KeyCandidate {
    present: bool,
    vk: u32,
    hotkey_mod: Option<Modifier>,
    combo_mods: u8,
}

struct HotkeyDlgState {
    btn_start: HWND,
    btn_clear: HWND,
    edit_key: HWND,
    btn_ok: HWND,
    capturing: bool,
    allow_mouse: bool,
    pending_hotkey_mod: Option<Modifier>,
    pending_combo_mods: u8,
    candidate: KeyCandidate,
    previous: KeyCandidate,
    accepted: bool,
    closed: bool,
    font: HFONT,
}

pub struct HotkeySettingsResult {
    pub profile_hotkey: Option<Hotkey>,
    pub stop_hotkey: Option<Hotkey>,
    pub switch_mode: SwitchBindMode,
}

struct HotkeySettingsState {
    hwnd: HWND,
    has_profile: bool,
    profile_hotkey: Option<Hotkey>,
    stop_hotkey: Option<Hotkey>,
    switch_mode: SwitchBindMode,
    other_profile_hotkeys: Vec<(String, Hotkey)>,
    topmost: bool,
    edit_prof: HWND,
    edit_stop: HWND,
    radio_direct: HWND,
    radio_stop_first: HWND,
    accepted: bool,
    closed: bool,
    font: HFONT,
}

pub fn open_hotkey_dialog(
    parent: HWND,
    title: &str,
    current: Option<Hotkey>,
    allow_clear: bool,
    topmost: bool,
) -> Option<Option<Hotkey>> {
    let init = match current {
        Some(h) => KeyCandidate {
            present: true,
            vk: h.vk,
            hotkey_mod: h.modifier,
            combo_mods: 0,
        },
        None => KeyCandidate {
            present: false,
            vk: 0,
            hotkey_mod: None,
            combo_mods: 0,
        },
    };
    open_key_modal(parent, title, init, topmost, true, allow_clear, true).map(|c| {
        if c.present {
            Some(Hotkey {
                modifier: c.hotkey_mod,
                vk: c.vk,
            })
        } else {
            None
        }
    })
}

pub fn open_macro_key_dialog(
    parent: HWND,
    current_vk: u32,
    current_mods: u8,
    topmost: bool,
) -> Option<(u32, u8)> {
    let init = KeyCandidate {
        present: true,
        vk: current_vk,
        hotkey_mod: None,
        combo_mods: current_mods & 0x07,
    };
    open_key_modal(parent, "Pick key", init, topmost, false, false, true)
        .map(|c| (c.vk, c.combo_mods))
}

pub fn open_hotkey_settings_dialog(
    parent: HWND,
    profile_name: Option<&str>,
    profile_hotkey: Option<Hotkey>,
    stop_hotkey: Option<Hotkey>,
    switch_mode: SwitchBindMode,
    other_profile_hotkeys: &[(String, Hotkey)],
    topmost: bool,
) -> Option<HotkeySettingsResult> {
    let hinst = unsafe { GetModuleHandleW(std::ptr::null()) as HINSTANCE };
    let class_name = to_wide("StukachHotkeySettingsDlg");

    HOTKEY_SETTINGS_CLASS_REG.get_or_init(|| unsafe {
        let wc = WNDCLASSEXW {
            cbSize: size_of::<WNDCLASSEXW>() as u32,
            style: 0,
            lpfnWndProc: Some(hotkey_settings_dlg_proc),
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
    let dlg_cw = scale_px(404, dpi);
    let dlg_ch = scale_px(244, dpi);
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

    let font = create_ui_font(dpi);
    let mut dlg_st = HotkeySettingsState {
        hwnd: std::ptr::null_mut(),
        has_profile: profile_name.is_some(),
        profile_hotkey,
        stop_hotkey,
        switch_mode,
        other_profile_hotkeys: other_profile_hotkeys.to_vec(),
        topmost,
        edit_prof: std::ptr::null_mut(),
        edit_stop: std::ptr::null_mut(),
        radio_direct: std::ptr::null_mut(),
        radio_stop_first: std::ptr::null_mut(),
        accepted: false,
        closed: false,
        font,
    };

    let title = to_wide("Hotkey Settings");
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
    dlg_st.hwnd = dlg_hwnd;

    let ui = UiFactory::new(dlg_hwnd, hinst, font, dpi);
    let prof_lbl = match profile_name {
        Some(n) => format!("Profile ({n}):"),
        None => "Profile bind:".to_string(),
    };
    ui.label(&prof_lbl, (14, 16, 134, 18));
    dlg_st.edit_prof = ui.ctrl(
        "EDIT",
        &if dlg_st.has_profile {
            format_hotkey_opt(profile_hotkey)
        } else {
            "(select a profile tab)".to_string()
        },
        ES_READONLY as u32 | ES_CENTER as u32,
        WS_EX_CLIENTEDGE,
        (152, 13, 108, 22),
        ID_HS_EDIT_PROF,
    );
    let btn_prof_set = ui.ctrl(
        "BUTTON",
        "Set...",
        BS_PUSHBUTTON as u32 | WS_TABSTOP,
        0,
        (266, 12, 64, 24),
        ID_HS_BTN_PROF_SET,
    );
    let btn_prof_clr = ui.ctrl(
        "BUTTON",
        "Clear",
        BS_PUSHBUTTON as u32 | WS_TABSTOP,
        0,
        (334, 12, 56, 24),
        ID_HS_BTN_PROF_CLR,
    );
    set_enabled(btn_prof_set, dlg_st.has_profile);
    set_enabled(btn_prof_clr, dlg_st.has_profile);

    ui.label("Global Stop bind:", (14, 50, 134, 18));
    dlg_st.edit_stop = ui.ctrl(
        "EDIT",
        &format_hotkey_opt(stop_hotkey),
        ES_READONLY as u32 | ES_CENTER as u32,
        WS_EX_CLIENTEDGE,
        (152, 47, 108, 22),
        ID_HS_EDIT_STOP,
    );
    ui.ctrl(
        "BUTTON",
        "Set...",
        BS_PUSHBUTTON as u32 | WS_TABSTOP,
        0,
        (266, 46, 64, 24),
        ID_HS_BTN_STOP_SET,
    );
    ui.ctrl(
        "BUTTON",
        "Clear",
        BS_PUSHBUTTON as u32 | WS_TABSTOP,
        0,
        (334, 46, 56, 24),
        ID_HS_BTN_STOP_CLR,
    );

    ui.groupbox("When pressing another profile's bind while running", (14, 84, 376, 102));
    dlg_st.radio_direct = ui.radio(
        "Direct switch: immediately stop active && start pressed profile",
        true,
        (24, 110, 356, 20),
        ID_HS_RADIO_DIRECT,
    );
    dlg_st.radio_stop_first = ui.radio(
        "Stop first: must press Global Stop (or active bind) before switching",
        false,
        (24, 142, 356, 28),
        ID_HS_RADIO_STOP_FIRST,
    );
    set_check(dlg_st.radio_direct, switch_mode == SwitchBindMode::DirectSwitch);
    set_check(
        dlg_st.radio_stop_first,
        switch_mode == SwitchBindMode::RequireStopFirst,
    );

    ui.ctrl(
        "BUTTON",
        "OK",
        BS_PUSHBUTTON as u32 | WS_GROUP | WS_TABSTOP,
        0,
        (110, 202, 86, 28),
        ID_HS_BTN_OK,
    );
    ui.ctrl(
        "BUTTON",
        "Cancel",
        BS_PUSHBUTTON as u32 | WS_TABSTOP,
        0,
        (208, 202, 86, 28),
        ID_HS_BTN_CANCEL,
    );

    unsafe {
        SetWindowLongPtrW(dlg_hwnd, GWLP_USERDATA, &mut dlg_st as *mut _ as isize);
        EnableWindow(parent, 0);
        ShowWindow(dlg_hwnd, SW_SHOW);
        SetForegroundWindow(dlg_hwnd);

        let mut msg = std::mem::zeroed::<MSG>();
        while !dlg_st.closed && GetMessageW(&mut msg, std::ptr::null_mut(), 0, 0) > 0 {
            if msg.message == WM_KEYDOWN && msg.wParam as u32 == VK_ESCAPE as u32 {
                dlg_st.closed = true;
                DestroyWindow(dlg_hwnd);
                break;
            }
            if IsDialogMessageW(dlg_hwnd, &msg) == 0 {
                TranslateMessage(&msg);
                DispatchMessageW(&msg);
            }
        }

        if IsWindow(dlg_hwnd) != 0 {
            SetWindowLongPtrW(dlg_hwnd, GWLP_USERDATA, 0);
            DestroyWindow(dlg_hwnd);
        }
        EnableWindow(parent, 1);
        SetForegroundWindow(parent);
        if !dlg_st.font.is_null() {
            DeleteObject(dlg_st.font as _);
        }
    }

    if dlg_st.accepted {
        Some(HotkeySettingsResult {
            profile_hotkey: dlg_st.profile_hotkey,
            stop_hotkey: dlg_st.stop_hotkey,
            switch_mode: dlg_st.switch_mode,
        })
    } else {
        None
    }
}

unsafe extern "system" fn hotkey_settings_dlg_proc(
    hwnd: HWND,
    msg: u32,
    wparam: WPARAM,
    lparam: LPARAM,
) -> LRESULT {
    let ptr = unsafe { GetWindowLongPtrW(hwnd, GWLP_USERDATA) as *mut HotkeySettingsState };
    if ptr.is_null() {
        return unsafe { DefWindowProcW(hwnd, msg, wparam, lparam) };
    }
    let st = unsafe { &mut *ptr };

    match msg {
        WM_COMMAND => {
            let id = (wparam & 0xFFFF) as i32;
            let code = ((wparam >> 16) & 0xFFFF) as u32;
            if code == BN_CLICKED {
                match id {
                    ID_HS_BTN_PROF_SET => {
                        if let Some(res) = open_hotkey_dialog(
                            st.hwnd,
                            "Profile Hotkey",
                            st.profile_hotkey,
                            true,
                            st.topmost,
                        ) {
                            st.profile_hotkey = res;
                            set_window_text(st.edit_prof, &format_hotkey_opt(res));
                        }
                    }
                    ID_HS_BTN_PROF_CLR => {
                        st.profile_hotkey = None;
                        set_window_text(st.edit_prof, "None");
                    }
                    ID_HS_BTN_STOP_SET => {
                        if let Some(res) = open_hotkey_dialog(
                            st.hwnd,
                            "Global Stop Hotkey",
                            st.stop_hotkey,
                            true,
                            st.topmost,
                        ) {
                            st.stop_hotkey = res;
                            set_window_text(st.edit_stop, &format_hotkey_opt(res));
                        }
                    }
                    ID_HS_BTN_STOP_CLR => {
                        st.stop_hotkey = None;
                        set_window_text(st.edit_stop, "None");
                    }
                    ID_HS_BTN_OK => {
                        if let (Some(ph), Some(sh)) = (st.profile_hotkey, st.stop_hotkey)
                            && st.has_profile
                            && ph == sh
                        {
                            show_error(
                                hwnd,
                                "Hotkey Conflict",
                                "Profile bind and Global Stop bind cannot use the same key.",
                            );
                            return 0;
                        }
                        if st.has_profile
                            && let Some(ph) = st.profile_hotkey
                            && let Some((other_name, _)) =
                                st.other_profile_hotkeys.iter().find(|(_, hk)| *hk == ph)
                        {
                            show_error(
                                hwnd,
                                "Hotkey Conflict",
                                &format!(
                                    "That hotkey is already assigned to profile '{other_name}'."
                                ),
                            );
                            return 0;
                        }
                        if let Some(sh) = st.stop_hotkey
                            && let Some((other_name, _)) =
                                st.other_profile_hotkeys.iter().find(|(_, hk)| *hk == sh)
                        {
                            show_error(
                                hwnd,
                                "Hotkey Conflict",
                                &format!(
                                    "Global Stop hotkey conflicts with profile '{other_name}'."
                                ),
                            );
                            return 0;
                        }
                        st.switch_mode = if is_checked(st.radio_stop_first) {
                            SwitchBindMode::RequireStopFirst
                        } else {
                            SwitchBindMode::DirectSwitch
                        };
                        st.accepted = true;
                        st.closed = true;
                        unsafe {
                            SetWindowLongPtrW(hwnd, GWLP_USERDATA, 0);
                            DestroyWindow(hwnd);
                        }
                    }
                    ID_HS_BTN_CANCEL => {
                        st.accepted = false;
                        st.closed = true;
                        unsafe {
                            SetWindowLongPtrW(hwnd, GWLP_USERDATA, 0);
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
                SetWindowLongPtrW(hwnd, GWLP_USERDATA, 0);
                DestroyWindow(hwnd);
            }
            0
        }
        _ => unsafe { DefWindowProcW(hwnd, msg, wparam, lparam) },
    }
}

fn format_candidate(c: KeyCandidate, allow_mouse: bool) -> String {
    if !c.present {
        return "None".to_string();
    }
    if allow_mouse {
        format_hotkey_opt(Some(Hotkey {
            modifier: c.hotkey_mod,
            vk: c.vk,
        }))
    } else {
        format_key_combo(c.combo_mods, c.vk)
    }
}

fn format_pending_mods(mods: u8) -> String {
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
    format!("{} + ...", parts.join(" + "))
}

fn open_key_modal(
    parent: HWND,
    title_str: &str,
    current: KeyCandidate,
    topmost: bool,
    allow_mouse: bool,
    allow_clear: bool,
    auto_start_capture: bool,
) -> Option<KeyCandidate> {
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
    let dlg_cw = scale_px(if allow_clear { 318 } else { 284 }, dpi);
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
        btn_clear: std::ptr::null_mut(),
        edit_key: std::ptr::null_mut(),
        btn_ok: std::ptr::null_mut(),
        capturing: auto_start_capture,
        allow_mouse,
        pending_hotkey_mod: None,
        pending_combo_mods: 0,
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

    let ui = UiFactory::new(dlg_hwnd, hinst, font, dpi);
    dlg_state.btn_start = ui.ctrl(
        "BUTTON",
        if allow_mouse {
            "Bind Key"
        } else {
            "Change Key"
        },
        BS_PUSHBUTTON as u32 | WS_TABSTOP,
        0,
        (14, 14, 114, 32),
        ID_HK_BTN_START,
    );
    let init_label = if auto_start_capture {
        if allow_mouse {
            "Press key/mouse...".to_string()
        } else {
            "Press key...".to_string()
        }
    } else {
        format_candidate(current, allow_mouse)
    };
    dlg_state.edit_key = ui.ctrl(
        "EDIT",
        &init_label,
        ES_READONLY as u32 | ES_CENTER as u32,
        WS_EX_CLIENTEDGE,
        (136, 19, if allow_clear { 166 } else { 134 }, 22),
        ID_HK_EDIT_KEY,
    );

    if allow_clear {
        dlg_state.btn_ok = ui.ctrl(
            "BUTTON",
            "OK",
            BS_PUSHBUTTON as u32 | WS_TABSTOP,
            0,
            (22, 62, 84, 32),
            ID_HK_BTN_OK,
        );
        dlg_state.btn_clear = ui.ctrl(
            "BUTTON",
            "Clear",
            BS_PUSHBUTTON as u32 | WS_TABSTOP,
            0,
            (116, 62, 84, 32),
            ID_HK_BTN_CLEAR,
        );
        ui.ctrl(
            "BUTTON",
            "Cancel",
            BS_PUSHBUTTON as u32 | WS_TABSTOP,
            0,
            (210, 62, 84, 32),
            ID_HK_BTN_CANCEL,
        );
    } else {
        dlg_state.btn_ok = ui.ctrl(
            "BUTTON",
            "OK",
            BS_PUSHBUTTON as u32 | WS_TABSTOP,
            0,
            (50, 62, 84, 32),
            ID_HK_BTN_OK,
        );
        ui.ctrl(
            "BUTTON",
            "Cancel",
            BS_PUSHBUTTON as u32 | WS_TABSTOP,
            0,
            (150, 62, 84, 32),
            ID_HK_BTN_CANCEL,
        );
    }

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
        let clear_hwnd = GetDlgItem(dlg_hwnd, ID_HK_BTN_CLEAR);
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
                        if normalize_modifier(msg.wParam as u32).is_some() {
                            if dlg_state.allow_mouse {
                                dlg_state.pending_hotkey_mod = current_held_modifier();
                                let label = match dlg_state.pending_hotkey_mod {
                                    Some(m) => format!("{} + ...", m.label()),
                                    None => "Press key/mouse...".to_string(),
                                };
                                set_window_text(dlg_state.edit_key, &label);
                            } else {
                                dlg_state.pending_combo_mods = current_key_mods();
                                let label = if dlg_state.pending_combo_mods != 0 {
                                    format_pending_mods(dlg_state.pending_combo_mods)
                                } else {
                                    "Press key...".to_string()
                                };
                                set_window_text(dlg_state.edit_key, &label);
                            }
                        }
                        continue;
                    }
                    WM_LBUTTONDOWN
                        if dlg_state.allow_mouse
                            && msg.hwnd != cancel_hwnd
                            && (clear_hwnd.is_null() || msg.hwnd != clear_hwnd) =>
                    {
                        handle_capture_mouse(&mut dlg_state, VK_LBUTTON as u32);
                        swallow_lbutton_up = true;
                        continue;
                    }
                    WM_RBUTTONDOWN if dlg_state.allow_mouse => {
                        handle_capture_mouse(&mut dlg_state, VK_RBUTTON as u32);
                        swallow_rbutton_up = true;
                        continue;
                    }
                    WM_MBUTTONDOWN if dlg_state.allow_mouse => {
                        handle_capture_mouse(&mut dlg_state, VK_MBUTTON as u32);
                        continue;
                    }
                    WM_XBUTTONDOWN if dlg_state.allow_mouse => {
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

        if IsWindow(dlg_hwnd) != 0 {
            SetWindowLongPtrW(dlg_hwnd, GWLP_USERDATA, 0);
            DestroyWindow(dlg_hwnd);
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
        st.pending_hotkey_mod = None;
        st.pending_combo_mods = 0;
        st.candidate = st.previous;
        set_window_text(
            st.edit_key,
            &format_candidate(st.previous, st.allow_mouse),
        );
        unsafe {
            EnableWindow(st.btn_start, 1);
            EnableWindow(st.btn_ok, 1);
        }
        return;
    }
    if let Some(m) = normalize_modifier(vk) {
        if st.allow_mouse {
            st.pending_hotkey_mod = Some(m);
            set_window_text(st.edit_key, &format!("{} + ...", m.label()));
        } else {
            let bit = match m {
                Modifier::Ctrl => KEY_MOD_CTRL,
                Modifier::Shift => KEY_MOD_SHIFT,
                Modifier::Alt => KEY_MOD_ALT,
            };
            st.pending_combo_mods = current_key_mods() | bit;
            set_window_text(st.edit_key, &format_pending_mods(st.pending_combo_mods));
        }
        return;
    }
    if is_supported_key(vk) && (st.allow_mouse || !is_mouse_vk(vk)) {
        if st.allow_mouse {
            let modifier = current_held_modifier().or(st.pending_hotkey_mod);
            finish_capture(
                st,
                KeyCandidate {
                    present: true,
                    vk,
                    hotkey_mod: modifier,
                    combo_mods: 0,
                },
            );
        } else {
            let held = current_key_mods();
            let combo_mods = if held != 0 { held } else { st.pending_combo_mods };
            finish_capture(
                st,
                KeyCandidate {
                    present: true,
                    vk,
                    hotkey_mod: None,
                    combo_mods,
                },
            );
        }
    }
}

fn handle_capture_mouse(st: &mut HotkeyDlgState, vk: u32) {
    let modifier = current_held_modifier().or(st.pending_hotkey_mod);
    finish_capture(
        st,
        KeyCandidate {
            present: true,
            vk,
            hotkey_mod: modifier,
            combo_mods: 0,
        },
    );
}

fn finish_capture(st: &mut HotkeyDlgState, cand: KeyCandidate) {
    st.capturing = false;
    st.pending_hotkey_mod = None;
    st.pending_combo_mods = 0;
    st.candidate = cand;
    st.previous = cand;
    set_window_text(st.edit_key, &format_candidate(cand, st.allow_mouse));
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
                        st.pending_hotkey_mod = None;
                        st.pending_combo_mods = 0;
                        let msg_txt = if st.allow_mouse {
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
                    ID_HK_BTN_CLEAR => {
                        let empty = KeyCandidate {
                            present: false,
                            vk: 0,
                            hotkey_mod: None,
                            combo_mods: 0,
                        };
                        finish_capture(st, empty);
                    }
                    ID_HK_BTN_OK => {
                        st.accepted = true;
                        st.closed = true;
                        unsafe {
                            SetWindowLongPtrW(hwnd, GWLP_USERDATA, 0);
                            DestroyWindow(hwnd);
                        }
                    }
                    ID_HK_BTN_CANCEL => {
                        st.accepted = false;
                        st.closed = true;
                        unsafe {
                            SetWindowLongPtrW(hwnd, GWLP_USERDATA, 0);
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
                SetWindowLongPtrW(hwnd, GWLP_USERDATA, 0);
                DestroyWindow(hwnd);
            }
            0
        }
        _ => unsafe { DefWindowProcW(hwnd, msg, wparam, lparam) },
    }
}
