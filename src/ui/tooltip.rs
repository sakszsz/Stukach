use std::mem::size_of;
use std::sync::OnceLock;
use windows_sys::Win32::Foundation::{HINSTANCE, HWND, LPARAM, LRESULT, RECT, WPARAM};
use windows_sys::Win32::Graphics::Gdi::{COLOR_BTNFACE, DeleteObject, HFONT};
use windows_sys::Win32::System::LibraryLoader::GetModuleHandleW;
use windows_sys::Win32::UI::Controls::{
    TOOLTIPS_CLASSW, TTDT_AUTOPOP, TTDT_INITIAL, TTF_IDISHWND, TTF_SUBCLASS, TTM_ADDTOOLW,
    TTM_SETDELAYTIME, TTM_SETMAXTIPWIDTH, TTS_ALWAYSTIP, TTS_NOPREFIX, TTTOOLINFOW,
};
use windows_sys::Win32::UI::HiDpi::{AdjustWindowRectExForDpi, GetDpiForWindow};
use windows_sys::Win32::UI::Input::KeyboardAndMouse::{EnableWindow, SetFocus, VK_ESCAPE};
use windows_sys::Win32::UI::WindowsAndMessaging::{
    BS_DEFPUSHBUTTON, CW_USEDEFAULT, CreateWindowExW, DefWindowProcW, DestroyWindow,
    DispatchMessageW, ES_AUTOVSCROLL, ES_MULTILINE, ES_READONLY, GetMessageW, GetParent,
    GetWindowLongPtrW, GetWindowRect, GWLP_USERDATA, IDC_ARROW, IsDialogMessageW, IsWindow,
    LoadCursorW, MSG, RegisterClassExW, SW_SHOW, SendMessageW, SetForegroundWindow,
    SetWindowLongPtrW, ShowWindow, TranslateMessage, WM_CLOSE, WM_COMMAND, WM_KEYDOWN,
    WNDCLASSEXW, WS_CAPTION, WS_EX_CLIENTEDGE, WS_EX_DLGMODALFRAME, WS_EX_TOPMOST, WS_OVERLAPPED,
    WS_POPUP, WS_SYSMENU, WS_TABSTOP, WS_VSCROLL,
};

use crate::ui::controls::create_ctrl;
use crate::win_util::{create_ui_font, scale_px, to_wide};

const ID_HELP_EDIT: i32 = 801;
const ID_HELP_CLOSE: i32 = 802;

static HELP_CLASS_REG: OnceLock<()> = OnceLock::new();

pub struct TooltipManager {
    hwnd: HWND,
}

impl TooltipManager {
    pub fn new(owner: HWND, hinst: HINSTANCE, dpi: u32) -> Self {
        let hwnd = unsafe {
            let tt = CreateWindowExW(
                WS_EX_TOPMOST,
                TOOLTIPS_CLASSW,
                std::ptr::null(),
                WS_POPUP | TTS_NOPREFIX | TTS_ALWAYSTIP,
                CW_USEDEFAULT,
                CW_USEDEFAULT,
                CW_USEDEFAULT,
                CW_USEDEFAULT,
                owner,
                std::ptr::null_mut(),
                hinst,
                std::ptr::null(),
            );
            if !tt.is_null() {
                SendMessageW(tt, TTM_SETMAXTIPWIDTH, 0, scale_px(300, dpi) as LPARAM);
                SendMessageW(tt, TTM_SETDELAYTIME, TTDT_INITIAL as WPARAM, 450);
                SendMessageW(tt, TTM_SETDELAYTIME, TTDT_AUTOPOP as WPARAM, 14_000);
            }
            tt
        };
        Self { hwnd }
    }

    pub fn add(&self, ctrl: HWND, text: &str) {
        if self.hwnd.is_null() || ctrl.is_null() {
            return;
        }
        let mut wide = to_wide(text);
        let parent = unsafe {
            let p = GetParent(ctrl);
            if p.is_null() { ctrl } else { p }
        };
        let mut ti = unsafe { std::mem::zeroed::<TTTOOLINFOW>() };
        ti.cbSize = size_of::<TTTOOLINFOW>() as u32;
        ti.uFlags = TTF_IDISHWND | TTF_SUBCLASS;
        ti.hwnd = parent;
        ti.uId = ctrl as usize;
        ti.lpszText = wide.as_mut_ptr();
        unsafe {
            SendMessageW(self.hwnd, TTM_ADDTOOLW, 0, &ti as *const _ as LPARAM);
        }
    }

    pub fn set_max_width(&self, dpi: u32) {
        if !self.hwnd.is_null() {
            unsafe {
                SendMessageW(
                    self.hwnd,
                    TTM_SETMAXTIPWIDTH,
                    0,
                    scale_px(300, dpi) as LPARAM,
                );
            }
        }
    }
}

impl Drop for TooltipManager {
    fn drop(&mut self) {
        if !self.hwnd.is_null() && unsafe { IsWindow(self.hwnd) } != 0 {
            unsafe {
                DestroyWindow(self.hwnd);
            }
        }
        self.hwnd = std::ptr::null_mut();
    }
}

struct HelpDlgState {
    closed: bool,
    font: HFONT,
}

pub fn open_help_dialog(parent: HWND, topmost: bool) {
    let hinst = unsafe { GetModuleHandleW(std::ptr::null()) as HINSTANCE };
    let class_name = to_wide("StukachHelpDlg");

    HELP_CLASS_REG.get_or_init(|| unsafe {
        let wc = WNDCLASSEXW {
            cbSize: size_of::<WNDCLASSEXW>() as u32,
            style: 0,
            lpfnWndProc: Some(help_dlg_proc),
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
    let dlg_cw = scale_px(510, dpi);
    let dlg_ch = scale_px(506, dpi);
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

    let mut parent_rc = RECT {
        left: 0,
        top: 0,
        right: 0,
        bottom: 0,
    };
    unsafe {
        GetWindowRect(parent, &mut parent_rc);
    }
    let x = parent_rc.left + ((parent_rc.right - parent_rc.left) - w) / 2;
    let y = parent_rc.top + ((parent_rc.bottom - parent_rc.top) - h) / 2;

    let title = to_wide("Краткая памятка по функциям");
    let font = create_ui_font(dpi);
    let mut dlg_state = HelpDlgState {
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
        return;
    }

    unsafe {
        SetWindowLongPtrW(dlg, GWLP_USERDATA, &mut dlg_state as *mut _ as isize);
    }

    let help_text = "\
SINGLE POINT И ADVANCED\r\n\
• Fixed / Random between: Интервал кликов (Random — в миллисекундах).\r\n\
• Hold-to-Click: Кликает только пока зажата клавиша; старт сразу (без Start delay).\r\n\
• Offset +/- px: Разброс координат ±N px. С 'Current location' стартовая точка\r\n  фиксируется при запуске, чтобы курсор не уползал.\r\n\
• Pixel color trigger: Off (выкл.) / Wait until color (ждать) / Click while match\r\n  (пока совпадает) / Click if different (если отличается). Tol: допуск 0–255.\r\n\
\r\n\
MULTI-POINT И ADVANCED\r\n\
• Чекбоксы в списке: Снятые шаги пропускаются при запуске без удаления.\r\n\
• Record: Записывает клики, удержания (>=180 мс), перетаскивания (>8 px),\r\n  скролл и клавиши с реальными паузами. Стоп: Esc или горячая клавиша.\r\n\
• Action: Single, Double, Hold (Hold мс), Drag (X,Y -> X2,Y2 за Dur мс),\r\n  Scroll Up/Dn (шаги колеса), Key (клавиша).\r\n\
• Per-point pixel trigger: Max ms = 0 (ждать бесконечно); >0 (пропуск шага).\r\n\
• Window binding: Pick Win привязывает X/Y к клиентской области окна\r\n  (находится по exe/class/заголовку даже после перезапуска).\r\n\
• Highlight / Jump: Прицел на экране (1.2 с) или перенос курсора к шагу.\r\n\
\r\n\
ТАЙМИНГИ, ТРЕЙ И НАСТРОЙКИ\r\n\
• Start delay: Пауза (None / Fixed / Rand в секундах) перед первым кликом.\r\n\
• Time limit: Фикс./случ. длительность, Расписание (ЧЧ:ММ, вкл. 22:00-06:00)\r\n  или циклы Работа/Пауза.\r\n\
• Minimize to tray: Сворачивание прячет окно в трей (ПКМ по иконке — меню).\r\n\
• Сохранение: Без реестра. Создайте пустой config.ini рядом с .exe для записи.";

    let _edit = create_ctrl(
        dlg,
        hinst,
        font,
        dpi,
        "EDIT",
        help_text,
        ES_MULTILINE as u32 | ES_READONLY as u32 | ES_AUTOVSCROLL as u32 | WS_VSCROLL | WS_TABSTOP,
        WS_EX_CLIENTEDGE,
        10,
        10,
        490,
        452,
        ID_HELP_EDIT,
    );
    let btn_close = create_ctrl(
        dlg,
        hinst,
        font,
        dpi,
        "BUTTON",
        "Закрыть",
        BS_DEFPUSHBUTTON as u32 | WS_TABSTOP,
        0,
        416,
        472,
        84,
        24,
        ID_HELP_CLOSE,
    );

    unsafe {
        EnableWindow(parent, 0);
        ShowWindow(dlg, SW_SHOW);
        SetForegroundWindow(dlg);
        SetFocus(btn_close);

        let mut msg = std::mem::zeroed::<MSG>();
        while !dlg_state.closed && GetMessageW(&mut msg, std::ptr::null_mut(), 0, 0) > 0 {
            if msg.hwnd == _edit && msg.message == WM_KEYDOWN && msg.wParam as u32 == VK_ESCAPE as u32
            {
                SendMessageW(dlg, WM_CLOSE, 0, 0);
                continue;
            }
            if IsDialogMessageW(dlg, &msg) == 0 {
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
}

unsafe extern "system" fn help_dlg_proc(
    hwnd: HWND,
    msg: u32,
    wparam: WPARAM,
    lparam: LPARAM,
) -> LRESULT {
    let ptr = unsafe { GetWindowLongPtrW(hwnd, GWLP_USERDATA) as *mut HelpDlgState };
    if ptr.is_null() {
        return unsafe { DefWindowProcW(hwnd, msg, wparam, lparam) };
    }
    let st = unsafe { &mut *ptr };

    match msg {
        WM_COMMAND => {
            let id = (wparam & 0xFFFF) as i32;
            let code = ((wparam >> 16) & 0xFFFF) as u32;
            if code == 0 && (id == ID_HELP_CLOSE || id == 2 /* IDCANCEL */) {
                st.closed = true;
                unsafe {
                    DestroyWindow(hwnd);
                }
            }
            0
        }
        WM_CLOSE => {
            st.closed = true;
            unsafe {
                DestroyWindow(hwnd);
            }
            0
        }
        _ => unsafe { DefWindowProcW(hwnd, msg, wparam, lparam) },
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use windows_sys::Win32::UI::Controls::{
        ICC_BAR_CLASSES, ICC_STANDARD_CLASSES, INITCOMMONCONTROLSEX, InitCommonControlsEx,
        TTM_GETTOOLCOUNT,
    };
    use windows_sys::Win32::UI::WindowsAndMessaging::{WS_CHILD, WS_OVERLAPPEDWINDOW, WS_VISIBLE};

    #[test]
    fn tooltip_registers_multiple_tools() {
        unsafe {
            let icc = INITCOMMONCONTROLSEX {
                dwSize: size_of::<INITCOMMONCONTROLSEX>() as u32,
                dwICC: ICC_STANDARD_CLASSES | ICC_BAR_CLASSES,
            };
            InitCommonControlsEx(&icc);
            let hinst = GetModuleHandleW(std::ptr::null()) as HINSTANCE;
            let static_cls = to_wide("STATIC");
            let parent = CreateWindowExW(
                0,
                static_cls.as_ptr(),
                std::ptr::null(),
                WS_OVERLAPPEDWINDOW,
                0,
                0,
                200,
                200,
                std::ptr::null_mut(),
                std::ptr::null_mut(),
                hinst,
                std::ptr::null(),
            );
            assert!(!parent.is_null());

            let btn_cls = to_wide("BUTTON");
            let c1 = CreateWindowExW(
                0,
                btn_cls.as_ptr(),
                std::ptr::null(),
                WS_CHILD | WS_VISIBLE,
                10,
                10,
                60,
                20,
                parent,
                101isize as _,
                hinst,
                std::ptr::null(),
            );
            let c2 = CreateWindowExW(
                0,
                btn_cls.as_ptr(),
                std::ptr::null(),
                WS_CHILD | WS_VISIBLE,
                10,
                40,
                60,
                20,
                parent,
                102isize as _,
                hinst,
                std::ptr::null(),
            );

            let tt = TooltipManager::new(parent, hinst, 96);
            assert!(!tt.hwnd.is_null(), "Tooltip HWND null");
            tt.add(c1, "Tip one");
            tt.add(c2, "Tip two");
            let cnt = SendMessageW(tt.hwnd, TTM_GETTOOLCOUNT, 0, 0);
            println!("cbSize={} cnt={}", size_of::<TTTOOLINFOW>(), cnt);
            assert_eq!(cnt, 2, "Expected 2 tooltip tools registered");

            drop(tt);
            DestroyWindow(parent);
        }
    }
}
