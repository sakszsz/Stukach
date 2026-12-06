use std::mem::size_of;
use std::sync::OnceLock;
use windows_sys::Win32::Foundation::{HINSTANCE, HWND, LPARAM, LRESULT, RECT, WPARAM};
use windows_sys::Win32::Graphics::Gdi::{COLOR_BTNFACE, DeleteObject, HFONT};
use windows_sys::Win32::System::LibraryLoader::GetModuleHandleW;
use windows_sys::Win32::UI::HiDpi::{AdjustWindowRectExForDpi, GetDpiForWindow};
use windows_sys::Win32::UI::Input::KeyboardAndMouse::{EnableWindow, SetFocus, VK_ESCAPE};
use windows_sys::Win32::UI::WindowsAndMessaging::{
    BS_DEFPUSHBUTTON, BS_PUSHBUTTON, CreateWindowExW, DefWindowProcW, DestroyWindow,
    DispatchMessageW, ES_AUTOVSCROLL, ES_MULTILINE, ES_WANTRETURN, GetMessageW, GetWindowLongPtrW,
    GetWindowRect, GWLP_USERDATA, IDC_ARROW, IsDialogMessageW, IsWindow, LoadCursorW, MSG,
    RegisterClassExW, SW_SHOW, SetForegroundWindow, SetWindowLongPtrW, ShowWindow,
    TranslateMessage, WM_CLOSE, WM_COMMAND, WM_KEYDOWN, WNDCLASSEXW, WS_CAPTION,
    WS_EX_CLIENTEDGE, WS_EX_DLGMODALFRAME, WS_EX_TOPMOST, WS_OVERLAPPED, WS_SYSMENU, WS_TABSTOP,
    WS_VSCROLL,
};

use crate::config::default_guide_text;
use crate::ui::controls::UiFactory;
use crate::win_util::{create_ui_font, get_window_text, scale_px, set_window_text, to_wide};

const ID_GUIDE_EDIT: i32 = 801;
const ID_GUIDE_RESET: i32 = 802;
const ID_GUIDE_SAVE: i32 = 803;
const ID_GUIDE_CANCEL: i32 = 804;

static GUIDE_CLASS_REG: OnceLock<()> = OnceLock::new();

struct GuideDlgState {
    edit: HWND,
    accepted: bool,
    closed: bool,
    font: HFONT,
}

pub fn open_guide_dialog(parent: HWND, current_text: &str, topmost: bool) -> Option<String> {
    let hinst = unsafe { GetModuleHandleW(std::ptr::null()) as HINSTANCE };
    let class_name = to_wide("StukachGuideDlg");

    GUIDE_CLASS_REG.get_or_init(|| unsafe {
        let wc = WNDCLASSEXW {
            cbSize: size_of::<WNDCLASSEXW>() as u32,
            style: 0,
            lpfnWndProc: Some(guide_dlg_proc),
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
    let dlg_cw = scale_px(540, dpi);
    let dlg_ch = scale_px(516, dpi);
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

    let title = to_wide("Feature Guide (?)");
    let font = create_ui_font(dpi);
    let mut dlg_state = GuideDlgState {
        edit: std::ptr::null_mut(),
        accepted: false,
        closed: false,
        font,
    };

    let dlg = unsafe {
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
    if dlg.is_null() {
        if !font.is_null() {
            unsafe {
                DeleteObject(font as _);
            }
        }
        return None;
    }

    let ui = UiFactory::new(dlg, hinst, font, dpi);
    let edit = ui.ctrl(
        "EDIT",
        current_text,
        ES_MULTILINE as u32 | ES_AUTOVSCROLL as u32 | ES_WANTRETURN as u32 | WS_VSCROLL | WS_TABSTOP,
        WS_EX_CLIENTEDGE,
        (10, 10, 520, 460),
        ID_GUIDE_EDIT,
    );
    dlg_state.edit = edit;

    ui.ctrl(
        "BUTTON",
        "Reset Default",
        BS_PUSHBUTTON as u32 | WS_TABSTOP,
        0,
        (10, 480, 110, 26),
        ID_GUIDE_RESET,
    );
    let btn_save = ui.ctrl(
        "BUTTON",
        "Apply",
        BS_DEFPUSHBUTTON as u32 | WS_TABSTOP,
        0,
        (352, 480, 86, 26),
        ID_GUIDE_SAVE,
    );
    ui.ctrl(
        "BUTTON",
        "Cancel",
        BS_PUSHBUTTON as u32 | WS_TABSTOP,
        0,
        (444, 480, 86, 26),
        ID_GUIDE_CANCEL,
    );

    let mut result_text: Option<String> = None;

    unsafe {
        SetWindowLongPtrW(dlg, GWLP_USERDATA, &mut dlg_state as *mut _ as isize);
        EnableWindow(parent, 0);
        ShowWindow(dlg, SW_SHOW);
        SetForegroundWindow(dlg);
        SetFocus(btn_save);

        let mut msg = std::mem::zeroed::<MSG>();
        while !dlg_state.closed && GetMessageW(&mut msg, std::ptr::null_mut(), 0, 0) > 0 {
            if msg.message == WM_KEYDOWN && msg.wParam as u32 == VK_ESCAPE as u32 {
                dlg_state.accepted = false;
                dlg_state.closed = true;
                break;
            }
            if IsDialogMessageW(dlg, &msg) == 0 {
                TranslateMessage(&msg);
                DispatchMessageW(&msg);
            }
        }

        if dlg_state.accepted && IsWindow(edit) != 0 {
            result_text = Some(get_window_text(edit));
        }
        if IsWindow(dlg) != 0 {
            SetWindowLongPtrW(dlg, GWLP_USERDATA, 0);
            DestroyWindow(dlg);
        }
        EnableWindow(parent, 1);
        SetForegroundWindow(parent);
        if !dlg_state.font.is_null() {
            DeleteObject(dlg_state.font as _);
        }
    }

    result_text
}

unsafe extern "system" fn guide_dlg_proc(
    hwnd: HWND,
    msg: u32,
    wparam: WPARAM,
    lparam: LPARAM,
) -> LRESULT {
    let ptr = unsafe { GetWindowLongPtrW(hwnd, GWLP_USERDATA) as *mut GuideDlgState };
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
                    ID_GUIDE_RESET => {
                        set_window_text(st.edit, &default_guide_text());
                    }
                    ID_GUIDE_SAVE => {
                        st.accepted = true;
                        st.closed = true;
                    }
                    ID_GUIDE_CANCEL | 2 => {
                        st.accepted = false;
                        st.closed = true;
                    }
                    _ => {}
                }
            }
            0
        }
        WM_CLOSE => {
            st.accepted = false;
            st.closed = true;
            0
        }
        _ => unsafe { DefWindowProcW(hwnd, msg, wparam, lparam) },
    }
}
