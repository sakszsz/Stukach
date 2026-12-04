mod controls;
mod hotkey_dlg;
mod multi_tab;
mod single_tab;
mod tooltip;
mod tray;

use std::cell::RefCell;
use std::mem::size_of;
use std::path::{Path, PathBuf};
use std::rc::Rc;
use std::sync::OnceLock;
use std::sync::atomic::Ordering;
use windows_sys::Win32::Foundation::{HINSTANCE, HWND, LPARAM, LRESULT, RECT, WPARAM};
use windows_sys::Win32::Graphics::Gdi::{
    BeginPaint, COLOR_BTNFACE, COLOR_WINDOW, COLOR_WINDOWTEXT, DeleteObject, EndPaint, FillRect,
    GetSysColor, GetSysColorBrush, HDC, HFONT, InvalidateRect, OPAQUE, PAINTSTRUCT, RDW_ALLCHILDREN,
    RDW_ERASE, RDW_INVALIDATE, RDW_UPDATENOW, RedrawWindow, SetBkColor, SetBkMode, SetTextColor,
};
use windows_sys::Win32::System::LibraryLoader::GetModuleHandleW;
use windows_sys::Win32::UI::Controls::Dialogs::{
    GetOpenFileNameW, GetSaveFileNameW, OFN_FILEMUSTEXIST, OFN_HIDEREADONLY, OFN_NOCHANGEDIR,
    OFN_OVERWRITEPROMPT, OFN_PATHMUSTEXIST, OPENFILENAMEW,
};
use windows_sys::Win32::UI::Controls::{
    ICC_BAR_CLASSES, ICC_LISTVIEW_CLASSES, ICC_STANDARD_CLASSES, ICC_TAB_CLASSES,
    ICC_UPDOWN_CLASS, INITCOMMONCONTROLSEX, InitCommonControlsEx, LVIS_SELECTED,
    LVIS_STATEIMAGEMASK, LVN_ITEMCHANGED, NMHDR, NMLISTVIEW, SB_SETPARTS, SB_SETTEXTW,
    STATUSCLASSNAMEW, TCIF_TEXT, TCITEMW, TCM_ADJUSTRECT, TCM_GETCURSEL, TCM_INSERTITEMW,
    TCM_SETCURSEL, TCN_SELCHANGE, WC_TABCONTROLW,
};
use windows_sys::Win32::UI::HiDpi::{AdjustWindowRectExForDpi, GetDpiForWindow};
use windows_sys::Win32::UI::WindowsAndMessaging::{
    AdjustWindowRectEx, BN_CLICKED, BS_PUSHBUTTON, CBN_SELCHANGE, CreateWindowExW, DLGWINDOWEXTRA,
    DefDlgProcW, DefWindowProcW, DestroyIcon, DestroyWindow, DispatchMessageW, EN_CHANGE,
    EnumChildWindows, GetClientRect, GetMessageW, GetParent, GetWindowLongPtrW, GWLP_USERDATA,
    HICON, HWND_NOTOPMOST, HWND_TOP, HWND_TOPMOST, ICON_BIG, ICON_SMALL, IDC_ARROW,
    IsDialogMessageW, KillTimer, LoadCursorW, MSG, PostQuitMessage, RegisterClassExW,
    SIZE_MINIMIZED, SW_HIDE, SW_MINIMIZE, SW_RESTORE, SW_SHOW, SWP_NOACTIVATE, SWP_NOMOVE,
    SWP_NOSIZE, SWP_NOZORDER, SendMessageW, SetCursorPos, SetForegroundWindow, SetTimer,
    SetWindowLongPtrW, SetWindowPos, ShowWindow, TranslateMessage, WM_CLOSE, WM_COMMAND,
    WM_CTLCOLORBTN, WM_CTLCOLORSTATIC, WM_DESTROY, WM_DPICHANGED, WM_ERASEBKGND,
    WM_LBUTTONDBLCLK, WM_NOTIFY, WM_PAINT, WM_PRINTCLIENT, WM_RBUTTONUP, WM_SETFONT, WM_SETICON,
    WM_SIZE, WM_TIMER, WNDCLASSEXW, WS_CAPTION, WS_CHILD, WS_CLIPCHILDREN, WS_CLIPSIBLINGS,
    WS_EX_CONTROLPARENT, WS_EX_TOPMOST, WS_MINIMIZEBOX, WS_OVERLAPPED, WS_SYSMENU, WS_TABSTOP,
    WS_VISIBLE,
};

use crate::clicker::{ClickJob, ClickerController, ClickerPhase, WM_APP_CLICKER_STOPPED};
use crate::config::{
    ActiveMode, AppConfig, ClickPoint, ColorCondition, MultiAdvancedConfig, PointAction,
    StartDelayMode, TimeLimitMode, WindowBinding,
};
use crate::hotkey::{
    self, WM_APP_HOLD_START, WM_APP_HOLD_STOP, WM_APP_PICKER_CANCEL, WM_APP_PICKER_DONE,
    WM_APP_RECORD_STOP, WM_APP_RECORD_UPDATE, WM_APP_SYNC_HOOKS, WM_APP_TOGGLE_CLICK,
    format_hotkey,
};
use crate::picker::{HudMode, LocationPicker};
use crate::recorder::compile_recorded_events;
use crate::ui::controls::{
    ID_BTN_HOTKEY, ID_BTN_PICK, ID_BTN_START, ID_BTN_STOP, ID_BTN_TOPMOST, ID_MP_BTN_ADD,
    ID_MP_BTN_CLEAR, ID_MP_BTN_CLR_WIN, ID_MP_BTN_CPICK, ID_MP_BTN_DEL, ID_MP_BTN_DOWN,
    ID_MP_BTN_HELP, ID_MP_BTN_HIGHLIGHT, ID_MP_BTN_JUMP, ID_MP_BTN_LOAD, ID_MP_BTN_PICK_ADD,
    ID_MP_BTN_PICK_CUR, ID_MP_BTN_PICK_KEY, ID_MP_BTN_PICK_WIN, ID_MP_BTN_PICK2,
    ID_MP_BTN_RECORD, ID_MP_BTN_SAVE, ID_MP_BTN_UP, ID_MP_CHK_ADV, ID_MP_CHK_RANDOM,
    ID_MP_CHK_TRAY, ID_MP_CHK_WIN, ID_MP_COMBO_BUTTON, ID_MP_COMBO_COLOR, ID_MP_COMBO_SD,
    ID_MP_COMBO_TL, ID_MP_COMBO_TL_UNIT, ID_MP_COMBO_TYPE, ID_MP_EDIT_CLICKS, ID_MP_EDIT_CRGB,
    ID_MP_EDIT_CTOL, ID_MP_EDIT_CTOUT, ID_MP_EDIT_CX, ID_MP_EDIT_CY, ID_MP_EDIT_CYCLES,
    ID_MP_EDIT_DELAY, ID_MP_EDIT_DELAY_MAX, ID_MP_EDIT_HOLD_MS, ID_MP_EDIT_SD1, ID_MP_EDIT_SD2,
    ID_MP_EDIT_TL1, ID_MP_EDIT_TL2, ID_MP_EDIT_X, ID_MP_EDIT_X2, ID_MP_EDIT_Y, ID_MP_EDIT_Y2,
    ID_MP_LIST, ID_MP_RADIO_TIMES, ID_MP_RADIO_UNTIL, ID_SP_BTN_CPICK, ID_SP_BTN_HELP,
    ID_SP_CHK_ADV, ID_SP_CHK_HOLD, ID_SP_CHK_OFFSET, ID_SP_CHK_TRAY, ID_SP_COMBO_COLOR,
    ID_SP_COMBO_SD, ID_SP_COMBO_TL, ID_SP_COMBO_TL_UNIT, ID_SP_EDIT_CRGB, ID_SP_EDIT_CTOL,
    ID_SP_EDIT_CX, ID_SP_EDIT_CY, ID_SP_EDIT_OFFSET, ID_SP_EDIT_SD1, ID_SP_EDIT_SD2,
    ID_SP_EDIT_TL1, ID_SP_EDIT_TL2, ID_STATUSBAR, ID_TAB_MODE, SUPPRESS_EDIT, SuppressEditGuard,
    create_ctrl, create_ctrl_raw, get_color_condition_combo, is_checked, move_ctrl, set_check,
    set_color_condition_combo, set_enabled,
};
use crate::ui::hotkey_dlg::{open_hotkey_dialog, open_macro_key_dialog};
use crate::ui::multi_tab::{MultiControls, idx_to_action};
use crate::ui::single_tab::SingleControls;
use crate::ui::tooltip::{TooltipManager, open_help_dialog};
use crate::ui::tray::{
    TRAY_CMD_EXIT, TRAY_CMD_SHOW, TRAY_CMD_TOGGLE, TrayManager, WM_APP_TRAY,
};
use crate::win_probe::{
    HighlightOverlay, describe_window, read_screen_pixel, resolve_window, root_window_at,
    screen_to_window_client, window_client_to_screen,
};
use crate::win_util::{
    create_ui_font, format_rgb_hex, load_res_icons, scale_px, set_window_text, show_error, to_wide,
};

const TIMER_STATUS_ID: usize = 42;
const STATUS_H: i32 = 22;

static MAIN_CLASS_REG: OnceLock<()> = OnceLock::new();
static PAGE_CLASS_REG: OnceLock<()> = OnceLock::new();

#[derive(Clone, Copy, PartialEq, Eq)]
enum PickerPurpose {
    SingleLocation,
    SingleColor,
    MultiAdd,
    MultiEditSelected,
    MultiEditEnd,
    MultiPointColor,
    MultiWindow,
}

struct Controls {
    tab_mode: HWND,
    page_single: HWND,
    page_multi: HWND,
    single: SingleControls,
    multi: MultiControls,
    btn_start: HWND,
    btn_stop: HWND,
    btn_hotkey: HWND,
    btn_topmost: HWND,
    statusbar: HWND,
    tooltip: TooltipManager,
}

struct AppState {
    hwnd: HWND,
    config: AppConfig,
    controls: Option<Controls>,
    clicker: ClickerController,
    picker: LocationPicker,
    picker_purpose: PickerPurpose,
    highlight: HighlightOverlay,
    tray: TrayManager,
    icon_big: HICON,
    icon_small: HICON,
    is_recording: bool,
    profile_path: Option<PathBuf>,
    profile_dirty: bool,
    status_hint: Option<String>,
    last_sb_parts: [String; 3],
    last_tray_tip: String,
    font: HFONT,
}

struct LayoutMetrics {
    cw: i32,
    ch: i32,
    tab_w: i32,
    tab_h: i32,
    bw: i32,
    btn_y1: i32,
    btn_y2: i32,
}

fn calc_layout_metrics(cfg: &AppConfig) -> LayoutMetrics {
    let is_multi = cfg.active_mode == ActiveMode::Multi;
    let is_adv = if is_multi {
        cfg.multi_adv.expanded
    } else {
        cfg.single_adv.expanded
    };
    let (tab_w, tab_h) = match (is_multi, is_adv) {
        (false, false) => (452, 310),
        (false, true) => (452, 492),
        (true, false) => (452, 310),
        (true, true) => (572, 520),
    };
    let cw = tab_w + 16;
    let bw = (tab_w - 12) / 2;
    let btn_y1 = 6 + tab_h + 6;
    let btn_y2 = btn_y1 + 42;
    let ch = btn_y2 + 36 + 6 + STATUS_H;
    LayoutMetrics {
        cw,
        ch,
        tab_w,
        tab_h,
        bw,
        btn_y1,
        btn_y2,
    }
}

pub fn run_app(config: AppConfig) {
    init_common_controls();

    let hinst = unsafe { GetModuleHandleW(std::ptr::null()) as HINSTANCE };
    let (icon_big, icon_small) = load_res_icons(hinst);
    let class_name = to_wide("StukachMainWnd");
    let page_class_name = to_wide("StukachTabPage");

    MAIN_CLASS_REG.get_or_init(|| unsafe {
        let wc = WNDCLASSEXW {
            cbSize: size_of::<WNDCLASSEXW>() as u32,
            style: 0,
            lpfnWndProc: Some(main_wnd_proc),
            cbClsExtra: 0,
            cbWndExtra: size_of::<isize>() as i32,
            hInstance: hinst,
            hIcon: icon_big,
            hCursor: LoadCursorW(std::ptr::null_mut(), IDC_ARROW),
            hbrBackground: (COLOR_BTNFACE + 1) as _,
            lpszMenuName: std::ptr::null(),
            lpszClassName: class_name.as_ptr(),
            hIconSm: icon_small,
        };
        RegisterClassExW(&wc);
    });

    PAGE_CLASS_REG.get_or_init(|| unsafe {
        let wc = WNDCLASSEXW {
            cbSize: size_of::<WNDCLASSEXW>() as u32,
            style: 0,
            lpfnWndProc: Some(page_wnd_proc),
            cbClsExtra: 0,
            cbWndExtra: DLGWINDOWEXTRA as i32,
            hInstance: hinst,
            hIcon: std::ptr::null_mut(),
            hCursor: LoadCursorW(std::ptr::null_mut(), IDC_ARROW),
            hbrBackground: (COLOR_WINDOW + 1) as _,
            lpszMenuName: std::ptr::null(),
            lpszClassName: page_class_name.as_ptr(),
            hIconSm: std::ptr::null_mut(),
        };
        RegisterClassExW(&wc);
    });

    let metrics = calc_layout_metrics(&config);
    let ex_style = if config.topmost { WS_EX_TOPMOST } else { 0 };
    let style = WS_OVERLAPPED | WS_CAPTION | WS_SYSMENU | WS_MINIMIZEBOX | WS_CLIPCHILDREN;

    let mut rect = RECT {
        left: 0,
        top: 0,
        right: metrics.cw,
        bottom: metrics.ch,
    };
    unsafe {
        AdjustWindowRectEx(&mut rect, style, 0, ex_style);
    }

    let title = to_wide("Stukach");
    let state = Rc::new(RefCell::new(AppState {
        hwnd: std::ptr::null_mut(),
        config: config.clone(),
        controls: None,
        clicker: ClickerController::new(),
        picker: LocationPicker::new(),
        picker_purpose: PickerPurpose::SingleLocation,
        highlight: HighlightOverlay::new(),
        tray: TrayManager::new(),
        icon_big,
        icon_small,
        is_recording: false,
        profile_path: None,
        profile_dirty: false,
        status_hint: None,
        last_sb_parts: [String::new(), String::new(), String::new()],
        last_tray_tip: String::new(),
        font: std::ptr::null_mut(),
    }));

    let hwnd = unsafe {
        CreateWindowExW(
            ex_style,
            class_name.as_ptr(),
            title.as_ptr(),
            style,
            100,
            100,
            rect.right - rect.left,
            rect.bottom - rect.top,
            std::ptr::null_mut(),
            std::ptr::null_mut(),
            hinst,
            std::ptr::null(),
        )
    };
    if hwnd.is_null() {
        return;
    }
    unsafe {
        if !icon_big.is_null() {
            SendMessageW(hwnd, WM_SETICON, ICON_BIG as WPARAM, icon_big as LPARAM);
        }
        if !icon_small.is_null() {
            SendMessageW(hwnd, WM_SETICON, ICON_SMALL as WPARAM, icon_small as LPARAM);
        }
    }

    let dpi = unsafe { GetDpiForWindow(hwnd) }.max(96);
    {
        let mut st = state.borrow_mut();
        st.hwnd = hwnd;
        st.font = create_ui_font(dpi);
    }

    unsafe {
        SetWindowLongPtrW(
            hwnd,
            GWLP_USERDATA,
            Rc::into_raw(Rc::clone(&state)) as isize,
        );
        SetTimer(hwnd, TIMER_STATUS_ID, 150, None);
    }

    build_main_controls(hwnd, hinst, dpi, &state, &page_class_name);
    {
        let mut st = state.borrow_mut();
        apply_config_to_controls(&mut st, dpi);
        update_window_layout(&mut st, dpi, None);
        refresh_status_and_title(&mut st, true);
        sync_hold_mode_hook(&st.config);
    }
    hotkey::init_hooks(hwnd, config.hotkey);

    unsafe {
        ShowWindow(hwnd, SW_SHOW);
        let mut msg = std::mem::zeroed::<MSG>();
        while GetMessageW(&mut msg, std::ptr::null_mut(), 0, 0) > 0 {
            if IsDialogMessageW(hwnd, &msg) == 0 {
                TranslateMessage(&msg);
                DispatchMessageW(&msg);
            }
        }
    }
}

fn init_common_controls() {
    let icc = INITCOMMONCONTROLSEX {
        dwSize: size_of::<INITCOMMONCONTROLSEX>() as u32,
        dwICC: ICC_STANDARD_CLASSES
            | ICC_TAB_CLASSES
            | ICC_UPDOWN_CLASS
            | ICC_LISTVIEW_CLASSES
            | ICC_BAR_CLASSES,
    };
    unsafe {
        InitCommonControlsEx(&icc);
    }
}

fn calc_tab_page_rect(tab_ctrl: HWND, dpi: u32, tab_w: i32, tab_h: i32) -> RECT {
    let mut rc = RECT {
        left: scale_px(8, dpi),
        top: scale_px(6, dpi),
        right: scale_px(8 + tab_w, dpi),
        bottom: scale_px(6 + tab_h, dpi),
    };
    unsafe {
        SendMessageW(tab_ctrl, TCM_ADJUSTRECT, 0, &mut rc as *mut _ as LPARAM);
    }
    rc
}

fn build_main_controls(
    hwnd: HWND,
    hinst: HINSTANCE,
    dpi: u32,
    state: &Rc<RefCell<AppState>>,
    page_class_name: &[u16],
) {
    let (font, metrics) = {
        let st = state.borrow();
        (st.font, calc_layout_metrics(&st.config))
    };

    let tab_mode = create_ctrl_raw(
        hwnd,
        hinst,
        font,
        dpi,
        WC_TABCONTROLW,
        "",
        WS_CLIPSIBLINGS | WS_TABSTOP,
        0,
        8,
        6,
        metrics.tab_w,
        metrics.tab_h,
        ID_TAB_MODE,
    );

    for (idx, label) in ["Single Point", "Multi-Point"].iter().enumerate() {
        let mut txt = to_wide(label);
        let tci = TCITEMW {
            mask: TCIF_TEXT,
            dwState: 0,
            dwStateMask: 0,
            pszText: txt.as_mut_ptr(),
            cchTextMax: 0,
            iImage: 0,
            lParam: 0,
        };
        unsafe {
            SendMessageW(tab_mode, TCM_INSERTITEMW, idx, &tci as *const _ as LPARAM);
        }
    }

    let page_rc = calc_tab_page_rect(tab_mode, dpi, metrics.tab_w, metrics.tab_h);
    let pw = page_rc.right - page_rc.left;
    let ph = page_rc.bottom - page_rc.top;

    let make_page = |visible: bool| -> HWND {
        let vis = if visible { WS_VISIBLE } else { 0 };
        let page = unsafe {
            CreateWindowExW(
                WS_EX_CONTROLPARENT,
                page_class_name.as_ptr(),
                std::ptr::null(),
                WS_CHILD | WS_CLIPSIBLINGS | vis,
                page_rc.left,
                page_rc.top,
                pw,
                ph,
                hwnd,
                std::ptr::null_mut(),
                hinst,
                std::ptr::null(),
            )
        };
        if !page.is_null() {
            unsafe {
                SetWindowPos(page, HWND_TOP, 0, 0, 0, 0, SWP_NOMOVE | SWP_NOSIZE);
            }
        }
        page
    };

    let page_single = make_page(true);
    let page_multi = make_page(false);

    let single = SingleControls::build(page_single, hinst, font, dpi);
    let multi = MultiControls::build(page_multi, hinst, font, dpi);

    let btn_start = create_ctrl(
        hwnd,
        hinst,
        font,
        dpi,
        "BUTTON",
        "Start (F6)",
        BS_PUSHBUTTON as u32 | WS_TABSTOP,
        0,
        8,
        metrics.btn_y1,
        metrics.bw,
        36,
        ID_BTN_START,
    );
    let btn_stop = create_ctrl(
        hwnd,
        hinst,
        font,
        dpi,
        "BUTTON",
        "Stop (F6)",
        BS_PUSHBUTTON as u32 | WS_TABSTOP,
        0,
        8 + metrics.bw + 12,
        metrics.btn_y1,
        metrics.bw,
        36,
        ID_BTN_STOP,
    );
    let btn_hotkey = create_ctrl(
        hwnd,
        hinst,
        font,
        dpi,
        "BUTTON",
        "Hotkey setting",
        BS_PUSHBUTTON as u32 | WS_TABSTOP,
        0,
        8,
        metrics.btn_y2,
        metrics.bw,
        36,
        ID_BTN_HOTKEY,
    );
    let btn_topmost = create_ctrl(
        hwnd,
        hinst,
        font,
        dpi,
        "BUTTON",
        "Always On Top: ON",
        BS_PUSHBUTTON as u32 | WS_TABSTOP,
        0,
        8 + metrics.bw + 12,
        metrics.btn_y2,
        metrics.bw,
        36,
        ID_BTN_TOPMOST,
    );
    set_enabled(btn_stop, false);

    let statusbar = create_ctrl_raw(
        hwnd,
        hinst,
        font,
        dpi,
        STATUSCLASSNAMEW,
        "",
        0,
        0,
        0,
        metrics.ch - STATUS_H,
        metrics.cw,
        STATUS_H,
        ID_STATUSBAR,
    );

    let tooltip = TooltipManager::new(hwnd, hinst, dpi);
    single.register_tooltips(&tooltip);
    multi.register_tooltips(&tooltip);
    tooltip.add(
        btn_hotkey,
        "Настройка глобальной горячей клавиши Старт/Стоп (поддерживает Ctrl/Shift/Alt и кнопки мыши ЛКМ/ПКМ/СКМ/X1/X2).",
    );
    tooltip.add(btn_topmost, "Удерживать окно программы поверх всех остальных окон.");

    let mut st = state.borrow_mut();
    st.controls = Some(Controls {
        tab_mode,
        page_single,
        page_multi,
        single,
        multi,
        btn_start,
        btn_stop,
        btn_hotkey,
        btn_topmost,
        statusbar,
        tooltip,
    });
}

fn apply_config_to_controls(st: &mut AppState, dpi: u32) {
    let _guard = SuppressEditGuard::enter();
    let cfg = st.config.clone();
    let Some(c) = st.controls.as_mut() else {
        return;
    };

    c.single.apply_config(&cfg);
    c.multi.apply_config(&cfg, dpi);

    let tab_idx = match cfg.active_mode {
        ActiveMode::Single => 0,
        ActiveMode::Multi => 1,
    };
    unsafe {
        SendMessageW(c.tab_mode, TCM_SETCURSEL, tab_idx, 0);
    }
    switch_tab_pages(c, cfg.active_mode);
    update_hotkey_labels(c, cfg.hotkey);
    update_topmost_ui(st.hwnd, c.btn_topmost, cfg.topmost);
}

fn switch_tab_pages(c: &Controls, mode: ActiveMode) {
    let show_multi = mode == ActiveMode::Multi;
    unsafe {
        ShowWindow(c.page_single, if show_multi { SW_HIDE } else { SW_SHOW });
        ShowWindow(c.page_multi, if show_multi { SW_SHOW } else { SW_HIDE });
        let active_page = if show_multi {
            c.page_multi
        } else {
            c.page_single
        };
        SetWindowPos(active_page, HWND_TOP, 0, 0, 0, 0, SWP_NOMOVE | SWP_NOSIZE);
        RedrawWindow(
            active_page,
            std::ptr::null(),
            std::ptr::null_mut(),
            RDW_INVALIDATE | RDW_ERASE | RDW_ALLCHILDREN | RDW_UPDATENOW,
        );
    }
}

fn update_window_layout(st: &mut AppState, dpi: u32, suggested_rect: Option<&RECT>) {
    let metrics = calc_layout_metrics(&st.config);
    let style = WS_OVERLAPPED | WS_CAPTION | WS_SYSMENU | WS_MINIMIZEBOX | WS_CLIPCHILDREN;
    let ex_style = if st.config.topmost { WS_EX_TOPMOST } else { 0 };

    unsafe {
        if let Some(rc) = suggested_rect {
            SetWindowPos(
                st.hwnd,
                std::ptr::null_mut(),
                rc.left,
                rc.top,
                rc.right - rc.left,
                rc.bottom - rc.top,
                SWP_NOZORDER | SWP_NOACTIVATE,
            );
        } else {
            let mut rc = RECT {
                left: 0,
                top: 0,
                right: scale_px(metrics.cw, dpi),
                bottom: scale_px(metrics.ch, dpi),
            };
            AdjustWindowRectExForDpi(&mut rc, style, 0, ex_style, dpi);
            SetWindowPos(
                st.hwnd,
                std::ptr::null_mut(),
                0,
                0,
                rc.right - rc.left,
                rc.bottom - rc.top,
                SWP_NOMOVE | SWP_NOZORDER | SWP_NOACTIVATE,
            );
        }
    }

    let active_mode = st.config.active_mode;
    let single_adv = st.config.single_adv.expanded;
    let multi_adv = st.config.multi_adv.expanded;
    let points = &st.config.points;

    let Some(c) = st.controls.as_mut() else {
        return;
    };

    move_ctrl(c.tab_mode, dpi, 8, 6, metrics.tab_w, metrics.tab_h);
    let page_rc = calc_tab_page_rect(c.tab_mode, dpi, metrics.tab_w, metrics.tab_h);
    let pw = page_rc.right - page_rc.left;
    let ph = page_rc.bottom - page_rc.top;
    for page in [c.page_single, c.page_multi] {
        unsafe {
            SetWindowPos(
                page,
                HWND_TOP,
                page_rc.left,
                page_rc.top,
                pw,
                ph,
                SWP_NOACTIVATE,
            );
        }
    }

    {
        let _guard = SuppressEditGuard::enter();
        if active_mode == ActiveMode::Single {
            c.single.set_advanced_visible(single_adv);
        } else {
            let running = st.clicker.is_running();
            c.multi.layout(multi_adv, dpi, points);
            c.multi
                .update_buttons_enabled(points.len(), c.multi.selected_row(), running, multi_adv);
        }
    }

    move_ctrl(c.btn_start, dpi, 8, metrics.btn_y1, metrics.bw, 36);
    move_ctrl(
        c.btn_stop,
        dpi,
        8 + metrics.bw + 12,
        metrics.btn_y1,
        metrics.bw,
        36,
    );
    move_ctrl(c.btn_hotkey, dpi, 8, metrics.btn_y2, metrics.bw, 36);
    move_ctrl(
        c.btn_topmost,
        dpi,
        8 + metrics.bw + 12,
        metrics.btn_y2,
        metrics.bw,
        36,
    );

    let cw_px = scale_px(metrics.cw, dpi);
    let ch_px = scale_px(metrics.ch, dpi);
    let sb_h = scale_px(STATUS_H, dpi);
    let Some(c) = st.controls.as_ref() else {
        return;
    };
    unsafe {
        SetWindowPos(
            c.statusbar,
            std::ptr::null_mut(),
            0,
            ch_px - sb_h,
            cw_px,
            sb_h,
            SWP_NOZORDER | SWP_NOACTIVATE,
        );
        let parts: [i32; 3] = [(cw_px * 52) / 100, (cw_px * 77) / 100, -1];
        SendMessageW(
            c.statusbar,
            SB_SETPARTS,
            parts.len(),
            parts.as_ptr() as LPARAM,
        );
        InvalidateRect(st.hwnd, std::ptr::null(), 1);
    }

    let active_page = if active_mode == ActiveMode::Multi {
        c.page_multi
    } else {
        c.page_single
    };
    unsafe {
        RedrawWindow(
            active_page,
            std::ptr::null(),
            std::ptr::null_mut(),
            RDW_INVALIDATE | RDW_ERASE | RDW_ALLCHILDREN | RDW_UPDATENOW,
        );
    }
}

fn sync_hold_mode_hook(cfg: &AppConfig) {
    let hold = cfg.active_mode == ActiveMode::Single
        && cfg.single_adv.expanded
        && cfg.single_adv.hold_to_click;
    hotkey::set_hold_mode(hold);
}

fn update_hotkey_labels(c: &Controls, hk: crate::config::Hotkey) {
    let label = format_hotkey(hk);
    set_window_text(c.btn_start, &format!("Start ({label})"));
    set_window_text(c.btn_stop, &format!("Stop ({label})"));
}

fn update_topmost_ui(hwnd: HWND, btn_topmost: HWND, topmost: bool) {
    let text = if topmost {
        "Always On Top: ON"
    } else {
        "Always On Top: OFF"
    };
    set_window_text(btn_topmost, text);
    unsafe {
        SetWindowPos(
            hwnd,
            if topmost {
                HWND_TOPMOST
            } else {
                HWND_NOTOPMOST
            },
            0,
            0,
            0,
            0,
            SWP_NOMOVE | SWP_NOSIZE | SWP_NOACTIVATE,
        );
    }
}

fn set_running_ui(st: &AppState, running: bool) {
    let adv_multi = st.config.multi_adv.expanded;
    if let Some(c) = st.controls.as_ref() {
        set_enabled(c.tab_mode, !running);
        set_enabled(c.btn_start, !running);
        set_enabled(c.btn_stop, running);
        set_enabled(c.btn_hotkey, !running);
        set_enabled(c.single.btn_pick, !running);
        set_enabled(c.single.chk_advanced, !running);
        set_enabled(c.multi.chk_advanced, !running);
        set_enabled(c.multi.list, !running);
        c.multi.update_buttons_enabled(
            st.config.points.len(),
            c.multi.selected_row(),
            running,
            adv_multi,
        );
    }
}

fn sync_all_lenient(st: &mut AppState) {
    let Some(c) = st.controls.as_ref() else {
        return;
    };
    let active_mode = st.config.active_mode;
    let adv_multi = st.config.multi_adv.expanded;
    if let Some(sel) = c.multi.selected_row() {
        if let Some(pt) = st.config.points.get(sel) {
            st.config.points[sel] = c.multi.read_point_lenient(pt, adv_multi);
        }
    }
    if active_mode == ActiveMode::Single {
        c.single.sync_lenient(&mut st.config);
        c.multi.sync_lenient(&mut st.config);
        // Preserve Single's tray flag since Single is currently active
        st.config.minimize_to_tray = is_checked(c.single.timing.chk_tray);
    } else {
        c.single.sync_lenient(&mut st.config);
        c.multi.sync_lenient(&mut st.config);
    }
}

fn build_active_job(st: &mut AppState, skip_start_delay: bool) -> Result<ClickJob, String> {
    let active_mode = st.config.active_mode;
    let c = st.controls.as_ref().ok_or("Controls not initialized")?;
    match active_mode {
        ActiveMode::Single => {
            let job = c.single.build_job(&mut st.config, skip_start_delay)?;
            Ok(ClickJob::Single(job))
        }
        ActiveMode::Multi => {
            let job = c.multi.build_job(&mut st.config)?;
            Ok(ClickJob::Multi(job))
        }
    }
}

fn start_clicking(st: &mut AppState, skip_start_delay: bool) -> Result<(), String> {
    if st.clicker.is_running() || st.picker.is_active() || st.is_recording {
        return Ok(());
    }
    st.status_hint = None;
    st.highlight.hide();
    let job = build_active_job(st, skip_start_delay)?;
    set_running_ui(st, true);
    let hwnd = st.hwnd;
    st.clicker.start(hwnd, job);
    refresh_status_and_title(st, false);
    Ok(())
}

fn stop_clicking(st: &mut AppState) {
    st.clicker.stop();
    set_running_ui(st, false);
    refresh_status_and_title(st, false);
}

fn toggle_clicking_with_dialog(state: &RefCell<AppState>, hwnd: HWND) {
    let res = {
        let mut st = state.borrow_mut();
        if st.clicker.is_running() {
            stop_clicking(&mut st);
            Ok(())
        } else {
            start_clicking(&mut st, false)
        }
    };
    if let Err(err) = res {
        show_error(hwnd, "Invalid Input", &err);
    }
}

fn screen_to_multi_space(adv: &MultiAdvancedConfig, sx: i32, sy: i32) -> (i32, i32) {
    if adv.window_binding.enabled {
        if let Some(wh) = resolve_window(&adv.window_binding) {
            if let Some(pt) = screen_to_window_client(wh, sx, sy) {
                return pt;
            }
        }
    }
    (sx, sy)
}

fn multi_to_screen(adv: &MultiAdvancedConfig, x: i32, y: i32) -> Result<(i32, i32), String> {
    if adv.window_binding.enabled {
        let Some(wh) = resolve_window(&adv.window_binding) else {
            return Err(
                "Bound window was not found (make sure it is open and not minimized).".to_string(),
            );
        };
        window_client_to_screen(wh, x, y).ok_or_else(|| {
            "Could not convert coordinates for bound window (it may be minimized).".to_string()
        })
    } else {
        Ok((x, y))
    }
}

fn convert_points_space(points: &mut [ClickPoint], target_hwnd: HWND, to_client: bool) {
    for pt in points.iter_mut() {
        let cvt = |x: i32, y: i32| {
            if to_client {
                screen_to_window_client(target_hwnd, x, y).unwrap_or((x, y))
            } else {
                window_client_to_screen(target_hwnd, x, y).unwrap_or((x, y))
            }
        };
        if pt.action != PointAction::KeyPress {
            let (nx, ny) = cvt(pt.x, pt.y);
            pt.x = nx;
            pt.y = ny;
        }
        if pt.action == PointAction::Drag {
            let (nx2, ny2) = cvt(pt.x2, pt.y2);
            pt.x2 = nx2;
            pt.y2 = ny2;
        }
        if pt.color.condition != ColorCondition::Off {
            let (cx, cy) = cvt(pt.color.x, pt.color.y);
            pt.color.x = cx;
            pt.color.y = cy;
        }
    }
}

fn start_picker(state: &RefCell<AppState>, purpose: PickerPurpose) {
    let hwnd = {
        let mut st = state.borrow_mut();
        if st.clicker.is_running() || st.picker.is_active() || st.is_recording {
            return;
        }
        st.highlight.hide();
        st.picker_purpose = purpose;
        hotkey::set_hotkey_enabled(false);
        let hwnd = st.hwnd;
        let hud_mode = match purpose {
            PickerPurpose::MultiWindow => HudMode::WindowSelect,
            _ => HudMode::LocationAndColor,
        };
        st.picker.start(hwnd, hud_mode, "");
        hotkey::set_picker_active(true);
        hwnd
    };
    unsafe {
        ShowWindow(hwnd, SW_MINIMIZE);
    }
}

fn finish_picker(state: &RefCell<AppState>, picked: Option<(i32, i32)>) {
    let (hwnd, purpose) = {
        let mut st = state.borrow_mut();
        st.picker.stop();
        hotkey::set_picker_active(false);
        hotkey::set_hotkey_enabled(true);
        (st.hwnd, st.picker_purpose)
    };

    unsafe {
        ShowWindow(hwnd, SW_RESTORE);
        SetForegroundWindow(hwnd);
    }

    let Some((sx, sy)) = picked else {
        return;
    };

    let _guard = SuppressEditGuard::enter();
    let mut st_ref = state.borrow_mut();
    let st = &mut *st_ref;
    match purpose {
        PickerPurpose::SingleLocation => {
            st.config.x = sx;
            st.config.y = sy;
            st.config.cursor_mode = crate::config::CursorMode::Picked;
            if let Some(c) = st.controls.as_ref() {
                set_check(c.single.radio_cur_pos, false);
                set_check(c.single.radio_pick_pos, true);
                set_window_text(c.single.edit_x, &sx.to_string());
                set_window_text(c.single.edit_y, &sy.to_string());
            }
            st.status_hint = Some(format!("Picked location ({sx}, {sy})"));
        }
        PickerPurpose::SingleColor => {
            let rgb = read_screen_pixel(sx, sy).unwrap_or(0);
            let prev_cond = st.controls.as_ref().map_or(
                st.config.single_adv.color.condition,
                |c| get_color_condition_combo(c.single.combo_color),
            );
            let cond = if prev_cond == ColorCondition::Off {
                ColorCondition::WaitUntilMatch
            } else {
                prev_cond
            };
            st.config.single_adv.color.condition = cond;
            st.config.single_adv.color.x = sx;
            st.config.single_adv.color.y = sy;
            st.config.single_adv.color.rgb = rgb;
            if let Some(c) = st.controls.as_ref() {
                set_color_condition_combo(c.single.combo_color, cond);
                set_window_text(c.single.edit_cx, &sx.to_string());
                set_window_text(c.single.edit_cy, &sy.to_string());
                set_window_text(c.single.edit_crgb, &format_rgb_hex(rgb));
                for h in [
                    c.single.edit_cx,
                    c.single.edit_cy,
                    c.single.btn_cpick,
                    c.single.edit_crgb,
                    c.single.edit_ctol,
                ] {
                    set_enabled(h, true);
                }
            }
            st.status_hint = Some(format!(
                "Picked color {} at ({sx}, {sy})",
                format_rgb_hex(rgb)
            ));
        }
        PickerPurpose::MultiAdd => {
            let (px, py) = screen_to_multi_space(&st.config.multi_adv, sx, sy);
            let adv = st.config.multi_adv.expanded;
            let mut new_pt = if let Some(c) = st.controls.as_ref() {
                let mut pt = c.multi.read_point_lenient(&ClickPoint::default(), adv);
                pt.enabled = true;
                if pt.action == PointAction::KeyPress {
                    pt.action = PointAction::Single;
                }
                pt
            } else {
                ClickPoint::default()
            };
            new_pt.x = px;
            new_pt.y = py;
            st.config.points.push(new_pt);
            let new_idx = st.config.points.len() - 1;
            if let Some(c) = st.controls.as_mut() {
                c.multi.rebuild_listview(&st.config.points, adv);
                c.multi.select_row(new_idx);
                c.multi.load_point_into_editor(&st.config.points[new_idx], adv);
                c.multi.update_buttons_enabled(
                    st.config.points.len(),
                    Some(new_idx),
                    st.clicker.is_running(),
                    adv,
                );
            }
            st.profile_dirty = true;
            st.status_hint = Some(format!("Added point #{} ({px}, {py})", new_idx + 1));
        }
        PickerPurpose::MultiEditSelected => {
            let (px, py) = screen_to_multi_space(&st.config.multi_adv, sx, sy);
            let adv = st.config.multi_adv.expanded;
            if let Some(c) = st.controls.as_mut() {
                set_window_text(c.multi.edit_x, &px.to_string());
                set_window_text(c.multi.edit_y, &py.to_string());
                if let Some(idx) = c.multi.selected_row() {
                    if let Some(pt) = st.config.points.get_mut(idx) {
                        pt.x = px;
                        pt.y = py;
                        c.multi.update_row(idx, pt, adv);
                        st.profile_dirty = true;
                    }
                }
            }
            st.status_hint = Some(format!("Updated X, Y to ({px}, {py})"));
        }
        PickerPurpose::MultiEditEnd => {
            let (px, py) = screen_to_multi_space(&st.config.multi_adv, sx, sy);
            let adv = st.config.multi_adv.expanded;
            if let Some(c) = st.controls.as_mut() {
                set_window_text(c.multi.edit_x2, &px.to_string());
                set_window_text(c.multi.edit_y2, &py.to_string());
                if let Some(idx) = c.multi.selected_row() {
                    if let Some(pt) = st.config.points.get_mut(idx) {
                        pt.x2 = px;
                        pt.y2 = py;
                        c.multi.update_row(idx, pt, adv);
                        st.profile_dirty = true;
                    }
                }
            }
            st.status_hint = Some(format!("Updated drag end to ({px}, {py})"));
        }
        PickerPurpose::MultiPointColor => {
            let rgb = read_screen_pixel(sx, sy).unwrap_or(0);
            let (cx, cy) = screen_to_multi_space(&st.config.multi_adv, sx, sy);
            let adv = st.config.multi_adv.expanded;
            if let Some(c) = st.controls.as_mut() {
                let prev_cond = get_color_condition_combo(c.multi.combo_color);
                let cond = if prev_cond == ColorCondition::Off {
                    ColorCondition::WaitUntilMatch
                } else {
                    prev_cond
                };
                set_color_condition_combo(c.multi.combo_color, cond);
                set_window_text(c.multi.edit_cx, &cx.to_string());
                set_window_text(c.multi.edit_cy, &cy.to_string());
                set_window_text(c.multi.edit_crgb, &format_rgb_hex(rgb));
                for h in [
                    c.multi.edit_cx,
                    c.multi.edit_cy,
                    c.multi.btn_cpick,
                    c.multi.edit_crgb,
                    c.multi.edit_ctol,
                ] {
                    set_enabled(h, true);
                }
                set_enabled(c.multi.edit_ctout, cond == ColorCondition::WaitUntilMatch);
                if let Some(idx) = c.multi.selected_row() {
                    if let Some(pt) = st.config.points.get_mut(idx) {
                        pt.color.condition = cond;
                        pt.color.x = cx;
                        pt.color.y = cy;
                        pt.color.rgb = rgb;
                        c.multi.update_row(idx, pt, adv);
                        st.profile_dirty = true;
                    }
                }
            }
            st.status_hint = Some(format!(
                "Point color {} at ({cx}, {cy})",
                format_rgb_hex(rgb)
            ));
        }
        PickerPurpose::MultiWindow => {
            let Some(target) = root_window_at(sx, sy, hwnd) else {
                st.status_hint = Some("No target window found under cursor.".to_string());
                refresh_status_and_title(st, false);
                return;
            };
            let was_enabled = st.config.multi_adv.window_binding.enabled;
            let prev_hwnd = if was_enabled {
                resolve_window(&st.config.multi_adv.window_binding)
            } else {
                None
            };
            if let Some(ph) = prev_hwnd {
                if ph != target {
                    convert_points_space(&mut st.config.points, ph, false);
                    convert_points_space(&mut st.config.points, target, true);
                }
            } else if !st.config.points.is_empty() {
                convert_points_space(&mut st.config.points, target, true);
            }

            let binding = describe_window(target);
            let label = binding.display_label();
            st.config.multi_adv.window_binding = binding;
            let adv = st.config.multi_adv.expanded;
            if let Some(c) = st.controls.as_mut() {
                set_check(c.multi.chk_win, true);
                set_window_text(c.multi.edit_win, &label);
                c.multi.rebuild_listview(&st.config.points, adv);
                if let Some(idx) = c.multi.selected_row().or_else(|| {
                    if st.config.points.is_empty() { None } else { Some(0) }
                }) {
                    c.multi.select_row(idx);
                    c.multi.load_point_into_editor(&st.config.points[idx], adv);
                }
            }
            st.profile_dirty = true;
            st.status_hint = Some(format!("Bound: {label}"));
        }
    }

    refresh_status_and_title(st, false);
}

fn handle_multi_add(st: &mut AppState) {
    if st.clicker.is_running() {
        return;
    }
    let _guard = SuppressEditGuard::enter();
    let adv = st.config.multi_adv.expanded;
    let fallback = st
        .controls
        .as_ref()
        .and_then(|c| c.multi.selected_row())
        .and_then(|i| st.config.points.get(i))
        .cloned()
        .unwrap_or_default();

    let mut new_pt = if let Some(c) = st.controls.as_ref() {
        c.multi.read_point_lenient(&fallback, adv)
    } else {
        fallback
    };
    new_pt.enabled = true;
    st.config.points.push(new_pt);
    let idx = st.config.points.len() - 1;
    if let Some(c) = st.controls.as_mut() {
        c.multi.rebuild_listview(&st.config.points, adv);
        c.multi.select_row(idx);
        c.multi.load_point_into_editor(&st.config.points[idx], adv);
        c.multi
            .update_buttons_enabled(st.config.points.len(), Some(idx), false, adv);
    }
    st.profile_dirty = true;
    st.status_hint = Some(format!("Added step #{}", idx + 1));
    refresh_status_and_title(st, false);
}

fn handle_multi_delete(st: &mut AppState) {
    if st.clicker.is_running() {
        return;
    }
    let _guard = SuppressEditGuard::enter();
    let adv = st.config.multi_adv.expanded;
    let sel = st.controls.as_ref().and_then(|c| c.multi.selected_row());
    let Some(idx) = sel else {
        return;
    };
    if idx >= st.config.points.len() {
        return;
    }
    st.config.points.remove(idx);

    let len = st.config.points.len();
    let next_sel = if len == 0 {
        None
    } else {
        Some(idx.min(len - 1))
    };

    if let Some(c) = st.controls.as_mut() {
        c.multi.rebuild_listview(&st.config.points, adv);
        if let Some(ns) = next_sel {
            c.multi.select_row(ns);
            c.multi.load_point_into_editor(&st.config.points[ns], adv);
        } else {
            c.multi.load_point_into_editor(&ClickPoint::default(), adv);
        }
        c.multi.update_buttons_enabled(len, next_sel, false, adv);
    }
    st.profile_dirty = true;
    st.status_hint = Some("Deleted step".to_string());
    refresh_status_and_title(st, false);
}

fn handle_multi_move(st: &mut AppState, delta: isize) {
    if st.clicker.is_running() {
        return;
    }
    let _guard = SuppressEditGuard::enter();
    let adv = st.config.multi_adv.expanded;
    let Some(idx) = st.controls.as_ref().and_then(|c| c.multi.selected_row()) else {
        return;
    };
    let target = idx as isize + delta;
    if target < 0 || target as usize >= st.config.points.len() {
        return;
    }
    let new_idx = target as usize;
    st.config.points.swap(idx, new_idx);
    if let Some(c) = st.controls.as_mut() {
        c.multi.rebuild_listview(&st.config.points, adv);
        c.multi.select_row(new_idx);
        c.multi
            .load_point_into_editor(&st.config.points[new_idx], adv);
        c.multi.update_buttons_enabled(
            st.config.points.len(),
            Some(new_idx),
            false,
            adv,
        );
    }
    st.profile_dirty = true;
    refresh_status_and_title(st, false);
}

fn handle_multi_clear(st: &mut AppState) {
    if st.clicker.is_running() {
        return;
    }
    let _guard = SuppressEditGuard::enter();
    let adv = st.config.multi_adv.expanded;
    st.config.points.clear();
    if let Some(c) = st.controls.as_mut() {
        c.multi.rebuild_listview(&st.config.points, adv);
        c.multi.load_point_into_editor(&ClickPoint::default(), adv);
        c.multi.update_buttons_enabled(0, None, false, adv);
    }
    st.profile_dirty = true;
    st.status_hint = Some("Cleared all steps".to_string());
    refresh_status_and_title(st, false);
}

fn handle_multi_highlight(st: &mut AppState) -> Result<(), String> {
    if st.clicker.is_running() {
        return Ok(());
    }
    let adv = st.config.multi_adv.expanded;
    let Some(idx) = st.controls.as_ref().and_then(|c| c.multi.selected_row()) else {
        return Ok(());
    };
    let Some(base_pt) = st.config.points.get(idx) else {
        return Ok(());
    };
    let pt = if let Some(c) = st.controls.as_ref() {
        c.multi.read_point_lenient(base_pt, adv)
    } else {
        base_pt.clone()
    };
    if pt.action == PointAction::KeyPress {
        st.status_hint = Some("Key step has no screen position".to_string());
        refresh_status_and_title(st, false);
        return Ok(());
    }
    let p1 = multi_to_screen(&st.config.multi_adv, pt.x, pt.y)?;
    let p2 = if pt.action == PointAction::Drag {
        Some(multi_to_screen(&st.config.multi_adv, pt.x2, pt.y2)?)
    } else {
        None
    };
    st.highlight.show(p1, p2);
    st.status_hint = Some(format!("Highlighted step #{}", idx + 1));
    refresh_status_and_title(st, false);
    Ok(())
}

fn handle_multi_jump(st: &mut AppState) -> Result<(), String> {
    if st.clicker.is_running() {
        return Ok(());
    }
    let adv = st.config.multi_adv.expanded;
    let Some(idx) = st.controls.as_ref().and_then(|c| c.multi.selected_row()) else {
        return Ok(());
    };
    let Some(base_pt) = st.config.points.get(idx) else {
        return Ok(());
    };
    let pt = if let Some(c) = st.controls.as_ref() {
        c.multi.read_point_lenient(base_pt, adv)
    } else {
        base_pt.clone()
    };
    if pt.action == PointAction::KeyPress {
        st.status_hint = Some("Key step has no screen position".to_string());
        refresh_status_and_title(st, false);
        return Ok(());
    }
    let (sx, sy) = multi_to_screen(&st.config.multi_adv, pt.x, pt.y)?;
    unsafe {
        SetCursorPos(sx, sy);
    }
    st.status_hint = Some(format!("Moved cursor to ({sx}, {sy})"));
    refresh_status_and_title(st, false);
    Ok(())
}

fn start_macro_recording(state: &RefCell<AppState>) {
    let hwnd = {
        let mut st = state.borrow_mut();
        if st.clicker.is_running() || st.picker.is_active() || st.is_recording {
            return;
        }
        st.highlight.hide();
        st.is_recording = true;
        hotkey::set_hotkey_enabled(false);
        let hk_label = format_hotkey(st.config.hotkey);
        let hwnd = st.hwnd;
        st.picker.start(
            hwnd,
            HudMode::RecordingBanner,
            &format!("Запись (0 событий) - Esc или {hk_label} для стопа"),
        );
        hotkey::start_recording();
        st.status_hint = Some("Идёт запись макроса...".to_string());
        refresh_status_and_title(&mut st, false);
        hwnd
    };
    unsafe {
        ShowWindow(hwnd, SW_MINIMIZE);
    }
}

fn finish_macro_recording(state: &RefCell<AppState>) {
    let (hwnd, events) = {
        let mut st = state.borrow_mut();
        if !st.is_recording {
            return;
        }
        st.is_recording = false;
        st.picker.stop();
        let events = hotkey::stop_recording_and_take();
        hotkey::set_hotkey_enabled(true);
        (st.hwnd, events)
    };

    unsafe {
        ShowWindow(hwnd, SW_RESTORE);
        SetForegroundWindow(hwnd);
    }

    let mut st_ref = state.borrow_mut();
    let st = &mut *st_ref;

    let rel_hwnd = if st.config.multi_adv.window_binding.enabled {
        resolve_window(&st.config.multi_adv.window_binding)
    } else {
        None
    };
    let steps = compile_recorded_events(&events, rel_hwnd);
    let added_count = steps.len();
    if added_count > 0 {
        let _guard = SuppressEditGuard::enter();
        let insert_idx = st.config.points.len();
        st.config.points.extend(steps);
        let adv = st.config.multi_adv.expanded;
        if let Some(c) = st.controls.as_mut() {
            c.multi.rebuild_listview(&st.config.points, adv);
            c.multi.select_row(insert_idx);
            c.multi
                .load_point_into_editor(&st.config.points[insert_idx], adv);
            c.multi.update_buttons_enabled(
                st.config.points.len(),
                Some(insert_idx),
                false,
                adv,
            );
        }
        st.profile_dirty = true;
        st.status_hint = Some(format!("Записано шагов: {added_count}"));
    } else {
        st.status_hint = Some("Запись остановлена (0 шагов)".to_string());
    }
    refresh_status_and_title(st, false);
}

fn sync_multi_editor_to_selected_point(st: &mut AppState) {
    if SUPPRESS_EDIT.load(Ordering::Acquire) {
        return;
    }
    let adv = st.config.multi_adv.expanded;
    let Some(c) = st.controls.as_ref() else {
        return;
    };
    set_enabled(c.multi.edit_delay_max, is_checked(c.multi.chk_random));

    if adv {
        let cond = get_color_condition_combo(c.multi.combo_color);
        let c_active = cond != ColorCondition::Off;
        for h in [
            c.multi.edit_cx,
            c.multi.edit_cy,
            c.multi.btn_cpick,
            c.multi.edit_crgb,
            c.multi.edit_ctol,
        ] {
            set_enabled(h, c_active);
        }
        set_enabled(c.multi.edit_ctout, cond == ColorCondition::WaitUntilMatch);
    }

    let Some(idx) = c.multi.selected_row() else {
        return;
    };
    if idx >= st.config.points.len() {
        return;
    }
    let updated = c.multi.read_point_lenient(&st.config.points[idx], adv);
    if st.config.points[idx] != updated {
        st.config.points[idx] = updated.clone();
        c.multi.update_row(idx, &updated, adv);
        st.profile_dirty = true;
        refresh_status_and_title(st, false);
    }
}

fn pick_profile_path(parent: HWND, save: bool, initial_name: Option<&Path>) -> Option<PathBuf> {
    let filter: Vec<u16> = "Macro Profiles (*.ini)\0*.ini\0All Files (*.*)\0*.*\0\0"
        .encode_utf16()
        .collect();
    let mut file_buf = vec![0u16; 512];
    if let Some(name) = initial_name.and_then(|p| p.file_name()) {
        let w = to_wide(&name.to_string_lossy());
        let len = w.len().min(file_buf.len() - 1);
        file_buf[..len].copy_from_slice(&w[..len]);
    } else if save {
        let default_name = to_wide("macro.ini");
        let len = default_name.len().min(file_buf.len() - 1);
        file_buf[..len].copy_from_slice(&default_name[..len]);
    }

    let init_dir = initial_name
        .and_then(|p| p.parent())
        .map(|d| to_wide(&d.to_string_lossy()))
        .or_else(|| {
            std::env::current_exe()
                .ok()
                .and_then(|p| p.parent().map(|d| to_wide(&d.to_string_lossy())))
        });
    let title = to_wide(if save {
        "Save Multi-Point profile"
    } else {
        "Load Multi-Point profile"
    });
    let def_ext = to_wide("ini");

    let mut ofn = unsafe { std::mem::zeroed::<OPENFILENAMEW>() };
    ofn.lStructSize = size_of::<OPENFILENAMEW>() as u32;
    ofn.hwndOwner = parent;
    ofn.lpstrFilter = filter.as_ptr();
    ofn.lpstrFile = file_buf.as_mut_ptr();
    ofn.nMaxFile = file_buf.len() as u32;
    ofn.lpstrInitialDir = init_dir.as_ref().map_or(std::ptr::null(), |v| v.as_ptr());
    ofn.lpstrTitle = title.as_ptr();
    ofn.lpstrDefExt = def_ext.as_ptr();
    ofn.Flags = if save {
        OFN_OVERWRITEPROMPT | OFN_PATHMUSTEXIST | OFN_NOCHANGEDIR
    } else {
        OFN_FILEMUSTEXIST | OFN_PATHMUSTEXIST | OFN_HIDEREADONLY | OFN_NOCHANGEDIR
    };

    let ok = unsafe {
        if save {
            GetSaveFileNameW(&mut ofn)
        } else {
            GetOpenFileNameW(&mut ofn)
        }
    };
    if ok == 0 {
        return None;
    }
    let end = file_buf.iter().position(|&c| c == 0).unwrap_or(file_buf.len());
    Some(PathBuf::from(String::from_utf16_lossy(&file_buf[..end])))
}

fn handle_multi_save_dialog(state: &RefCell<AppState>, hwnd: HWND) {
    let (prep, current_path) = {
        let mut st_ref = state.borrow_mut();
        let st = &mut *st_ref;
        if st.clicker.is_running() {
            return;
        }
        let res = st
            .controls
            .as_ref()
            .ok_or_else(|| "Controls not initialized".to_string())
            .and_then(|c| c.multi.build_job(&mut st.config))
            .map(|_| st.config.clone());
        (res, st.profile_path.clone())
    };
    let cfg = match prep {
        Ok(c) => c,
        Err(err) => {
            show_error(hwnd, "Save Profile", &err);
            return;
        }
    };

    hotkey::set_hotkey_enabled(false);
    let path_opt = pick_profile_path(hwnd, true, current_path.as_deref());
    hotkey::set_hotkey_enabled(true);

    let Some(path) = path_opt else {
        return;
    };
    if let Err(err) = cfg.save_multipoint_profile(&path) {
        show_error(hwnd, "Save Profile", &err);
        return;
    }

    let mut st = state.borrow_mut();
    st.profile_path = Some(path.clone());
    st.profile_dirty = false;
    let name = path
        .file_name()
        .map(|n| n.to_string_lossy().into_owned())
        .unwrap_or_else(|| "profile.ini".to_string());
    st.status_hint = Some(format!("Saved {name}"));
    refresh_status_and_title(&mut st, false);
}

fn handle_multi_load_dialog(state: &RefCell<AppState>, hwnd: HWND) {
    let (mut cfg_copy, current_path) = {
        let st = state.borrow();
        if st.clicker.is_running() {
            return;
        }
        (st.config.clone(), st.profile_path.clone())
    };

    hotkey::set_hotkey_enabled(false);
    let path_opt = pick_profile_path(hwnd, false, current_path.as_deref());
    hotkey::set_hotkey_enabled(true);

    let Some(path) = path_opt else {
        return;
    };
    if let Err(err) = cfg_copy.load_multipoint_profile(&path) {
        show_error(hwnd, "Load Profile", &err);
        return;
    }

    let dpi = unsafe { GetDpiForWindow(hwnd) }.max(96);
    {
        let _guard = SuppressEditGuard::enter();
        let mut st = state.borrow_mut();
        st.config.multi_repeat_mode = cfg_copy.multi_repeat_mode;
        st.config.multi_repeat_times = cfg_copy.multi_repeat_times;
        st.config.multi_adv.window_binding = cfg_copy.multi_adv.window_binding;
        st.config.multi_adv.start_delay = cfg_copy.multi_adv.start_delay;
        st.config.multi_adv.time_limit = cfg_copy.multi_adv.time_limit;
        st.config.points = cfg_copy.points;
        st.profile_path = Some(path.clone());
        st.profile_dirty = false;

        let cfg_snap = st.config.clone();
        if let Some(c) = st.controls.as_mut() {
            c.multi.apply_config(&cfg_snap, dpi);
        }
        let name = path
            .file_name()
            .map(|n| n.to_string_lossy().into_owned())
            .unwrap_or_else(|| "profile.ini".to_string());
        st.status_hint = Some(format!("Loaded {name}"));
        st.config.save_if_exists();
        refresh_status_and_title(&mut st, false);
    }
}

fn restore_from_tray(st: &mut AppState) {
    let hwnd = st.hwnd;
    st.tray.remove(hwnd);
    unsafe {
        ShowWindow(hwnd, SW_SHOW);
        ShowWindow(hwnd, SW_RESTORE);
        SetForegroundWindow(hwnd);
    }
}

fn format_window_title(st: &AppState) -> String {
    if st.config.active_mode == ActiveMode::Multi {
        let name = st
            .profile_path
            .as_ref()
            .and_then(|p| p.file_name())
            .map(|n| n.to_string_lossy().into_owned())
            .unwrap_or_else(|| "Unsaved".to_string());
        let mark = if st.profile_dirty { "*" } else { "" };
        format!("Stukach — [{name}]{mark}")
    } else {
        "Stukach".to_string()
    }
}

fn compute_status_parts(st: &AppState) -> [String; 3] {
    let running = st.clicker.is_running();
    let tel = st.clicker.telemetry();
    let clicks = tel.clicks_done.load(Ordering::Acquire);
    let cycles = tel.cycles_done.load(Ordering::Acquire);
    let phase = ClickerPhase::from_u8(tel.phase.load(Ordering::Acquire));
    let detail = tel.detail_secs.load(Ordering::Acquire);

    let p0 = if st.is_recording {
        format!("Recording ({} events)...", hotkey::recorded_event_count())
    } else if running {
        match phase {
            ClickerPhase::Countdown => format!("Starting in {detail}s..."),
            ClickerPhase::WaitingSchedule => "Waiting schedule...".to_string(),
            ClickerPhase::PausedWorkCycle => format!("Paused ({detail}s)..."),
            ClickerPhase::WaitingColor => "Waiting pixel color...".to_string(),
            ClickerPhase::WindowNotFound => "Waiting target window...".to_string(),
            ClickerPhase::Running | ClickerPhase::Idle => {
                if detail > 0 {
                    format!("Running ({detail}s left)")
                } else {
                    "Running...".to_string()
                }
            }
        }
    } else if let Some(hint) = &st.status_hint {
        hint.clone()
    } else {
        "Ready".to_string()
    };

    let p1 = if st.config.active_mode == ActiveMode::Multi {
        if running || clicks > 0 || cycles > 0 {
            format!("Clicks: {clicks} | Cyc: {cycles}")
        } else {
            let enabled = st.config.points.iter().filter(|p| p.enabled).count();
            format!("Steps: {enabled}/{}", st.config.points.len())
        }
    } else {
        format!("Clicks: {clicks}")
    };

    let hk = format_hotkey(st.config.hotkey);
    let p2 = match st.config.active_mode {
        ActiveMode::Single => {
            if st.config.single_adv.expanded && st.config.single_adv.hold_to_click {
                format!("Hold | {hk}")
            } else {
                format!("Single | {hk}")
            }
        }
        ActiveMode::Multi => {
            if let Some(name) = st
                .profile_path
                .as_ref()
                .and_then(|p| p.file_name())
                .map(|n| n.to_string_lossy().into_owned())
            {
                let mark = if st.profile_dirty { "*" } else { "" };
                format!("{name}{mark} | {hk}")
            } else {
                format!("Multi | {hk}")
            }
        }
    };

    [p0, p1, p2]
}

fn refresh_status_and_title(st: &mut AppState, force: bool) {
    let title = format_window_title(st);
    set_window_text(st.hwnd, &title);

    let parts = compute_status_parts(st);
    if let Some(c) = st.controls.as_ref() {
        for (idx, text) in parts.iter().enumerate() {
            if force || st.last_sb_parts[idx] != *text {
                let w = to_wide(text);
                unsafe {
                    SendMessageW(c.statusbar, SB_SETTEXTW, idx, w.as_ptr() as LPARAM);
                }
                st.last_sb_parts[idx] = text.clone();
            }
        }
    }

    let tip = format!("Stukach — {} ({})", parts[0], parts[1]);
    if st.last_tray_tip != tip {
        st.tray.update_tip(st.hwnd, &tip);
        st.last_tray_tip = tip;
    }
}

unsafe extern "system" fn page_wnd_proc(
    hwnd: HWND,
    msg: u32,
    wparam: WPARAM,
    lparam: LPARAM,
) -> LRESULT {
    match msg {
        WM_ERASEBKGND | WM_PRINTCLIENT => unsafe {
            let mut rc = std::mem::zeroed::<RECT>();
            GetClientRect(hwnd, &mut rc);
            FillRect(wparam as HDC, &rc, GetSysColorBrush(COLOR_WINDOW));
            1
        },
        WM_PAINT => unsafe {
            let mut ps = std::mem::zeroed::<PAINTSTRUCT>();
            let hdc = BeginPaint(hwnd, &mut ps);
            FillRect(hdc, &ps.rcPaint, GetSysColorBrush(COLOR_WINDOW));
            EndPaint(hwnd, &ps);
            0
        },
        WM_CTLCOLORSTATIC | WM_CTLCOLORBTN => unsafe {
            let hdc = wparam as HDC;
            SetBkMode(hdc, OPAQUE as i32);
            SetBkColor(hdc, GetSysColor(COLOR_WINDOW));
            SetTextColor(hdc, GetSysColor(COLOR_WINDOWTEXT));
            GetSysColorBrush(COLOR_WINDOW) as LRESULT
        },
        WM_COMMAND | WM_NOTIFY => unsafe {
            let parent = GetParent(hwnd);
            if !parent.is_null() {
                return SendMessageW(parent, msg, wparam, lparam);
            }
            0
        },
        _ => unsafe { DefDlgProcW(hwnd, msg, wparam, lparam) },
    }
}

unsafe extern "system" fn apply_font_child(hwnd: HWND, lparam: LPARAM) -> i32 {
    unsafe {
        SendMessageW(hwnd, WM_SETFONT, lparam as WPARAM, 1);
    }
    1
}

fn color_hint(cond: ColorCondition) -> &'static str {
    match cond {
        ColorCondition::Off => "Триггер по цвету выкл.",
        ColorCondition::WaitUntilMatch => "Ждать совпадения пикселя с #RRGGBB",
        ColorCondition::OnlyIfMatch => "Кликать, пока пиксель совпадает",
        ColorCondition::OnlyIfDifferent => "Кликать, если пиксель отличается",
    }
}

fn sd_hint(mode: StartDelayMode) -> &'static str {
    match mode {
        StartDelayMode::None => "Отложенный старт: выкл.",
        StartDelayMode::Fixed => "Отложенный старт: фикс. пауза (с)",
        StartDelayMode::Random => "Отложенный старт: случ. пауза (с)",
    }
}

fn tl_hint(mode: TimeLimitMode) -> &'static str {
    match mode {
        TimeLimitMode::None => "Лимит времени: выкл.",
        TimeLimitMode::FixedDuration => "Авто-стоп через заданное время",
        TimeLimitMode::RandomDuration => "Авто-стоп через случ. время",
        TimeLimitMode::Schedule => "Расписание ЧЧ:ММ-ЧЧ:ММ",
        TimeLimitMode::WorkPause => "Циклы Работа / Пауза (с)",
    }
}

fn action_hint(act: PointAction) -> &'static str {
    match act {
        PointAction::Single => "Действие: одиночный клик",
        PointAction::Double => "Действие: двойной клик",
        PointAction::Hold => "Действие: удержание (Hold мс)",
        PointAction::Drag => "Действие: перетаскивание (Dur мс)",
        PointAction::ScrollUp => "Действие: скролл вверх",
        PointAction::ScrollDown => "Действие: скролл вниз",
        PointAction::KeyPress => "Действие: нажатие клавиши (Hold мс)",
    }
}

unsafe extern "system" fn main_wnd_proc(
    hwnd: HWND,
    msg: u32,
    wparam: WPARAM,
    lparam: LPARAM,
) -> LRESULT {
    let ptr = unsafe { GetWindowLongPtrW(hwnd, GWLP_USERDATA) as *const RefCell<AppState> };
    if ptr.is_null() {
        return unsafe { DefWindowProcW(hwnd, msg, wparam, lparam) };
    }
    let state = unsafe { &*ptr };

    match msg {
        WM_TIMER => {
            if wparam == TIMER_STATUS_ID {
                if let Ok(mut st) = state.try_borrow_mut() {
                    let parts = compute_status_parts(&st);
                    if parts != st.last_sb_parts {
                        refresh_status_and_title(&mut st, false);
                    }
                }
            }
            0
        }
        WM_SIZE => {
            if wparam == SIZE_MINIMIZED as WPARAM {
                let mut hide_to_tray = false;
                if let Ok(mut st) = state.try_borrow_mut() {
                    if st.config.minimize_to_tray && !st.picker.is_active() && !st.is_recording {
                        let tip = format!(
                            "Stukach — {}",
                            compute_status_parts(&st)[0]
                        );
                        let icon = st.icon_small;
                        st.tray.show_icon(hwnd, icon, &tip);
                        st.last_tray_tip = tip;
                        hide_to_tray = true;
                    }
                }
                if hide_to_tray {
                    unsafe {
                        ShowWindow(hwnd, SW_HIDE);
                    }
                }
            }
            0
        }
        WM_APP_TRAY => {
            let event = (lparam as u32) & 0xFFFF;
            match event {
                WM_LBUTTONDBLCLK => {
                    let mut st = state.borrow_mut();
                    restore_from_tray(&mut st);
                }
                WM_RBUTTONUP => {
                    let running = state.borrow().clicker.is_running();
                    let cmd = TrayManager::show_context_menu(hwnd, running);
                    match cmd {
                        TRAY_CMD_SHOW => {
                            let mut st = state.borrow_mut();
                            restore_from_tray(&mut st);
                        }
                        TRAY_CMD_TOGGLE => {
                            toggle_clicking_with_dialog(state, hwnd);
                        }
                        TRAY_CMD_EXIT => unsafe {
                            SendMessageW(hwnd, WM_CLOSE, 0, 0);
                        },
                        _ => {}
                    }
                }
                _ => {}
            }
            0
        }
        WM_NOTIFY => {
            let nmhdr = unsafe { &*(lparam as *const NMHDR) };
            if nmhdr.idFrom == ID_TAB_MODE as usize && nmhdr.code == TCN_SELCHANGE {
                let dpi = unsafe { GetDpiForWindow(hwnd) }.max(96);
                let mut st = state.borrow_mut();
                sync_all_lenient(&mut st);
                let sel = st.controls.as_ref().map_or(0, |c| unsafe {
                    SendMessageW(c.tab_mode, TCM_GETCURSEL, 0, 0)
                });
                let mode = if sel == 1 {
                    ActiveMode::Multi
                } else {
                    ActiveMode::Single
                };
                st.config.active_mode = mode;
                st.status_hint = None;
                sync_hold_mode_hook(&st.config);
                if let Some(c) = st.controls.as_ref() {
                    switch_tab_pages(c, mode);
                }
                update_window_layout(&mut st, dpi, None);
                refresh_status_and_title(&mut st, true);
                return 0;
            }
            if nmhdr.idFrom == ID_MP_LIST as usize && nmhdr.code == LVN_ITEMCHANGED {
                if SUPPRESS_EDIT.load(Ordering::Acquire) {
                    return 0;
                }
                let nmlv = unsafe { &*(lparam as *const NMLISTVIEW) };
                let old_chk = (nmlv.uOldState & LVIS_STATEIMAGEMASK) >> 12;
                let new_chk = (nmlv.uNewState & LVIS_STATEIMAGEMASK) >> 12;
                let chk_changed =
                    nmlv.iItem >= 0 && old_chk != 0 && new_chk != 0 && old_chk != new_chk;
                let newly_selected = (nmlv.uNewState & LVIS_SELECTED) != 0
                    && (nmlv.uOldState & LVIS_SELECTED) == 0;
                let deselected = (nmlv.uNewState & LVIS_SELECTED) == 0
                    && (nmlv.uOldState & LVIS_SELECTED) != 0;

                if chk_changed {
                    let mut st = state.borrow_mut();
                    let idx = nmlv.iItem as usize;
                    let checked = new_chk == 2;
                    if let Some(pt) = st.config.points.get_mut(idx) {
                        if pt.enabled != checked {
                            pt.enabled = checked;
                            st.profile_dirty = true;
                        }
                    }
                    refresh_status_and_title(&mut st, false);
                }
                if newly_selected || deselected {
                    let _guard = SuppressEditGuard::enter();
                    let mut st_ref = state.borrow_mut();
                    let st = &mut *st_ref;
                    let running = st.clicker.is_running();
                    let adv = st.config.multi_adv.expanded;
                    if let Some(c) = st.controls.as_mut() {
                        let sel = c.multi.selected_row();
                        if let Some(idx) = sel {
                            if let Some(pt) = st.config.points.get(idx).cloned() {
                                c.multi.load_point_into_editor(&pt, adv);
                            }
                        }
                        c.multi
                            .update_buttons_enabled(st.config.points.len(), sel, running, adv);
                    }
                }
                return 0;
            }
            0
        }
        WM_COMMAND => {
            let id = (wparam & 0xFFFF) as i32;
            let code = ((wparam >> 16) & 0xFFFF) as u32;
            match code {
                BN_CLICKED => match id {
                    ID_BTN_START => {
                        let should_start = !state.borrow().clicker.is_running();
                        if should_start {
                            toggle_clicking_with_dialog(state, hwnd);
                        }
                    }
                    ID_BTN_STOP => {
                        let mut st = state.borrow_mut();
                        stop_clicking(&mut st);
                    }
                    ID_BTN_HOTKEY => {
                        let (cur_hk, topmost) = {
                            let st = state.borrow();
                            if st.clicker.is_running() {
                                return 0;
                            }
                            (st.config.hotkey, st.config.topmost)
                        };
                        hotkey::set_hotkey_enabled(false);
                        if let Some(new_hk) = open_hotkey_dialog(hwnd, cur_hk, topmost) {
                            let mut st = state.borrow_mut();
                            st.config.hotkey = new_hk;
                            hotkey::set_active_hotkey(new_hk);
                            if let Some(c) = st.controls.as_ref() {
                                update_hotkey_labels(c, new_hk);
                            }
                            st.config.save_if_exists();
                            refresh_status_and_title(&mut st, false);
                        }
                        hotkey::set_hotkey_enabled(true);
                    }
                    ID_BTN_TOPMOST => {
                        let mut st = state.borrow_mut();
                        st.config.topmost = !st.config.topmost;
                        let topmost = st.config.topmost;
                        if let Some(c) = st.controls.as_ref() {
                            update_topmost_ui(hwnd, c.btn_topmost, topmost);
                        }
                        st.config.save_if_exists();
                    }
                    ID_BTN_PICK => start_picker(state, PickerPurpose::SingleLocation),
                    ID_SP_BTN_CPICK => start_picker(state, PickerPurpose::SingleColor),
                    ID_SP_CHK_ADV => {
                        if SUPPRESS_EDIT.load(Ordering::Acquire) {
                            return 0;
                        }
                        let dpi = unsafe { GetDpiForWindow(hwnd) }.max(96);
                        let mut st = state.borrow_mut();
                        if let Some(c) = st.controls.as_ref() {
                            st.config.single_adv.expanded = is_checked(c.single.chk_advanced);
                        }
                        sync_hold_mode_hook(&st.config);
                        update_window_layout(&mut st, dpi, None);
                        refresh_status_and_title(&mut st, false);
                    }
                    ID_SP_CHK_HOLD => {
                        if SUPPRESS_EDIT.load(Ordering::Acquire) {
                            return 0;
                        }
                        let mut st = state.borrow_mut();
                        if let Some(c) = st.controls.as_ref() {
                            st.config.single_adv.hold_to_click = is_checked(c.single.chk_hold);
                        }
                        sync_hold_mode_hook(&st.config);
                        st.status_hint = Some(if st.config.single_adv.hold_to_click {
                            "Hold-to-Click: клик пока зажат хоткей".to_string()
                        } else {
                            "Обычный режим (нажатие Старт/Стоп)".to_string()
                        });
                        refresh_status_and_title(&mut st, false);
                    }
                    ID_SP_CHK_OFFSET => {
                        if SUPPRESS_EDIT.load(Ordering::Acquire) {
                            return 0;
                        }
                        let mut st_ref = state.borrow_mut();
                        let st = &mut *st_ref;
                        if let Some(c) = st.controls.as_ref() {
                            let en = is_checked(c.single.chk_offset);
                            st.config.single_adv.offset_enabled = en;
                            set_enabled(c.single.edit_offset, en);
                        }
                        st.status_hint = Some(if st.config.single_adv.offset_enabled {
                            "Разброс включён (база фиксируется)".to_string()
                        } else {
                            "Разброс координат выкл.".to_string()
                        });
                        refresh_status_and_title(st, false);
                    }
                    ID_SP_BTN_HELP | ID_MP_BTN_HELP => {
                        let topmost = state.borrow().config.topmost;
                        hotkey::set_hotkey_enabled(false);
                        open_help_dialog(hwnd, topmost);
                        hotkey::set_hotkey_enabled(true);
                    }
                    ID_SP_CHK_TRAY => {
                        if SUPPRESS_EDIT.load(Ordering::Acquire) {
                            return 0;
                        }
                        let _guard = SuppressEditGuard::enter();
                        let mut st_ref = state.borrow_mut();
                        let st = &mut *st_ref;
                        if let Some(c) = st.controls.as_ref() {
                            let tray = is_checked(c.single.timing.chk_tray);
                            st.config.minimize_to_tray = tray;
                            set_check(c.multi.timing.chk_tray, tray);
                        }
                    }
                    ID_MP_CHK_ADV => {
                        if SUPPRESS_EDIT.load(Ordering::Acquire) {
                            return 0;
                        }
                        let dpi = unsafe { GetDpiForWindow(hwnd) }.max(96);
                        let mut st = state.borrow_mut();
                        if let Some(c) = st.controls.as_ref() {
                            st.config.multi_adv.expanded = is_checked(c.multi.chk_advanced);
                        }
                        update_window_layout(&mut st, dpi, None);
                        refresh_status_and_title(&mut st, false);
                    }
                    ID_MP_BTN_PICK_ADD => start_picker(state, PickerPurpose::MultiAdd),
                    ID_MP_BTN_ADD => {
                        let mut st = state.borrow_mut();
                        handle_multi_add(&mut st);
                    }
                    ID_MP_BTN_DEL => {
                        let mut st = state.borrow_mut();
                        handle_multi_delete(&mut st);
                    }
                    ID_MP_BTN_UP => {
                        let mut st = state.borrow_mut();
                        handle_multi_move(&mut st, -1);
                    }
                    ID_MP_BTN_DOWN => {
                        let mut st = state.borrow_mut();
                        handle_multi_move(&mut st, 1);
                    }
                    ID_MP_BTN_CLEAR => {
                        let mut st = state.borrow_mut();
                        handle_multi_clear(&mut st);
                    }
                    ID_MP_BTN_RECORD => start_macro_recording(state),
                    ID_MP_BTN_HIGHLIGHT => {
                        let res = {
                            let mut st = state.borrow_mut();
                            handle_multi_highlight(&mut st)
                        };
                        if let Err(err) = res {
                            show_error(hwnd, "Highlight", &err);
                        }
                    }
                    ID_MP_BTN_JUMP => {
                        let res = {
                            let mut st = state.borrow_mut();
                            handle_multi_jump(&mut st)
                        };
                        if let Err(err) = res {
                            show_error(hwnd, "Jump", &err);
                        }
                    }
                    ID_MP_BTN_SAVE => handle_multi_save_dialog(state, hwnd),
                    ID_MP_BTN_LOAD => handle_multi_load_dialog(state, hwnd),
                    ID_MP_BTN_PICK_CUR => start_picker(state, PickerPurpose::MultiEditSelected),
                    ID_MP_BTN_PICK2 => start_picker(state, PickerPurpose::MultiEditEnd),
                    ID_MP_BTN_CPICK => start_picker(state, PickerPurpose::MultiPointColor),
                    ID_MP_BTN_PICK_WIN => start_picker(state, PickerPurpose::MultiWindow),
                    ID_MP_BTN_CLR_WIN => {
                        let _guard = SuppressEditGuard::enter();
                        let mut st_ref = state.borrow_mut();
                        let st = &mut *st_ref;
                        if st.config.multi_adv.window_binding.enabled {
                            if let Some(wh) = resolve_window(&st.config.multi_adv.window_binding) {
                                convert_points_space(&mut st.config.points, wh, false);
                            }
                        }
                        st.config.multi_adv.window_binding = WindowBinding::default();
                        let adv = st.config.multi_adv.expanded;
                        if let Some(c) = st.controls.as_mut() {
                            set_check(c.multi.chk_win, false);
                            set_window_text(c.multi.edit_win, "(no window bound)");
                            c.multi.rebuild_listview(&st.config.points, adv);
                            if let Some(idx) = c.multi.selected_row().or_else(|| {
                                if st.config.points.is_empty() { None } else { Some(0) }
                            }) {
                                c.multi.select_row(idx);
                                c.multi.load_point_into_editor(&st.config.points[idx], adv);
                            }
                        }
                        st.profile_dirty = true;
                        st.status_hint = Some("Cleared window binding".to_string());
                        refresh_status_and_title(st, false);
                    }
                    ID_MP_CHK_WIN => {
                        if SUPPRESS_EDIT.load(Ordering::Acquire) {
                            return 0;
                        }
                        let _guard = SuppressEditGuard::enter();
                        let mut st_ref = state.borrow_mut();
                        let st = &mut *st_ref;
                        let new_en = st
                            .controls
                            .as_ref()
                            .is_some_and(|c| is_checked(c.multi.chk_win));
                        let old_en = st.config.multi_adv.window_binding.enabled;
                        if old_en != new_en {
                            if let Some(wh) = resolve_window(&st.config.multi_adv.window_binding) {
                                convert_points_space(&mut st.config.points, wh, new_en);
                            }
                            st.config.multi_adv.window_binding.enabled = new_en;
                            let adv = st.config.multi_adv.expanded;
                            if let Some(c) = st.controls.as_mut() {
                                c.multi.rebuild_listview(&st.config.points, adv);
                                if let Some(idx) = c.multi.selected_row() {
                                    if let Some(pt) = st.config.points.get(idx).cloned() {
                                        c.multi.select_row(idx);
                                        c.multi.load_point_into_editor(&pt, adv);
                                    }
                                }
                            }
                            st.profile_dirty = true;
                            refresh_status_and_title(st, false);
                        }
                    }
                    ID_MP_CHK_TRAY => {
                        if SUPPRESS_EDIT.load(Ordering::Acquire) {
                            return 0;
                        }
                        let _guard = SuppressEditGuard::enter();
                        let mut st_ref = state.borrow_mut();
                        let st = &mut *st_ref;
                        if let Some(c) = st.controls.as_ref() {
                            let tray = is_checked(c.multi.timing.chk_tray);
                            st.config.minimize_to_tray = tray;
                            set_check(c.single.timing.chk_tray, tray);
                        }
                    }
                    ID_MP_BTN_PICK_KEY => {
                        let (cur_vk, topmost, running) = {
                            let st = state.borrow();
                            let vk = st
                                .controls
                                .as_ref()
                                .map_or(0x20, |c| c.multi.selected_key_vk);
                            (vk, st.config.topmost, st.clicker.is_running())
                        };
                        if running {
                            return 0;
                        }
                        hotkey::set_hotkey_enabled(false);
                        let new_vk = open_macro_key_dialog(hwnd, cur_vk, topmost);
                        hotkey::set_hotkey_enabled(true);
                        if let Some(vk) = new_vk {
                            let _guard = SuppressEditGuard::enter();
                            let mut st_ref = state.borrow_mut();
                            let st = &mut *st_ref;
                            if let Some(c) = st.controls.as_mut() {
                                c.multi.selected_key_vk = vk;
                                let label = hotkey::vk_name(vk)
                                    .unwrap_or_else(|| format!("VK_{vk:#X}"));
                                set_window_text(c.multi.btn_pick_key, &label);
                            }
                            let adv = st.config.multi_adv.expanded;
                            if let Some(c) = st.controls.as_ref() {
                                if let Some(idx) = c.multi.selected_row() {
                                    if let Some(pt) = st.config.points.get_mut(idx) {
                                        pt.key_vk = vk;
                                        c.multi.update_row(idx, pt, adv);
                                        st.profile_dirty = true;
                                    }
                                }
                            }
                            refresh_status_and_title(st, false);
                        }
                    }
                    ID_MP_CHK_RANDOM => {
                        if SUPPRESS_EDIT.load(Ordering::Acquire) {
                            return 0;
                        }
                        let mut st = state.borrow_mut();
                        sync_multi_editor_to_selected_point(&mut st);
                    }
                    ID_MP_RADIO_UNTIL | ID_MP_RADIO_TIMES => {
                        if SUPPRESS_EDIT.load(Ordering::Acquire) {
                            return 0;
                        }
                        let mut st_ref = state.borrow_mut();
                        let st = &mut *st_ref;
                        if let Some(c) = st.controls.as_ref() {
                            c.multi.sync_lenient(&mut st.config);
                            st.profile_dirty = true;
                            refresh_status_and_title(st, false);
                        }
                    }
                    _ => {}
                },
                EN_CHANGE => {
                    if SUPPRESS_EDIT.load(Ordering::Acquire) {
                        return 0;
                    }
                    if matches!(
                        id,
                        ID_MP_EDIT_X
                            | ID_MP_EDIT_Y
                            | ID_MP_EDIT_CLICKS
                            | ID_MP_EDIT_DELAY
                            | ID_MP_EDIT_DELAY_MAX
                            | ID_MP_EDIT_HOLD_MS
                            | ID_MP_EDIT_X2
                            | ID_MP_EDIT_Y2
                            | ID_MP_EDIT_CX
                            | ID_MP_EDIT_CY
                            | ID_MP_EDIT_CRGB
                            | ID_MP_EDIT_CTOL
                            | ID_MP_EDIT_CTOUT
                    ) {
                        let mut st = state.borrow_mut();
                        sync_multi_editor_to_selected_point(&mut st);
                    } else if matches!(
                        id,
                        ID_MP_EDIT_CYCLES
                            | ID_MP_EDIT_SD1
                            | ID_MP_EDIT_SD2
                            | ID_MP_EDIT_TL1
                            | ID_MP_EDIT_TL2
                    ) {
                        let mut st_ref = state.borrow_mut();
                        let st = &mut *st_ref;
                        if let Some(c) = st.controls.as_ref() {
                            c.multi.sync_lenient(&mut st.config);
                        }
                    } else if matches!(
                        id,
                        ID_SP_EDIT_OFFSET
                            | ID_SP_EDIT_CX
                            | ID_SP_EDIT_CY
                            | ID_SP_EDIT_CRGB
                            | ID_SP_EDIT_CTOL
                            | ID_SP_EDIT_SD1
                            | ID_SP_EDIT_SD2
                            | ID_SP_EDIT_TL1
                            | ID_SP_EDIT_TL2
                    ) {
                        let mut st_ref = state.borrow_mut();
                        let st = &mut *st_ref;
                        if let Some(c) = st.controls.as_ref() {
                            c.single.sync_lenient(&mut st.config);
                        }
                    }
                }
                CBN_SELCHANGE => {
                    if SUPPRESS_EDIT.load(Ordering::Acquire) {
                        return 0;
                    }
                    match id {
                        ID_SP_COMBO_COLOR => {
                            let mut st_ref = state.borrow_mut();
                            let st = &mut *st_ref;
                            if let Some(c) = st.controls.as_ref() {
                                let cond = get_color_condition_combo(c.single.combo_color);
                                let active = cond != ColorCondition::Off;
                                for h in [
                                    c.single.edit_cx,
                                    c.single.edit_cy,
                                    c.single.btn_cpick,
                                    c.single.edit_crgb,
                                    c.single.edit_ctol,
                                ] {
                                    set_enabled(h, active);
                                }
                                c.single.sync_lenient(&mut st.config);
                                st.status_hint = Some(color_hint(cond).to_string());
                            }
                            refresh_status_and_title(st, false);
                        }
                        ID_SP_COMBO_SD | ID_SP_COMBO_TL_UNIT => {
                            let mut st_ref = state.borrow_mut();
                            let st = &mut *st_ref;
                            if let Some(c) = st.controls.as_ref() {
                                c.single.timing.refresh_enabled_states();
                                c.single.sync_lenient(&mut st.config);
                                if id == ID_SP_COMBO_SD {
                                    st.status_hint =
                                        Some(sd_hint(c.single.timing.selected_sd_mode()).to_string());
                                }
                            }
                            if id == ID_SP_COMBO_SD {
                                refresh_status_and_title(st, false);
                            }
                        }
                        ID_SP_COMBO_TL => {
                            let _guard = SuppressEditGuard::enter();
                            let mut st_ref = state.borrow_mut();
                            let st = &mut *st_ref;
                            let prev_tl = st.config.single_adv.time_limit;
                            if let Some(c) = st.controls.as_ref() {
                                c.single.timing.on_tl_combo_changed(&prev_tl);
                                let mode = c.single.timing.selected_tl_mode();
                                st.config.single_adv.time_limit.mode = mode;
                                st.status_hint = Some(tl_hint(mode).to_string());
                            }
                            refresh_status_and_title(st, false);
                        }
                        ID_MP_COMBO_BUTTON => {
                            let mut st = state.borrow_mut();
                            sync_multi_editor_to_selected_point(&mut st);
                        }
                        ID_MP_COMBO_TYPE => {
                            let mut st = state.borrow_mut();
                            let adv = st.config.multi_adv.expanded;
                            if adv {
                                let act = st.controls.as_ref().map(|c| {
                                    let a = idx_to_action(controls::get_combo_sel(
                                        c.multi.combo_action,
                                    ));
                                    c.multi.refresh_action_fields(a);
                                    a
                                });
                                if let Some(a) = act {
                                    st.status_hint = Some(action_hint(a).to_string());
                                }
                            }
                            sync_multi_editor_to_selected_point(&mut st);
                            refresh_status_and_title(&mut st, false);
                        }
                        ID_MP_COMBO_COLOR => {
                            let mut st = state.borrow_mut();
                            let cond = st
                                .controls
                                .as_ref()
                                .map(|c| get_color_condition_combo(c.multi.combo_color));
                            if let Some(cnd) = cond {
                                st.status_hint = Some(color_hint(cnd).to_string());
                            }
                            sync_multi_editor_to_selected_point(&mut st);
                            refresh_status_and_title(&mut st, false);
                        }
                        ID_MP_COMBO_SD | ID_MP_COMBO_TL_UNIT => {
                            let mut st_ref = state.borrow_mut();
                            let st = &mut *st_ref;
                            if let Some(c) = st.controls.as_ref() {
                                c.multi.timing.refresh_enabled_states();
                                c.multi.sync_lenient(&mut st.config);
                                if id == ID_MP_COMBO_SD {
                                    st.status_hint =
                                        Some(sd_hint(c.multi.timing.selected_sd_mode()).to_string());
                                }
                            }
                            if id == ID_MP_COMBO_SD {
                                refresh_status_and_title(st, false);
                            }
                        }
                        ID_MP_COMBO_TL => {
                            let _guard = SuppressEditGuard::enter();
                            let mut st_ref = state.borrow_mut();
                            let st = &mut *st_ref;
                            let prev_tl = st.config.multi_adv.time_limit;
                            if let Some(c) = st.controls.as_ref() {
                                c.multi.timing.on_tl_combo_changed(&prev_tl);
                                let mode = c.multi.timing.selected_tl_mode();
                                st.config.multi_adv.time_limit.mode = mode;
                                st.status_hint = Some(tl_hint(mode).to_string());
                            }
                            st.profile_dirty = true;
                            refresh_status_and_title(st, false);
                        }
                        _ => {}
                    }
                }
                _ => {}
            }
            0
        }
        WM_APP_TOGGLE_CLICK => {
            toggle_clicking_with_dialog(state, hwnd);
            0
        }
        WM_APP_HOLD_START => {
            let res = {
                let mut st = state.borrow_mut();
                let is_hold_active = st.config.active_mode == ActiveMode::Single
                    && st.config.single_adv.expanded
                    && st.config.single_adv.hold_to_click;
                if is_hold_active {
                    start_clicking(&mut st, true)
                } else {
                    Ok(())
                }
            };
            if let Err(err) = res {
                show_error(hwnd, "Invalid Input", &err);
            }
            0
        }
        WM_APP_HOLD_STOP => {
            let mut st = state.borrow_mut();
            stop_clicking(&mut st);
            0
        }
        WM_APP_CLICKER_STOPPED => {
            let mut st = state.borrow_mut();
            stop_clicking(&mut st);
            0
        }
        WM_APP_PICKER_DONE => {
            let x = wparam as isize as i32;
            let y = lparam as i32;
            finish_picker(state, Some((x, y)));
            0
        }
        WM_APP_PICKER_CANCEL => {
            finish_picker(state, None);
            0
        }
        WM_APP_RECORD_UPDATE => {
            if let Ok(st) = state.try_borrow() {
                if st.is_recording {
                    let cnt = hotkey::recorded_event_count();
                    let hk = format_hotkey(st.config.hotkey);
                    st.picker
                        .update_banner(&format!("Запись ({cnt} событий) - Esc или {hk} для стопа"));
                }
            }
            0
        }
        WM_APP_RECORD_STOP => {
            finish_macro_recording(state);
            0
        }
        WM_APP_SYNC_HOOKS => {
            hotkey::sync_mouse_hook();
            0
        }
        WM_DPICHANGED => {
            let new_dpi = (wparam & 0xFFFF) as u32;
            let suggested = unsafe { &*(lparam as *const RECT) };
            let mut st = state.borrow_mut();
            let old_font = st.font;
            st.font = create_ui_font(new_dpi);
            if !old_font.is_null() {
                unsafe {
                    DeleteObject(old_font as _);
                }
            }
            let new_font = st.font;
            if let Some(c) = st.controls.as_ref() {
                c.tooltip.set_max_width(new_dpi);
                let ps = c.page_single;
                let pm = c.page_multi;
                unsafe {
                    EnumChildWindows(hwnd, Some(apply_font_child), new_font as LPARAM);
                    EnumChildWindows(ps, Some(apply_font_child), new_font as LPARAM);
                    EnumChildWindows(pm, Some(apply_font_child), new_font as LPARAM);
                }
            }
            update_window_layout(&mut st, new_dpi, Some(suggested));
            0
        }
        WM_CLOSE => {
            {
                let mut st = state.borrow_mut();
                st.clicker.stop();
                st.picker.stop();
                st.highlight.hide();
                st.tray.remove(hwnd);
                if st.is_recording {
                    st.is_recording = false;
                    let _ = hotkey::stop_recording_and_take();
                }
                sync_all_lenient(&mut st);
                st.config.save_if_exists();
            }
            hotkey::cleanup_hooks();
            unsafe {
                KillTimer(hwnd, TIMER_STATUS_ID);
                DestroyWindow(hwnd);
            }
            0
        }
        WM_DESTROY => {
            hotkey::cleanup_hooks();
            unsafe {
                KillTimer(hwnd, TIMER_STATUS_ID);
                SetWindowLongPtrW(hwnd, GWLP_USERDATA, 0);
            }
            {
                let mut st = state.borrow_mut();
                st.clicker.stop();
                st.picker.stop();
                st.highlight.hide();
                st.tray.remove(hwnd);
                if !st.icon_big.is_null() {
                    unsafe {
                        DestroyIcon(st.icon_big);
                    }
                    st.icon_big = std::ptr::null_mut();
                }
                if !st.icon_small.is_null() {
                    unsafe {
                        DestroyIcon(st.icon_small);
                    }
                    st.icon_small = std::ptr::null_mut();
                }
                if !st.font.is_null() {
                    unsafe {
                        DeleteObject(st.font as _);
                    }
                    st.font = std::ptr::null_mut();
                }
            }
            unsafe {
                drop(Rc::from_raw(ptr));
                PostQuitMessage(0);
            }
            0
        }
        _ => unsafe { DefWindowProcW(hwnd, msg, wparam, lparam) },
    }
}
