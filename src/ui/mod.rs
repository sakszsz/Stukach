mod controls;
mod file_io;
mod guide_dlg;
mod hotkey_dlg;
mod multi_tab;
mod picker_flow;
mod profile_ops;
mod settings_tab;
mod single_tab;
mod status;
#[cfg(feature = "hints")]
mod tooltip;
mod tray;

use std::cell::RefCell;
use std::mem::size_of;
use std::path::PathBuf;
use std::rc::Rc;
use std::sync::OnceLock;
use std::sync::atomic::Ordering;
use windows_sys::Win32::Foundation::{HINSTANCE, HWND, LPARAM, LRESULT, RECT, WPARAM};
use windows_sys::Win32::Graphics::Gdi::{
    BeginPaint, COLOR_BTNFACE, COLOR_WINDOW, COLOR_WINDOWTEXT, DeleteObject, EndPaint, FillRect,
    GetSysColor, GetSysColorBrush, HDC, HFONT, OPAQUE, PAINTSTRUCT, RDW_ALLCHILDREN, RDW_ERASE,
    RDW_FRAME, RDW_INVALIDATE, RDW_UPDATENOW, RedrawWindow, SetBkColor, SetBkMode, SetTextColor,
};
use windows_sys::Win32::System::LibraryLoader::GetModuleHandleW;
use windows_sys::Win32::UI::Controls::{
    ICC_BAR_CLASSES, ICC_LISTVIEW_CLASSES, ICC_STANDARD_CLASSES, ICC_TAB_CLASSES,
    ICC_UPDOWN_CLASS, INITCOMMONCONTROLSEX, InitCommonControlsEx, LVIS_SELECTED,
    LVIS_STATEIMAGEMASK, LVN_ITEMCHANGED, NMHDR, NMLISTVIEW, SB_SETPARTS, STATUSCLASSNAMEW,
    TCIF_TEXT, TCITEMW, TCM_ADJUSTRECT, TCM_DELETEALLITEMS, TCM_GETCURSEL, TCM_INSERTITEMW,
    TCM_SETCURSEL, TCN_SELCHANGE, WC_TABCONTROLW,
};
use windows_sys::Win32::UI::HiDpi::{AdjustWindowRectExForDpi, GetDpiForWindow};
use windows_sys::Win32::UI::WindowsAndMessaging::{
    AdjustWindowRectEx, BN_CLICKED, BS_PUSHBUTTON, CBN_SELCHANGE, CreateWindowExW, DLGWINDOWEXTRA,
    DefDlgProcW, DefWindowProcW, DestroyIcon, DestroyWindow, DispatchMessageW, EN_CHANGE,
    EnumChildWindows, GetClientRect, GetMessageW, GetParent, GetWindowLongPtrW, GWLP_USERDATA,
    HICON, HWND_TOP, ICON_BIG, ICON_SMALL, IDC_ARROW, IsDialogMessageW, KillTimer, LoadCursorW,
    MSG, PostQuitMessage, RegisterClassExW, SIZE_MINIMIZED, SW_HIDE, SW_SHOW, SWP_NOACTIVATE,
    SWP_NOCOPYBITS, SWP_NOMOVE, SWP_NOSIZE, SWP_NOZORDER, SendMessageW, SetTimer,
    SetWindowLongPtrW, SetWindowPos, ShowWindow, TranslateMessage, WM_CLOSE, WM_COMMAND,
    WM_CTLCOLORBTN, WM_CTLCOLORSTATIC, WM_DESTROY, WM_DPICHANGED, WM_ERASEBKGND,
    WM_LBUTTONDBLCLK, WM_NOTIFY, WM_PAINT, WM_PRINTCLIENT, WM_RBUTTONUP, WM_SETFONT, WM_SETICON,
    WM_SIZE, WM_TIMER, WNDCLASSEXW, WS_CAPTION, WS_CHILD, WS_CLIPCHILDREN, WS_CLIPSIBLINGS,
    WS_EX_CONTROLPARENT, WS_EX_TOPMOST, WS_GROUP, WS_MINIMIZEBOX, WS_OVERLAPPED, WS_SYSMENU,
    WS_TABSTOP, WS_VISIBLE,
};

use crate::clicker::{ClickJob, ClickerController, WM_APP_CLICKER_STOPPED};
use crate::config::{
    AppConfig, ColorCondition, ProfileConfig, SwitchBindMode, WindowBinding,
};
use crate::hotkey::{
    self, WM_APP_GLOBAL_STOP, WM_APP_PICKER_CANCEL, WM_APP_PICKER_DONE,
    WM_APP_PROFILE_HOLD_START, WM_APP_PROFILE_HOLD_STOP, WM_APP_PROFILE_TRIGGER,
    WM_APP_RECORD_STOP, WM_APP_RECORD_UPDATE, WM_APP_SYNC_HOOKS,
};
use crate::picker::LocationPicker;
use crate::ui::controls::{
    ID_BTN_HOTKEY, ID_BTN_PICK, ID_BTN_START, ID_BTN_STOP, ID_BTN_TOPMOST, ID_COMBO_BUTTON,
    ID_COMBO_TYPE, ID_EDIT_HOURS, ID_EDIT_MILLIS, ID_EDIT_MINS, ID_EDIT_RAND_MAX, ID_EDIT_RAND_MIN,
    ID_EDIT_REPEAT, ID_EDIT_SECS, ID_EDIT_X, ID_EDIT_Y, ID_MP_BTN_ADD, ID_MP_BTN_CLEAR,
    ID_MP_BTN_CLR_WIN, ID_MP_BTN_CPICK, ID_MP_BTN_DEL, ID_MP_BTN_DOWN, ID_MP_BTN_HIGHLIGHT,
    ID_MP_BTN_JUMP, ID_MP_BTN_PICK_ADD, ID_MP_BTN_PICK_CUR, ID_MP_BTN_PICK_KEY, ID_MP_BTN_PICK_WIN,
    ID_MP_BTN_PICK2, ID_MP_BTN_RECORD, ID_MP_BTN_UP, ID_MP_CHK_RANDOM, ID_MP_CHK_WIN,
    ID_MP_COMBO_ACTION, ID_MP_COMBO_BUTTON, ID_MP_COMBO_COLOR, ID_MP_COMBO_TYPE,
    ID_MP_EDIT_CLICKS, ID_MP_EDIT_CRGB, ID_MP_EDIT_CTOL, ID_MP_EDIT_CTOUT, ID_MP_EDIT_CX,
    ID_MP_EDIT_CY, ID_MP_EDIT_CYCLES, ID_MP_EDIT_DELAY, ID_MP_EDIT_DELAY_MAX, ID_MP_EDIT_HOLD_MS,
    ID_MP_EDIT_X, ID_MP_EDIT_X2, ID_MP_EDIT_Y, ID_MP_EDIT_Y2, ID_MP_LIST, ID_MP_RADIO_TIMES,
    ID_MP_RADIO_UNTIL, ID_RADIO_CUR_POS, ID_RADIO_FIXED, ID_RADIO_PICK_POS, ID_RADIO_RANDOM,
    ID_RADIO_REPEAT_TIMES, ID_RADIO_REPEAT_UNTIL, ID_SP_BTN_CPICK, ID_SP_CHK_ADV, ID_SP_CHK_HOLD,
    ID_SP_CHK_OFFSET, ID_SP_COMBO_COLOR, ID_SP_EDIT_CRGB, ID_SP_EDIT_CTOL, ID_SP_EDIT_CX,
    ID_SP_EDIT_CY, ID_SP_EDIT_OFFSET, ID_ST_BLK_BEHAVIOR, ID_ST_BLK_CURSOR, ID_ST_BLK_CYCLES,
    ID_ST_BLK_INTERVAL, ID_ST_BLK_OPTIONS, ID_ST_BLK_POINT_COLOR, ID_ST_BLK_POINTS,
    ID_ST_BLK_REPEAT, ID_ST_BLK_SINGLE_COLOR, ID_ST_BLK_START_DELAY, ID_ST_BLK_TIME_LIMIT,
    ID_ST_BLK_TRAY, ID_ST_BLK_WINDOW, ID_ST_BTN_DEL, ID_ST_BTN_DOWN, ID_ST_BTN_GUIDE,
    ID_ST_BTN_LOAD_ALL, ID_ST_BTN_LOAD_ONE, ID_ST_BTN_NEW, ID_ST_BTN_PROF_BIND,
    ID_ST_BTN_PROF_BIND_CLR, ID_ST_BTN_RENAME, ID_ST_BTN_SAVE_ALL, ID_ST_BTN_SAVE_ONE,
    ID_ST_BTN_STOP_BIND, ID_ST_BTN_STOP_BIND_CLR, ID_ST_BTN_UP, ID_ST_COMBO_SWITCH, ID_ST_LIST,
    ID_STATUSBAR, ID_TAB_MODE, ID_TIM_CHK_TRAY, ID_TIM_COMBO_SD, ID_TIM_COMBO_TL,
    ID_TIM_COMBO_TL_UNIT, ID_TIM_EDIT_SD1, ID_TIM_EDIT_SD2, ID_TIM_EDIT_TL1, ID_TIM_EDIT_TL2,
    SUPPRESS_EDIT, SuppressEditGuard, TimingWidgets, UiFactory, get_color_condition_combo,
    get_combo_sel, is_checked, move_ctrl, move_ctrl_nocopy, set_check, set_enabled, set_visible,
};
use crate::ui::file_io::{
    handle_load_profiles_dialog, handle_save_all_dialog, handle_save_single_dialog,
};
use crate::ui::guide_dlg::open_guide_dialog;
use crate::ui::hotkey_dlg::{
    open_hotkey_dialog, open_hotkey_settings_dialog, open_macro_key_dialog,
};
use crate::ui::multi_tab::{MultiControls, idx_to_action};
use crate::ui::picker_flow::{
    convert_points_space, finish_macro_recording, finish_picker, handle_multi_add,
    handle_multi_clear, handle_multi_delete, handle_multi_highlight, handle_multi_jump,
    handle_multi_move, record_stop_label, start_macro_recording, start_picker,
    sync_multi_editor_to_selected_point,
};
use crate::ui::profile_ops::{
    check_profile_bind_conflict, check_stop_bind_conflict, collect_other_profile_hotkeys,
    handle_profile_bind_trigger, handle_profile_hold_start, handle_settings_delete,
    handle_settings_move, handle_settings_new, handle_settings_rename, refresh_after_config_change,
    toggle_active_clicking_with_dialog,
};
use crate::ui::settings_tab::SettingsControls;
use crate::ui::single_tab::SingleControls;
#[cfg(feature = "hints")]
use crate::ui::status::{action_status_hint, color_status_hint, sd_status_hint, tl_status_hint};
use crate::ui::status::{
    compute_status_parts, missing_block_msg, refresh_status_and_title, restore_from_tray,
    set_running_ui, show_app_error, update_hotkey_labels, update_topmost_ui,
};
#[cfg(feature = "hints")]
use crate::ui::tooltip::TooltipManager;
use crate::ui::tray::{
    TRAY_CMD_EXIT, TRAY_CMD_SHOW, TRAY_CMD_TOGGLE, TrayManager, WM_APP_TRAY,
};
use crate::win_probe::{HighlightOverlay, resolve_window};
use crate::win_util::{create_ui_font, load_res_icons, scale_px, set_window_text, to_wide};

const TIMER_STATUS_ID: usize = 42;
const STATUS_H: i32 = 22;

// 2x the dimensions of "Pick location" (92 x 25) with identical BS_PUSHBUTTON style.
const MAIN_BTN_W: i32 = 136;
const MAIN_BTN_H: i32 = 30;
const MAIN_BTN_GAP_X: i32 = 10;
const MAIN_BTN_GAP_Y: i32 = 6;
const MAIN_BTN_BOTTOM_PAD: i32 = 8;
const MAIN_BTN_BLOCK_H: i32 = MAIN_BTN_H * 2 + MAIN_BTN_GAP_Y + MAIN_BTN_BOTTOM_PAD + 8;

static MAIN_CLASS_REG: OnceLock<()> = OnceLock::new();
static PAGE_CLASS_REG: OnceLock<()> = OnceLock::new();

#[derive(Clone, Copy, PartialEq, Eq)]
pub(super) enum PickerPurpose {
    SingleLocation,
    SingleColor,
    MultiAdd,
    MultiEditSelected,
    MultiEditEnd,
    MultiPointColor,
    MultiWindow,
}

pub(super) struct Controls {
    pub(super) tab_mode: HWND,
    pub(super) page_profile: HWND,
    pub(super) page_settings: HWND,
    pub(super) single: SingleControls,
    pub(super) multi: MultiControls,
    pub(super) timing: TimingWidgets,
    pub(super) chk_advanced: HWND,
    pub(super) lbl_empty: HWND,
    pub(super) settings: SettingsControls,
    pub(super) btn_start: HWND,
    pub(super) btn_stop: HWND,
    pub(super) btn_hotkey: HWND,
    pub(super) btn_topmost: HWND,
    pub(super) statusbar: HWND,
    #[cfg(feature = "hints")]
    pub(super) tooltip: TooltipManager,
}

pub(super) struct AppState {
    pub(super) hwnd: HWND,
    pub(super) config: AppConfig,
    pub(super) controls: Option<Controls>,
    pub(super) clicker: ClickerController,
    pub(super) running_profile: Option<usize>,
    pub(super) picker: LocationPicker,
    pub(super) picker_purpose: PickerPurpose,
    pub(super) highlight: HighlightOverlay,
    pub(super) tray: TrayManager,
    pub(super) icon_big: HICON,
    pub(super) icon_small: HICON,
    pub(super) is_recording: bool,
    pub(super) settings_selected: Option<usize>,
    pub(super) profile_path: Option<PathBuf>,
    pub(super) profile_dirty: bool,
    pub(super) status_hint: Option<String>,
    pub(super) last_sb_parts: [String; 3],
    pub(super) last_tray_tip: String,
    pub(super) font: HFONT,
}

struct ProfileMetrics {
    wide: bool,
    box_w: i32,
    tab_w: i32,
    tab_h: i32,
}

struct LayoutMetrics {
    cw: i32,
    ch: i32,
    tab_w: i32,
    tab_h: i32,
}

pub(super) fn active_profile_idx(cfg: &AppConfig) -> Option<usize> {
    if cfg.active_tab < cfg.profiles.len() {
        Some(cfg.active_tab)
    } else {
        None
    }
}

pub(super) fn active_profile(cfg: &AppConfig) -> Option<&ProfileConfig> {
    cfg.profiles.get(cfg.active_tab)
}

pub(super) fn active_profile_mut(cfg: &mut AppConfig) -> Option<&mut ProfileConfig> {
    cfg.profiles.get_mut(cfg.active_tab)
}

fn calc_profile_metrics(prof: &ProfileConfig) -> ProfileMetrics {
    let adv = prof.show_advanced();
    let b = &prof.blocks;
    let wide = adv && (b.points || b.point_color || b.window_binding);
    let box_w = if wide { 548 } else { 428 };
    let tab_w = if wide { 572 } else { 452 };

    let mut y = 4;
    if b.interval {
        y += 90;
    }
    if b.options || b.repeat {
        y += 90;
    }
    if b.cursor {
        y += 64;
    }
    if b.behavior && adv {
        y += 54;
    }
    if b.single_color && adv {
        y += 58;
    }
    if b.points {
        y += if adv { 240 } else { 204 };
    }
    if b.point_color && adv {
        y += 54;
    }
    if b.window_binding && adv {
        y += 52;
    }
    if b.cycles {
        y += 50;
    }
    let show_sd = b.start_delay && adv;
    let show_tl = b.time_limit && adv;
    let show_tray = b.tray && adv;
    if show_sd || show_tl || show_tray {
        let rows = i32::from(show_sd || show_tray) + i32::from(show_tl);
        y += 24 + rows * 26 + 6;
    }
    let is_empty = y == 4;
    if prof.has_advanced_toggle {
        y += 24;
    } else if is_empty {
        y += 66;
    }

    let tab_h = (y + 38 + MAIN_BTN_BLOCK_H).max(200);
    ProfileMetrics {
        wide,
        box_w,
        tab_w,
        tab_h,
    }
}

fn calc_layout_metrics(cfg: &AppConfig) -> LayoutMetrics {
    let (tab_w, tab_h) = match active_profile(cfg) {
        Some(prof) => {
            let m = calc_profile_metrics(prof);
            (m.tab_w, m.tab_h)
        }
        None => (536, 514 + MAIN_BTN_BLOCK_H),
    };
    let cw = tab_w + 16;
    let ch = 6 + tab_h + 6 + STATUS_H;
    LayoutMetrics {
        cw,
        ch,
        tab_w,
        tab_h,
    }
}

pub fn run_app(mut config: AppConfig) {
    init_common_controls();

    if config.active_tab > config.profiles.len() {
        config.active_tab = 0;
    }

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

    let initial_sel = if config.profiles.is_empty() {
        None
    } else {
        Some(0)
    };
    let title = to_wide("Stukach");
    let state = Rc::new(RefCell::new(AppState {
        hwnd: std::ptr::null_mut(),
        config,
        controls: None,
        clicker: ClickerController::new(),
        running_profile: None,
        picker: LocationPicker::new(),
        picker_purpose: PickerPurpose::SingleLocation,
        highlight: HighlightOverlay::new(),
        tray: TrayManager::new(),
        icon_big,
        icon_small,
        is_recording: false,
        settings_selected: initial_sel,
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
        apply_active_tab_to_controls(&mut st, dpi);
        let cfg = st.config.clone();
        if let Some(c) = st.controls.as_ref() {
            sync_tab_strip(c.tab_mode, &cfg.profiles, cfg.active_tab);
            update_hotkey_labels(c, &cfg);
            update_topmost_ui(st.hwnd, c.btn_topmost, cfg.topmost);
        }
        update_window_layout(&mut st, dpi, None);
        set_running_ui(&st, false);
        refresh_status_and_title(&mut st, true);
        hotkey::init_hooks(hwnd, &st.config);
    }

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

pub(super) fn sync_tab_strip(tab_ctrl: HWND, profiles: &[ProfileConfig], active_tab: usize) {
    unsafe {
        SendMessageW(tab_ctrl, TCM_DELETEALLITEMS, 0, 0);
        for (idx, p) in profiles.iter().enumerate() {
            let mut txt = to_wide(&p.name);
            let tci = TCITEMW {
                mask: TCIF_TEXT,
                dwState: 0,
                dwStateMask: 0,
                pszText: txt.as_mut_ptr(),
                cchTextMax: 0,
                iImage: 0,
                lParam: 0,
            };
            SendMessageW(tab_ctrl, TCM_INSERTITEMW, idx, &tci as *const _ as LPARAM);
        }
        let mut settings_txt = to_wide("Settings");
        let tci = TCITEMW {
            mask: TCIF_TEXT,
            dwState: 0,
            dwStateMask: 0,
            pszText: settings_txt.as_mut_ptr(),
            cchTextMax: 0,
            iImage: 0,
            lParam: 0,
        };
        SendMessageW(
            tab_ctrl,
            TCM_INSERTITEMW,
            profiles.len(),
            &tci as *const _ as LPARAM,
        );
        let sel = active_tab.min(profiles.len());
        SendMessageW(tab_ctrl, TCM_SETCURSEL, sel, 0);
    }
}

#[cfg(feature = "hints")]
fn register_all_tooltips(c: &Controls) {
    c.single.register_tooltips(&c.tooltip);
    c.multi.register_tooltips(&c.tooltip);
    c.timing.register_tooltips(&c.tooltip);
    c.settings.register_tooltips(&c.tooltip);
    c.tooltip.set(
        c.chk_advanced,
        "Показать/скрыть расширенные функции этого профиля (Offset, Pixel trigger, Timing, Macro actions).",
    );
    c.tooltip.set(
        c.btn_start,
        "Запустить активный профиль кликов (бинд запуска у каждого профиля свой).",
    );
    c.tooltip.set(
        c.btn_stop,
        "Остановить работу текущего профиля (или используйте единый Global Stop бинд).",
    );
    c.tooltip.set(
        c.btn_hotkey,
        "Настроить бинд активного профиля, единый Global Stop бинд и режим переключения между профилями.",
    );
    c.tooltip.set(
        c.btn_topmost,
        "Закрепить главное окно поверх всех остальных окон.",
    );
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
    let ui = UiFactory::new(hwnd, hinst, font, dpi);

    let tab_mode = ui.ctrl_raw(
        WC_TABCONTROLW,
        "",
        WS_CLIPSIBLINGS | WS_TABSTOP,
        0,
        (8, 6, metrics.tab_w, metrics.tab_h),
        ID_TAB_MODE,
    );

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

    let page_profile = make_page(true);
    let page_settings = make_page(false);

    let single = SingleControls::build(page_profile, hinst, font, dpi);
    let multi = MultiControls::build(page_profile, hinst, font, dpi);
    let prof_ui = UiFactory::new(page_profile, hinst, font, dpi);
    let timing = TimingWidgets::create(prof_ui);
    let chk_advanced = prof_ui.checkbox("Advanced", (8, 250, 120, 18), ID_SP_CHK_ADV);
    let lbl_empty = prof_ui.label(
        "No blocks selected for this profile. Configure blocks in the Settings tab.",
        (18, 24, 410, 36),
    );
    set_visible(lbl_empty, false);

    let settings = SettingsControls::build(page_settings, hinst, font, dpi);

    // Main action buttons placed inside the tab page area.
    let btn_start = ui.ctrl(
        "BUTTON",
        "Start (F6)",
        BS_PUSHBUTTON as u32 | WS_CLIPSIBLINGS | WS_GROUP | WS_TABSTOP,
        0,
        (0, 0, MAIN_BTN_W, MAIN_BTN_H),
        ID_BTN_START,
    );
    let btn_stop = ui.ctrl(
        "BUTTON",
        "Stop (F7)",
        BS_PUSHBUTTON as u32 | WS_CLIPSIBLINGS | WS_TABSTOP,
        0,
        (0, 0, MAIN_BTN_W, MAIN_BTN_H),
        ID_BTN_STOP,
    );
    let btn_hotkey = ui.ctrl(
        "BUTTON",
        "Hotkey setting",
        BS_PUSHBUTTON as u32 | WS_CLIPSIBLINGS | WS_TABSTOP,
        0,
        (0, 0, MAIN_BTN_W, MAIN_BTN_H),
        ID_BTN_HOTKEY,
    );
    let btn_topmost = ui.ctrl(
        "BUTTON",
        "Always On Top: ON",
        BS_PUSHBUTTON as u32 | WS_CLIPSIBLINGS | WS_TABSTOP,
        0,
        (0, 0, MAIN_BTN_W, MAIN_BTN_H),
        ID_BTN_TOPMOST,
    );
    set_enabled(btn_stop, false);

    let statusbar = ui.ctrl_raw(
        STATUSCLASSNAMEW,
        "",
        0,
        0,
        (0, metrics.ch - STATUS_H, metrics.cw, STATUS_H),
        ID_STATUSBAR,
    );

    let controls = Controls {
        tab_mode,
        page_profile,
        page_settings,
        single,
        multi,
        timing,
        chk_advanced,
        lbl_empty,
        settings,
        btn_start,
        btn_stop,
        btn_hotkey,
        btn_topmost,
        statusbar,
        #[cfg(feature = "hints")]
        tooltip: TooltipManager::new(hwnd, hinst, dpi),
    };
    #[cfg(feature = "hints")]
    register_all_tooltips(&controls);

    let mut st = state.borrow_mut();
    st.controls = Some(controls);
}

fn switch_tab_pages(c: &Controls, is_settings: bool) {
    set_visible(c.page_profile, !is_settings);
    set_visible(c.page_settings, is_settings);
}

fn apply_active_tab_to_controls(st: &mut AppState, dpi: u32) {
    let _guard = SuppressEditGuard::enter();
    let prof_opt = active_profile(&st.config).cloned();
    let cfg_snap = st.config.clone();
    let mut settings_sel = st.settings_selected;
    if settings_sel.is_none_or(|i| i >= cfg_snap.profiles.len()) {
        settings_sel = if cfg_snap.profiles.is_empty() {
            None
        } else {
            Some(0)
        };
        st.settings_selected = settings_sel;
    }

    let Some(c) = st.controls.as_mut() else {
        return;
    };

    if let Some(prof) = prof_opt {
        c.single.apply_profile(&prof);
        c.multi.apply_profile(&prof, dpi);
        let tl_visible = prof.blocks.time_limit && prof.show_advanced();
        c.timing.load(
            &prof.start_delay,
            &prof.time_limit,
            prof.minimize_to_tray,
            tl_visible,
        );
        set_check(c.chk_advanced, prof.adv_expanded);
        switch_tab_pages(c, false);
    } else {
        c.multi.points_visible = false;
        c.settings.refresh_from_config(&cfg_snap, settings_sel);
        switch_tab_pages(c, true);
    }
    update_hotkey_labels(c, &cfg_snap);
}

fn update_window_layout(st: &mut AppState, dpi: u32, suggested_pos: Option<(i32, i32)>) {
    let metrics = calc_layout_metrics(&st.config);
    let style = WS_OVERLAPPED | WS_CAPTION | WS_SYSMENU | WS_MINIMIZEBOX | WS_CLIPCHILDREN;
    let ex_style = if st.config.topmost { WS_EX_TOPMOST } else { 0 };

    let mut rc = RECT {
        left: 0,
        top: 0,
        right: scale_px(metrics.cw, dpi),
        bottom: scale_px(metrics.ch, dpi),
    };
    unsafe {
        AdjustWindowRectExForDpi(&mut rc, style, 0, ex_style, dpi);
        let w = rc.right - rc.left;
        let h = rc.bottom - rc.top;
        if let Some((nx, ny)) = suggested_pos {
            SetWindowPos(
                st.hwnd,
                std::ptr::null_mut(),
                nx,
                ny,
                w,
                h,
                SWP_NOZORDER | SWP_NOACTIVATE,
            );
        } else {
            SetWindowPos(
                st.hwnd,
                std::ptr::null_mut(),
                0,
                0,
                w,
                h,
                SWP_NOMOVE | SWP_NOZORDER | SWP_NOACTIVATE,
            );
        }
    }

    let prof_opt = active_profile(&st.config).cloned();
    let running = st.clicker.is_running();

    let Some(c) = st.controls.as_mut() else {
        return;
    };

    let cw_px = scale_px(metrics.cw, dpi);
    let ch_px = scale_px(metrics.ch, dpi);
    let sb_h = scale_px(STATUS_H, dpi);
    unsafe {
        SetWindowPos(
            c.statusbar,
            std::ptr::null_mut(),
            0,
            ch_px - sb_h,
            cw_px,
            sb_h,
            SWP_NOZORDER | SWP_NOACTIVATE | SWP_NOCOPYBITS,
        );
        let parts: [i32; 3] = [(cw_px * 58) / 100, (cw_px * 81) / 100, -1];
        SendMessageW(
            c.statusbar,
            SB_SETPARTS,
            parts.len(),
            parts.as_ptr() as LPARAM,
        );
    }

    move_ctrl_nocopy(c.tab_mode, dpi, 8, 6, metrics.tab_w, metrics.tab_h);
    let page_rc = calc_tab_page_rect(c.tab_mode, dpi, metrics.tab_w, metrics.tab_h);
    let pw = page_rc.right - page_rc.left;
    let ph = page_rc.bottom - page_rc.top;
    for page in [c.page_profile, c.page_settings] {
        unsafe {
            SetWindowPos(
                page,
                HWND_TOP,
                page_rc.left,
                page_rc.top,
                pw,
                ph,
                SWP_NOACTIVATE | SWP_NOCOPYBITS,
            );
        }
    }

    // Place the 4 action buttons inside the white tab page area, above the tab pages in Z-order.
    let btn_w = scale_px(MAIN_BTN_W, dpi);
    let btn_h = scale_px(MAIN_BTN_H, dpi);
    let gap_x = scale_px(MAIN_BTN_GAP_X, dpi);
    let gap_y = scale_px(MAIN_BTN_GAP_Y, dpi);
    let pad_bottom = scale_px(MAIN_BTN_BOTTOM_PAD, dpi);
    let bx1 = page_rc.left + (pw - (btn_w * 2 + gap_x)) / 2;
    let bx2 = bx1 + btn_w + gap_x;
    let by2 = page_rc.bottom - pad_bottom - btn_h;
    let by1 = by2 - gap_y - btn_h;
    for (btn, x, y) in [
        (c.btn_topmost, bx2, by2),
        (c.btn_hotkey, bx1, by2),
        (c.btn_stop, bx2, by1),
        (c.btn_start, bx1, by1),
    ] {
        unsafe {
            SetWindowPos(
                btn,
                HWND_TOP,
                x,
                y,
                btn_w,
                btn_h,
                SWP_NOACTIVATE | SWP_NOCOPYBITS,
            );
        }
    }

    if let Some(prof) = prof_opt {
        let _guard = SuppressEditGuard::enter();
        let pm = calc_profile_metrics(&prof);
        let adv = prof.show_advanced();
        let y1 = c.single.layout_blocks(dpi, 4, &prof);
        let y2 = c.multi.layout_blocks(dpi, y1, pm.wide, &prof);
        let show_sd = prof.blocks.start_delay && adv;
        let show_tl = prof.blocks.time_limit && adv;
        let show_tray = prof.blocks.tray && adv;
        let th = c
            .timing
            .layout_filtered(dpi, y2, pm.box_w, show_sd, show_tl, show_tray);
        let y3 = y2 + if th > 0 { th + 6 } else { 0 };
        let is_empty = y3 == 4;

        if prof.has_advanced_toggle {
            move_ctrl(c.chk_advanced, dpi, 8, y3, 120, 18);
            set_check(c.chk_advanced, prof.adv_expanded);
            set_visible(c.chk_advanced, true);
        } else {
            set_visible(c.chk_advanced, false);
        }

        let show_empty = is_empty && !prof.has_advanced_toggle;
        if show_empty {
            move_ctrl(c.lbl_empty, dpi, 18, 24, 410, 36);
        }
        set_visible(c.lbl_empty, show_empty);

        if prof.blocks.points {
            c.multi.update_buttons_enabled(
                prof.points.len(),
                c.multi.selected_row(),
                running,
                adv,
            );
        }
        switch_tab_pages(c, false);
    } else {
        c.settings.layout(dpi);
        switch_tab_pages(c, true);
    }

    // Synchronous full invalidation + repaint of main window AND all children (fixes blank buttons after resize).
    unsafe {
        RedrawWindow(
            st.hwnd,
            std::ptr::null(),
            std::ptr::null_mut(),
            RDW_INVALIDATE | RDW_ERASE | RDW_ALLCHILDREN | RDW_FRAME | RDW_UPDATENOW,
        );
    }
}

fn sync_active_profile_lenient(st: &mut AppState) {
    let Some(idx) = active_profile_idx(&st.config) else {
        return;
    };
    let Some(c) = st.controls.as_ref() else {
        return;
    };
    let prof = &mut st.config.profiles[idx];
    if prof.has_advanced_toggle {
        prof.adv_expanded = is_checked(c.chk_advanced);
    }
    c.single.sync_lenient(prof);
    c.multi.sync_lenient(prof);

    let adv = prof.show_advanced();
    let (sd, tl) = c.timing.read_lenient(&prof.time_limit);
    if prof.blocks.start_delay && adv {
        prof.start_delay = sd;
    }
    if prof.blocks.time_limit && adv {
        prof.time_limit = tl;
    }
    if prof.blocks.tray && adv {
        prof.minimize_to_tray = is_checked(c.timing.chk_tray);
    }
}

pub(super) fn start_profile_clicking(
    st: &mut AppState,
    target_idx: usize,
    skip_start_delay: bool,
) -> Result<(), String> {
    if st.clicker.is_running() || st.picker.is_active() || st.is_recording {
        return Ok(());
    }
    let is_visible_tab = active_profile_idx(&st.config) == Some(target_idx);
    let Some(prof) = st.config.profiles.get_mut(target_idx) else {
        return Ok(());
    };

    if let Some(missing) = prof.missing_required_blocks() {
        st.status_hint = Some(missing_block_msg(&missing));
        refresh_status_and_title(st, false);
        return Ok(());
    }

    let job = if is_visible_tab {
        let c = st
            .controls
            .as_ref()
            .ok_or_else(|| "Controls not initialized.".to_string())?;
        if prof.blocks.has_any_multi() {
            ClickJob::Multi(c.multi.build_job(prof, &c.timing)?)
        } else {
            ClickJob::Single(c.single.build_job(prof, &c.timing, skip_start_delay)?)
        }
    } else {
        prof.build_job_headless(skip_start_delay)?
    };

    st.highlight.hide();
    st.status_hint = None;
    st.running_profile = Some(target_idx);
    st.clicker.start(st.hwnd, job);
    set_running_ui(st, true);
    refresh_status_and_title(st, true);
    Ok(())
}

pub(super) fn stop_clicking(st: &mut AppState) {
    st.clicker.stop();
    st.running_profile = None;
    set_running_ui(st, false);
    refresh_status_and_title(st, true);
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

fn is_blk_checkbox(id: i32) -> bool {
    matches!(
        id,
        ID_ST_BLK_INTERVAL
            | ID_ST_BLK_OPTIONS
            | ID_ST_BLK_REPEAT
            | ID_ST_BLK_CURSOR
            | ID_ST_BLK_BEHAVIOR
            | ID_ST_BLK_SINGLE_COLOR
            | ID_ST_BLK_POINTS
            | ID_ST_BLK_POINT_COLOR
            | ID_ST_BLK_WINDOW
            | ID_ST_BLK_CYCLES
            | ID_ST_BLK_START_DELAY
            | ID_ST_BLK_TIME_LIMIT
            | ID_ST_BLK_TRAY
    )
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
        WM_CTLCOLORBTN => unsafe {
            let hdc = wparam as HDC;
            SetBkMode(hdc, OPAQUE as i32);
            SetBkColor(hdc, GetSysColor(COLOR_WINDOW));
            GetSysColorBrush(COLOR_WINDOW) as LRESULT
        },
        WM_TIMER => {
            if wparam == TIMER_STATUS_ID
                && let Ok(mut st) = state.try_borrow_mut()
            {
                let parts = compute_status_parts(&st);
                if parts != st.last_sb_parts {
                    refresh_status_and_title(&mut st, false);
                }
            }
            0
        }
        WM_SIZE => {
            if wparam == SIZE_MINIMIZED as WPARAM {
                let mut hide_to_tray = false;
                if let Ok(mut st) = state.try_borrow_mut()
                    && !st.picker.is_active()
                    && !st.is_recording
                {
                    let tray_prof = st
                        .running_profile
                        .and_then(|i| st.config.profiles.get(i))
                        .or_else(|| active_profile(&st.config));
                    if tray_prof.is_some_and(|p| p.blocks.tray && p.minimize_to_tray) {
                        let tip = format!("Stukach — {}", compute_status_parts(&st)[0]);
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
                            toggle_active_clicking_with_dialog(state, hwnd);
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
                sync_active_profile_lenient(&mut st);
                let sel = st.controls.as_ref().map_or(0, |c| unsafe {
                    let idx = SendMessageW(c.tab_mode, TCM_GETCURSEL, 0, 0);
                    if idx < 0 { 0 } else { idx as usize }
                });
                st.config.active_tab = sel.min(st.config.profiles.len());
                st.status_hint = None;
                apply_active_tab_to_controls(&mut st, dpi);
                hotkey::sync_binds(&st.config);
                update_window_layout(&mut st, dpi, None);
                set_running_ui(&st, st.clicker.is_running());
                st.config.save_if_exists();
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
                    let row = nmlv.iItem as usize;
                    let checked = new_chk == 2;
                    if let Some(prof) = active_profile_mut(&mut st.config)
                        && let Some(pt) = prof.points.get_mut(row)
                        && pt.enabled != checked
                    {
                        pt.enabled = checked;
                        st.profile_dirty = true;
                        st.config.save_if_exists();
                    }
                    refresh_status_and_title(&mut st, false);
                }
                if newly_selected || deselected {
                    let _guard = SuppressEditGuard::enter();
                    let mut st_ref = state.borrow_mut();
                    let st = &mut *st_ref;
                    let running = st.clicker.is_running();
                    let Some(prof) = active_profile(&st.config).cloned() else {
                        return 0;
                    };
                    if !prof.blocks.points {
                        return 0;
                    }
                    let adv = prof.show_advanced();
                    if let Some(c) = st.controls.as_mut() {
                        let sel = c.multi.selected_row();
                        if let Some(row) = sel
                            && let Some(pt) = prof.points.get(row)
                        {
                            c.multi.load_point_into_editor(pt, adv);
                        }
                        c.multi
                            .update_buttons_enabled(prof.points.len(), sel, running, adv);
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
                            toggle_active_clicking_with_dialog(state, hwnd);
                        }
                    }
                    ID_BTN_STOP => {
                        let mut st = state.borrow_mut();
                        stop_clicking(&mut st);
                    }
                    ID_BTN_HOTKEY => {
                        let (
                            running,
                            target_idx,
                            prof_name,
                            prof_hk,
                            stop_hk,
                            switch_mode,
                            others,
                            topmost,
                        ) = {
                            let st = state.borrow();
                            if st.clicker.is_running() {
                                return 0;
                            }
                            let idx_opt = active_profile_idx(&st.config).or_else(|| {
                                st.settings_selected.filter(|&i| i < st.config.profiles.len())
                            });
                            let (pname, phk) = match idx_opt.and_then(|i| st.config.profiles.get(i)) {
                                Some(p) => (Some(p.name.clone()), p.hotkey),
                                None => (None, None),
                            };
                            let others = collect_other_profile_hotkeys(&st.config, idx_opt);
                            (
                                false,
                                idx_opt,
                                pname,
                                phk,
                                st.config.stop_hotkey,
                                st.config.switch_mode,
                                others,
                                st.config.topmost,
                            )
                        };
                        if running {
                            return 0;
                        }
                        hotkey::set_hotkey_enabled(false);
                        let res = open_hotkey_settings_dialog(
                            hwnd,
                            prof_name.as_deref(),
                            prof_hk,
                            stop_hk,
                            switch_mode,
                            &others,
                            topmost,
                        );
                        hotkey::set_hotkey_enabled(true);
                        if let Some(updated) = res {
                            let _guard = SuppressEditGuard::enter();
                            let mut st = state.borrow_mut();
                            if let Some(idx) = target_idx
                                && let Some(prof) = st.config.profiles.get_mut(idx)
                            {
                                prof.hotkey = updated.profile_hotkey;
                            }
                            st.config.stop_hotkey = updated.stop_hotkey;
                            st.config.switch_mode = updated.switch_mode;
                            st.profile_dirty = true;
                            refresh_after_config_change(&mut st);
                        }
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
                        sync_active_profile_lenient(&mut st);
                        let expanded = st
                            .controls
                            .as_ref()
                            .is_some_and(|c| is_checked(c.chk_advanced));
                        if let Some(prof) = active_profile_mut(&mut st.config)
                            && prof.has_advanced_toggle
                        {
                            prof.adv_expanded = expanded;
                            st.profile_dirty = true;
                        }
                        apply_active_tab_to_controls(&mut st, dpi);
                        hotkey::sync_binds(&st.config);
                        update_window_layout(&mut st, dpi, None);
                        set_running_ui(&st, st.clicker.is_running());
                        st.config.save_if_exists();
                        refresh_status_and_title(&mut st, false);
                    }
                    ID_SP_CHK_HOLD => {
                        if SUPPRESS_EDIT.load(Ordering::Acquire) {
                            return 0;
                        }
                        let mut st = state.borrow_mut();
                        let checked = st
                            .controls
                            .as_ref()
                            .is_some_and(|c| is_checked(c.single.chk_hold));
                        if let Some(prof) = active_profile_mut(&mut st.config) {
                            prof.hold_to_click = checked;
                            st.profile_dirty = true;
                        }
                        hotkey::sync_binds(&st.config);
                        st.config.save_if_exists();
                        #[cfg(feature = "hints")]
                        {
                            st.status_hint = Some(if checked {
                                "Hold-to-Click: кликает пока зажата клавиша.".to_string()
                            } else {
                                "Hold-to-Click выключен.".to_string()
                            });
                        }
                        refresh_status_and_title(&mut st, false);
                    }
                    ID_SP_CHK_OFFSET => {
                        if SUPPRESS_EDIT.load(Ordering::Acquire) {
                            return 0;
                        }
                        let mut st = state.borrow_mut();
                        let en = st
                            .controls
                            .as_ref()
                            .is_some_and(|c| is_checked(c.single.chk_offset));
                        if let Some(c) = st.controls.as_ref() {
                            set_enabled(c.single.edit_offset, en);
                        }
                        if let Some(prof) = active_profile_mut(&mut st.config) {
                            prof.offset_enabled = en;
                            st.profile_dirty = true;
                        }
                        st.config.save_if_exists();
                        #[cfg(feature = "hints")]
                        {
                            st.status_hint = Some(if en {
                                "Offset включён (разброс координат при старте).".to_string()
                            } else {
                                "Offset выключен.".to_string()
                            });
                        }
                        refresh_status_and_title(&mut st, false);
                    }
                    ID_RADIO_FIXED
                    | ID_RADIO_RANDOM
                    | ID_RADIO_REPEAT_TIMES
                    | ID_RADIO_REPEAT_UNTIL
                    | ID_RADIO_CUR_POS
                    | ID_RADIO_PICK_POS => {
                        if SUPPRESS_EDIT.load(Ordering::Acquire) {
                            return 0;
                        }
                        let mut st = state.borrow_mut();
                        sync_active_profile_lenient(&mut st);
                        st.profile_dirty = true;
                        st.config.save_if_exists();
                        refresh_status_and_title(&mut st, false);
                    }
                    ID_TIM_CHK_TRAY => {
                        if SUPPRESS_EDIT.load(Ordering::Acquire) {
                            return 0;
                        }
                        let mut st = state.borrow_mut();
                        let tray = st
                            .controls
                            .as_ref()
                            .is_some_and(|c| is_checked(c.timing.chk_tray));
                        if let Some(prof) = active_profile_mut(&mut st.config) {
                            prof.minimize_to_tray = tray;
                        }
                        st.profile_dirty = true;
                        st.config.save_if_exists();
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
                            show_app_error(hwnd, "Highlight Error", &err);
                        }
                    }
                    ID_MP_BTN_JUMP => {
                        let res = {
                            let mut st = state.borrow_mut();
                            handle_multi_jump(&mut st)
                        };
                        if let Err(err) = res {
                            show_app_error(hwnd, "Jump Error", &err);
                        }
                    }
                    ID_MP_BTN_PICK_CUR => start_picker(state, PickerPurpose::MultiEditSelected),
                    ID_MP_BTN_PICK2 => start_picker(state, PickerPurpose::MultiEditEnd),
                    ID_MP_BTN_CPICK => start_picker(state, PickerPurpose::MultiPointColor),
                    ID_MP_BTN_PICK_WIN => start_picker(state, PickerPurpose::MultiWindow),
                    ID_MP_BTN_CLR_WIN => {
                        let _guard = SuppressEditGuard::enter();
                        let mut st_ref = state.borrow_mut();
                        let st = &mut *st_ref;
                        let Some(idx) = active_profile_idx(&st.config) else {
                            return 0;
                        };
                        if st.config.profiles[idx].window_binding.enabled
                            && let Some(wh) = resolve_window(&st.config.profiles[idx].window_binding)
                        {
                            convert_points_space(&mut st.config.profiles[idx].points, wh, false);
                        }
                        st.config.profiles[idx].window_binding = WindowBinding::default();
                        let adv = st.config.profiles[idx].show_advanced();
                        let pts = &st.config.profiles[idx].points;
                        if let Some(c) = st.controls.as_mut() {
                            set_check(c.multi.chk_win, false);
                            set_window_text(c.multi.edit_win, "(no window bound)");
                            c.multi.rebuild_listview(pts, adv);
                            if let Some(sel) = c.multi.selected_row().or(if pts.is_empty() {
                                None
                            } else {
                                Some(0)
                            }) {
                                c.multi.select_row(sel);
                                c.multi.load_point_into_editor(&pts[sel], adv);
                            }
                        }
                        st.profile_dirty = true;
                        st.config.save_if_exists();
                        st.status_hint = Some("Cleared window binding.".to_string());
                        refresh_status_and_title(st, false);
                    }
                    ID_MP_CHK_WIN => {
                        if SUPPRESS_EDIT.load(Ordering::Acquire) {
                            return 0;
                        }
                        let _guard = SuppressEditGuard::enter();
                        let mut st_ref = state.borrow_mut();
                        let st = &mut *st_ref;
                        let Some(idx) = active_profile_idx(&st.config) else {
                            return 0;
                        };
                        let new_en = st
                            .controls
                            .as_ref()
                            .is_some_and(|c| is_checked(c.multi.chk_win));
                        let old_en = st.config.profiles[idx].window_binding.enabled;
                        if old_en != new_en {
                            if let Some(wh) = resolve_window(&st.config.profiles[idx].window_binding)
                            {
                                convert_points_space(
                                    &mut st.config.profiles[idx].points,
                                    wh,
                                    new_en,
                                );
                            }
                            st.config.profiles[idx].window_binding.enabled = new_en;
                            let adv = st.config.profiles[idx].show_advanced();
                            let pts = &st.config.profiles[idx].points;
                            if let Some(c) = st.controls.as_mut() {
                                c.multi.rebuild_listview(pts, adv);
                                if let Some(sel) = c.multi.selected_row()
                                    && let Some(pt) = pts.get(sel)
                                {
                                    c.multi.select_row(sel);
                                    c.multi.load_point_into_editor(pt, adv);
                                }
                            }
                            st.profile_dirty = true;
                            st.config.save_if_exists();
                            refresh_status_and_title(st, false);
                        }
                    }
                    ID_MP_BTN_PICK_KEY => {
                        let (cur_vk, cur_mods, topmost, running) = {
                            let st = state.borrow();
                            let (vk, mods) = st.controls.as_ref().map_or((0x20, 0), |c| {
                                (c.multi.selected_key_vk, c.multi.selected_key_mods)
                            });
                            (vk, mods, st.config.topmost, st.clicker.is_running())
                        };
                        if running {
                            return 0;
                        }
                        hotkey::set_hotkey_enabled(false);
                        let picked = open_macro_key_dialog(hwnd, cur_vk, cur_mods, topmost);
                        hotkey::set_hotkey_enabled(true);
                        if let Some((vk, mods)) = picked {
                            let _guard = SuppressEditGuard::enter();
                            let mut st_ref = state.borrow_mut();
                            let st = &mut *st_ref;
                            let Some(idx) = active_profile_idx(&st.config) else {
                                return 0;
                            };
                            if let Some(c) = st.controls.as_mut() {
                                c.multi.selected_key_vk = vk;
                                c.multi.selected_key_mods = mods;
                                let label = hotkey::format_key_combo(mods, vk);
                                set_window_text(c.multi.btn_pick_key, &label);
                            }
                            let adv = st.config.profiles[idx].show_advanced();
                            if let Some(c) = st.controls.as_ref()
                                && let Some(row) = c.multi.selected_row()
                                && let Some(pt) = st.config.profiles[idx].points.get_mut(row)
                            {
                                pt.key_vk = vk;
                                pt.key_mods = mods;
                                c.multi.update_row(row, pt, adv);
                                st.profile_dirty = true;
                                st.config.save_if_exists();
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
                        st.config.save_if_exists();
                    }
                    ID_MP_RADIO_UNTIL | ID_MP_RADIO_TIMES => {
                        if SUPPRESS_EDIT.load(Ordering::Acquire) {
                            return 0;
                        }
                        let mut st = state.borrow_mut();
                        sync_active_profile_lenient(&mut st);
                        st.profile_dirty = true;
                        st.config.save_if_exists();
                        refresh_status_and_title(&mut st, false);
                    }
                    ID_ST_BTN_NEW => {
                        let mut st = state.borrow_mut();
                        handle_settings_new(&mut st);
                    }
                    ID_ST_BTN_RENAME => {
                        let mut st = state.borrow_mut();
                        handle_settings_rename(&mut st, hwnd);
                    }
                    ID_ST_BTN_DEL => {
                        let mut st = state.borrow_mut();
                        handle_settings_delete(&mut st);
                    }
                    ID_ST_BTN_UP => {
                        let mut st = state.borrow_mut();
                        handle_settings_move(&mut st, -1);
                    }
                    ID_ST_BTN_DOWN => {
                        let mut st = state.borrow_mut();
                        handle_settings_move(&mut st, 1);
                    }
                    ID_ST_BTN_PROF_BIND => {
                        let (sel_opt, cur_hk, topmost, running) = {
                            let st = state.borrow();
                            let sel = st.settings_selected.filter(|&i| i < st.config.profiles.len());
                            let hk = sel.and_then(|i| st.config.profiles[i].hotkey);
                            (sel, hk, st.config.topmost, st.clicker.is_running())
                        };
                        let Some(idx) = sel_opt else {
                            return 0;
                        };
                        if running {
                            return 0;
                        }
                        hotkey::set_hotkey_enabled(false);
                        let res = open_hotkey_dialog(hwnd, "Profile Hotkey", cur_hk, true, topmost);
                        hotkey::set_hotkey_enabled(true);
                        if let Some(new_hk) = res {
                            let conflict = {
                                let st = state.borrow();
                                new_hk.and_then(|h| check_profile_bind_conflict(&st.config, idx, h))
                            };
                            if let Some(msg) = conflict {
                                show_app_error(hwnd, "Hotkey Conflict", &msg);
                                return 0;
                            }
                            let _guard = SuppressEditGuard::enter();
                            let mut st = state.borrow_mut();
                            if let Some(prof) = st.config.profiles.get_mut(idx) {
                                prof.hotkey = new_hk;
                            }
                            st.profile_dirty = true;
                            refresh_after_config_change(&mut st);
                        }
                    }
                    ID_ST_BTN_PROF_BIND_CLR => {
                        let _guard = SuppressEditGuard::enter();
                        let mut st = state.borrow_mut();
                        if st.clicker.is_running() {
                            return 0;
                        }
                        if let Some(sel) = st.settings_selected
                            && let Some(prof) = st.config.profiles.get_mut(sel)
                        {
                            prof.hotkey = None;
                            st.profile_dirty = true;
                            refresh_after_config_change(&mut st);
                        }
                    }
                    ID_ST_BTN_STOP_BIND => {
                        let (cur_stop, topmost, running) = {
                            let st = state.borrow();
                            (st.config.stop_hotkey, st.config.topmost, st.clicker.is_running())
                        };
                        if running {
                            return 0;
                        }
                        hotkey::set_hotkey_enabled(false);
                        let res = open_hotkey_dialog(
                            hwnd,
                            "Global Stop Hotkey",
                            cur_stop,
                            true,
                            topmost,
                        );
                        hotkey::set_hotkey_enabled(true);
                        if let Some(new_hk) = res {
                            let conflict = {
                                let st = state.borrow();
                                new_hk.and_then(|h| check_stop_bind_conflict(&st.config, h))
                            };
                            if let Some(msg) = conflict {
                                show_app_error(hwnd, "Hotkey Conflict", &msg);
                                return 0;
                            }
                            let _guard = SuppressEditGuard::enter();
                            let mut st = state.borrow_mut();
                            st.config.stop_hotkey = new_hk;
                            st.profile_dirty = true;
                            refresh_after_config_change(&mut st);
                        }
                    }
                    ID_ST_BTN_STOP_BIND_CLR => {
                        let _guard = SuppressEditGuard::enter();
                        let mut st = state.borrow_mut();
                        if st.clicker.is_running() {
                            return 0;
                        }
                        st.config.stop_hotkey = None;
                        st.profile_dirty = true;
                        refresh_after_config_change(&mut st);
                    }
                    ID_ST_BTN_SAVE_ONE => handle_save_single_dialog(state, hwnd),
                    ID_ST_BTN_LOAD_ONE => handle_load_profiles_dialog(state, hwnd, false),
                    ID_ST_BTN_SAVE_ALL => handle_save_all_dialog(state, hwnd),
                    ID_ST_BTN_LOAD_ALL => handle_load_profiles_dialog(state, hwnd, true),
                    ID_ST_BTN_GUIDE => {
                        let (cur_text, topmost) = {
                            let st = state.borrow();
                            (st.config.guide_text.clone(), st.config.topmost)
                        };
                        hotkey::set_hotkey_enabled(false);
                        let updated = open_guide_dialog(hwnd, &cur_text, topmost);
                        hotkey::set_hotkey_enabled(true);
                        if let Some(new_text) = updated {
                            let mut st = state.borrow_mut();
                            st.config.guide_text = new_text;
                            st.profile_dirty = true;
                            st.status_hint = Some(
                                "Guide edited. Use 'Save All...' to save it to .ini.".to_string(),
                            );
                            refresh_status_and_title(&mut st, false);
                        }
                    }
                    _ if is_blk_checkbox(id) => {
                        if SUPPRESS_EDIT.load(Ordering::Acquire) {
                            return 0;
                        }
                        let mut st = state.borrow_mut();
                        let res = st
                            .controls
                            .as_ref()
                            .map(|c| c.settings.read_blocks_for_click(id));
                        if let (Some(sel), Some((b, cleared_opposite))) = (st.settings_selected, res)
                            && let Some(prof) = st.config.profiles.get_mut(sel)
                        {
                            prof.blocks = b;
                            st.profile_dirty = true;
                            if cleared_opposite {
                                st.status_hint = Some(if b.has_any_multi() {
                                    "Switched profile blocks to Multi-Point mode.".to_string()
                                } else {
                                    "Switched profile blocks to Single Point mode.".to_string()
                                });
                            }
                        }
                        hotkey::sync_binds(&st.config);
                        st.config.save_if_exists();
                        refresh_status_and_title(&mut st, false);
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
                        ID_EDIT_HOURS
                            | ID_EDIT_MINS
                            | ID_EDIT_SECS
                            | ID_EDIT_MILLIS
                            | ID_EDIT_RAND_MIN
                            | ID_EDIT_RAND_MAX
                            | ID_EDIT_REPEAT
                            | ID_EDIT_X
                            | ID_EDIT_Y
                            | ID_SP_EDIT_OFFSET
                            | ID_SP_EDIT_CX
                            | ID_SP_EDIT_CY
                            | ID_SP_EDIT_CRGB
                            | ID_SP_EDIT_CTOL
                            | ID_MP_EDIT_CYCLES
                            | ID_TIM_EDIT_SD1
                            | ID_TIM_EDIT_SD2
                            | ID_TIM_EDIT_TL1
                            | ID_TIM_EDIT_TL2
                    ) {
                        let mut st = state.borrow_mut();
                        sync_active_profile_lenient(&mut st);
                        st.profile_dirty = true;
                        refresh_status_and_title(&mut st, false);
                    }
                }
                // CBN_SELCHANGE and LBN_SELCHANGE share notification code 1
                CBN_SELCHANGE => {
                    if SUPPRESS_EDIT.load(Ordering::Acquire) {
                        return 0;
                    }
                    match id {
                        ID_ST_LIST => {
                            let _guard = SuppressEditGuard::enter();
                            let mut st = state.borrow_mut();
                            let sel = st
                                .controls
                                .as_ref()
                                .and_then(|c| c.settings.selected_profile());
                            st.settings_selected = sel;
                            let prof_opt = sel.and_then(|i| st.config.profiles.get(i).cloned());
                            let len = st.config.profiles.len();
                            if let Some(c) = st.controls.as_ref() {
                                if let Some(prof) = prof_opt.as_ref() {
                                    c.settings.load_profile_selection(prof);
                                }
                                c.settings.update_buttons(len, sel);
                            }
                        }
                        ID_ST_COMBO_SWITCH => {
                            let mut st = state.borrow_mut();
                            let mode = st.controls.as_ref().map_or(
                                SwitchBindMode::DirectSwitch,
                                |c| {
                                    if get_combo_sel(c.settings.combo_switch) == 1 {
                                        SwitchBindMode::RequireStopFirst
                                    } else {
                                        SwitchBindMode::DirectSwitch
                                    }
                                },
                            );
                            st.config.switch_mode = mode;
                            st.profile_dirty = true;
                            st.config.save_if_exists();
                            st.status_hint = Some(match mode {
                                SwitchBindMode::DirectSwitch => {
                                    "Switch mode: Direct switch enabled.".to_string()
                                }
                                SwitchBindMode::RequireStopFirst => {
                                    "Switch mode: Stop first required.".to_string()
                                }
                            });
                            refresh_status_and_title(&mut st, false);
                        }
                        ID_COMBO_BUTTON | ID_COMBO_TYPE => {
                            let mut st = state.borrow_mut();
                            sync_active_profile_lenient(&mut st);
                            st.profile_dirty = true;
                            st.config.save_if_exists();
                            refresh_status_and_title(&mut st, false);
                        }
                        ID_SP_COMBO_COLOR => {
                            let mut st = state.borrow_mut();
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
                                #[cfg(feature = "hints")]
                                {
                                    st.status_hint = Some(color_status_hint(cond).to_string());
                                }
                            }
                            sync_active_profile_lenient(&mut st);
                            st.profile_dirty = true;
                            st.config.save_if_exists();
                            refresh_status_and_title(&mut st, false);
                        }
                        ID_TIM_COMBO_SD | ID_TIM_COMBO_TL_UNIT => {
                            let mut st = state.borrow_mut();
                            let tl_vis = active_profile(&st.config)
                                .is_some_and(|p| p.blocks.time_limit && p.show_advanced());
                            if let Some(c) = st.controls.as_ref() {
                                c.timing.refresh_enabled_states(tl_vis);
                                #[cfg(feature = "hints")]
                                if id == ID_TIM_COMBO_SD {
                                    st.status_hint = Some(
                                        sd_status_hint(c.timing.selected_sd_mode()).to_string(),
                                    );
                                }
                            }
                            sync_active_profile_lenient(&mut st);
                            st.profile_dirty = true;
                            st.config.save_if_exists();
                            refresh_status_and_title(&mut st, false);
                        }
                        ID_TIM_COMBO_TL => {
                            let _guard = SuppressEditGuard::enter();
                            let mut st = state.borrow_mut();
                            let Some(idx) = active_profile_idx(&st.config) else {
                                return 0;
                            };
                            let prev_tl = st.config.profiles[idx].time_limit;
                            let tl_vis = st.config.profiles[idx].blocks.time_limit
                                && st.config.profiles[idx].show_advanced();
                            if let Some(c) = st.controls.as_ref() {
                                c.timing.on_tl_combo_changed(&prev_tl, tl_vis);
                                let mode = c.timing.selected_tl_mode();
                                st.config.profiles[idx].time_limit.mode = mode;
                                #[cfg(feature = "hints")]
                                {
                                    st.status_hint = Some(tl_status_hint(mode).to_string());
                                }
                            }
                            st.profile_dirty = true;
                            st.config.save_if_exists();
                            refresh_status_and_title(&mut st, false);
                        }
                        ID_MP_COMBO_BUTTON => {
                            let mut st = state.borrow_mut();
                            sync_multi_editor_to_selected_point(&mut st);
                            st.config.save_if_exists();
                        }
                        ID_MP_COMBO_ACTION => {
                            let mut st = state.borrow_mut();
                            if let Some(c) = st.controls.as_ref() {
                                let act = idx_to_action(get_combo_sel(c.multi.combo_action));
                                c.multi.refresh_action_fields(act);
                                #[cfg(feature = "hints")]
                                {
                                    st.status_hint = Some(action_status_hint(act).to_string());
                                }
                            }
                            sync_multi_editor_to_selected_point(&mut st);
                            st.config.save_if_exists();
                            refresh_status_and_title(&mut st, false);
                        }
                        ID_MP_COMBO_TYPE => {
                            let mut st_ref = state.borrow_mut();
                            let st = &mut *st_ref;
                            let Some(idx) = active_profile_idx(&st.config) else {
                                return 0;
                            };
                            if let Some(c) = st.controls.as_ref()
                                && let Some(row) = c.multi.selected_row()
                                && let Some(pt) = st.config.profiles[idx].points.get_mut(row)
                            {
                                let new_act = if get_combo_sel(c.multi.combo_type) == 1 {
                                    crate::config::PointAction::Double
                                } else {
                                    crate::config::PointAction::Single
                                };
                                if pt.action != new_act {
                                    pt.action = new_act;
                                    c.multi.update_row(row, pt, false);
                                    st.profile_dirty = true;
                                }
                            }
                            sync_multi_editor_to_selected_point(st);
                            st.config.save_if_exists();
                            refresh_status_and_title(st, false);
                        }
                        ID_MP_COMBO_COLOR => {
                            let mut st = state.borrow_mut();
                            #[cfg(feature = "hints")]
                            {
                                let cond = st
                                    .controls
                                    .as_ref()
                                    .map(|c| get_color_condition_combo(c.multi.combo_color));
                                if let Some(cnd) = cond {
                                    st.status_hint = Some(color_status_hint(cnd).to_string());
                                }
                            }
                            sync_multi_editor_to_selected_point(&mut st);
                            st.config.save_if_exists();
                            refresh_status_and_title(&mut st, false);
                        }
                        _ => {}
                    }
                }
                _ => {}
            }
            0
        }
        WM_APP_PROFILE_TRIGGER => {
            handle_profile_bind_trigger(state, hwnd, wparam);
            0
        }
        WM_APP_PROFILE_HOLD_START => {
            handle_profile_hold_start(state, hwnd, wparam);
            0
        }
        WM_APP_PROFILE_HOLD_STOP => {
            let mut st = state.borrow_mut();
            if st.clicker.is_running() && st.running_profile == Some(wparam) {
                stop_clicking(&mut st);
            }
            0
        }
        WM_APP_GLOBAL_STOP => {
            let mut st = state.borrow_mut();
            if st.clicker.is_running() {
                stop_clicking(&mut st);
            }
            0
        }
        WM_APP_CLICKER_STOPPED => {
            let mut st = state.borrow_mut();
            if wparam != 0 && wparam == st.clicker.active_job_id() {
                stop_clicking(&mut st);
            }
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
            if let Ok(st) = state.try_borrow()
                && st.is_recording
            {
                let cnt = hotkey::recorded_event_count();
                let stop_lbl = record_stop_label(&st.config);
                st.picker.update_banner(&format!(
                    "REC | {cnt} events captured — Press {stop_lbl} to finish"
                ));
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
            if st.controls.is_some() {
                #[cfg(feature = "hints")]
                if let Some(c) = st.controls.as_ref() {
                    c.tooltip.set_max_width(new_dpi);
                }
                unsafe {
                    EnumChildWindows(hwnd, Some(apply_font_child), new_font as LPARAM);
                }
            }
            update_window_layout(&mut st, new_dpi, Some((suggested.left, suggested.top)));
            0
        }
        WM_CLOSE => {
            {
                let mut st = state.borrow_mut();
                st.clicker.stop();
                st.running_profile = None;
                st.picker.stop();
                st.highlight.hide();
                st.tray.remove(hwnd);
                if st.is_recording {
                    st.is_recording = false;
                    let _ = hotkey::stop_recording_and_take();
                }
                sync_active_profile_lenient(&mut st);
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
                st.running_profile = None;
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
