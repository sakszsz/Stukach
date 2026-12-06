use std::sync::atomic::{AtomicBool, Ordering};
use windows_sys::Win32::Foundation::{HINSTANCE, HWND, LPARAM, WPARAM};
use windows_sys::Win32::Graphics::Gdi::HFONT;
use windows_sys::Win32::UI::Controls::{
    BST_CHECKED, BST_UNCHECKED, UDM_SETBUDDY, UDM_SETPOS32, UDM_SETRANGE32, UDS_ALIGNRIGHT,
    UDS_ARROWKEYS, UDS_NOTHOUSANDS, UDS_SETBUDDYINT, UPDOWN_CLASSW,
};
use windows_sys::Win32::UI::Input::KeyboardAndMouse::EnableWindow;
use windows_sys::Win32::UI::WindowsAndMessaging::{
    BM_GETCHECK, BM_SETCHECK, BS_AUTOCHECKBOX, BS_AUTORADIOBUTTON, BS_GROUPBOX, CB_ADDSTRING,
    CB_GETCURSEL, CB_SETCURSEL, CBS_DROPDOWNLIST, CreateWindowExW, ES_NUMBER, ES_RIGHT, SW_HIDE,
    SW_SHOW, SWP_NOACTIVATE, SWP_NOCOPYBITS, SWP_NOZORDER, SendMessageW, SetWindowPos, ShowWindow,
    WM_SETFONT, WS_CHILD, WS_EX_CLIENTEDGE, WS_GROUP, WS_TABSTOP, WS_VISIBLE, WS_VSCROLL,
};

use crate::config::{
    ColorCondition, ColorTrigger, DurationUnit, MouseButton, StartDelayConfig, StartDelayMode,
    TimeLimitConfig, TimeLimitMode,
};
#[cfg(feature = "hints")]
use crate::ui::tooltip::TooltipManager;
use crate::win_util::{
    format_hhmm, format_rgb_hex, get_window_text, parse_hhmm, parse_rgb_hex, scale_px,
    set_window_text, to_wide,
};

pub const ID_TAB_MODE: i32 = 50;
pub const ID_STATUSBAR: i32 = 51;

// Single Point blocks (on ProfileView)
pub const ID_RADIO_FIXED: i32 = 101;
pub const ID_RADIO_RANDOM: i32 = 102;
pub const ID_EDIT_HOURS: i32 = 103;
pub const ID_EDIT_MINS: i32 = 104;
pub const ID_EDIT_SECS: i32 = 105;
pub const ID_EDIT_MILLIS: i32 = 106;
pub const ID_EDIT_RAND_MIN: i32 = 107;
pub const ID_EDIT_RAND_MAX: i32 = 108;

pub const ID_COMBO_BUTTON: i32 = 201;
pub const ID_COMBO_TYPE: i32 = 202;

pub const ID_RADIO_REPEAT_TIMES: i32 = 301;
pub const ID_RADIO_REPEAT_UNTIL: i32 = 302;
pub const ID_EDIT_REPEAT: i32 = 303;
pub const ID_UPDOWN_REPEAT: i32 = 304;

pub const ID_RADIO_CUR_POS: i32 = 401;
pub const ID_RADIO_PICK_POS: i32 = 402;
pub const ID_BTN_PICK: i32 = 403;
pub const ID_EDIT_X: i32 = 404;
pub const ID_EDIT_Y: i32 = 405;

pub const ID_SP_CHK_ADV: i32 = 420;
pub const ID_SP_CHK_HOLD: i32 = 421;
pub const ID_SP_CHK_OFFSET: i32 = 422;
pub const ID_SP_EDIT_OFFSET: i32 = 423;
pub const ID_SP_COMBO_COLOR: i32 = 424;
pub const ID_SP_EDIT_CX: i32 = 425;
pub const ID_SP_EDIT_CY: i32 = 426;
pub const ID_SP_BTN_CPICK: i32 = 427;
pub const ID_SP_EDIT_CRGB: i32 = 428;
pub const ID_SP_EDIT_CTOL: i32 = 429;

// Universal Timing & Tray (shared on ProfileView)
pub const ID_TIM_COMBO_SD: i32 = 430;
pub const ID_TIM_EDIT_SD1: i32 = 431;
pub const ID_TIM_EDIT_SD2: i32 = 432;
pub const ID_TIM_CHK_TRAY: i32 = 433;
pub const ID_TIM_COMBO_TL: i32 = 434;
pub const ID_TIM_EDIT_TL1: i32 = 435;
pub const ID_TIM_EDIT_TL2: i32 = 436;
pub const ID_TIM_COMBO_TL_UNIT: i32 = 437;

// Multi-Point blocks (on ProfileView)
pub const ID_MP_LIST: i32 = 701;
pub const ID_MP_BTN_PICK_ADD: i32 = 702;
pub const ID_MP_BTN_ADD: i32 = 703;
pub const ID_MP_BTN_DEL: i32 = 704;
pub const ID_MP_BTN_UP: i32 = 705;
pub const ID_MP_BTN_DOWN: i32 = 706;
pub const ID_MP_BTN_CLEAR: i32 = 707;

pub const ID_MP_EDIT_X: i32 = 710;
pub const ID_MP_EDIT_Y: i32 = 711;
pub const ID_MP_BTN_PICK_CUR: i32 = 712;
pub const ID_MP_COMBO_BUTTON: i32 = 713;
pub const ID_MP_COMBO_TYPE: i32 = 714;
pub const ID_MP_EDIT_CLICKS: i32 = 715;
pub const ID_MP_UPDOWN_CLICKS: i32 = 716;
pub const ID_MP_EDIT_DELAY: i32 = 717;
pub const ID_MP_CHK_RANDOM: i32 = 718;
pub const ID_MP_EDIT_DELAY_MAX: i32 = 719;

pub const ID_MP_RADIO_UNTIL: i32 = 720;
pub const ID_MP_RADIO_TIMES: i32 = 721;
pub const ID_MP_EDIT_CYCLES: i32 = 722;
pub const ID_MP_UPDOWN_CYCLES: i32 = 723;
pub const ID_MP_COMBO_ACTION: i32 = 724;

pub const ID_MP_BTN_RECORD: i32 = 731;
pub const ID_MP_BTN_HIGHLIGHT: i32 = 732;
pub const ID_MP_BTN_JUMP: i32 = 733;
pub const ID_MP_BTN_PICK_KEY: i32 = 734;
pub const ID_MP_EDIT_HOLD_MS: i32 = 735;
pub const ID_MP_EDIT_X2: i32 = 736;
pub const ID_MP_EDIT_Y2: i32 = 737;
pub const ID_MP_BTN_PICK2: i32 = 738;

pub const ID_MP_COMBO_COLOR: i32 = 740;
pub const ID_MP_EDIT_CX: i32 = 741;
pub const ID_MP_EDIT_CY: i32 = 742;
pub const ID_MP_BTN_CPICK: i32 = 743;
pub const ID_MP_EDIT_CRGB: i32 = 744;
pub const ID_MP_EDIT_CTOL: i32 = 745;
pub const ID_MP_EDIT_CTOUT: i32 = 746;

pub const ID_MP_CHK_WIN: i32 = 750;
pub const ID_MP_BTN_PICK_WIN: i32 = 751;
pub const ID_MP_BTN_CLR_WIN: i32 = 752;
pub const ID_MP_EDIT_WIN: i32 = 753;

// Settings Tab
pub const ID_ST_LIST: i32 = 901;
pub const ID_ST_EDIT_NAME: i32 = 902;
pub const ID_ST_BTN_NEW: i32 = 903;
pub const ID_ST_BTN_RENAME: i32 = 904;
pub const ID_ST_BTN_DEL: i32 = 905;
pub const ID_ST_BTN_UP: i32 = 906;
pub const ID_ST_BTN_DOWN: i32 = 907;
pub const ID_ST_BTN_SAVE_ONE: i32 = 908;
pub const ID_ST_BTN_LOAD_ONE: i32 = 909;
pub const ID_ST_BTN_SAVE_ALL: i32 = 910;
pub const ID_ST_BTN_LOAD_ALL: i32 = 911;
pub const ID_ST_BTN_GUIDE: i32 = 912;
pub const ID_ST_BTN_PROF_BIND: i32 = 913;
pub const ID_ST_BTN_PROF_BIND_CLR: i32 = 914;
pub const ID_ST_BTN_STOP_BIND: i32 = 915;
pub const ID_ST_BTN_STOP_BIND_CLR: i32 = 916;
pub const ID_ST_COMBO_SWITCH: i32 = 917;

pub const ID_ST_BLK_INTERVAL: i32 = 920;
pub const ID_ST_BLK_OPTIONS: i32 = 921;
pub const ID_ST_BLK_REPEAT: i32 = 922;
pub const ID_ST_BLK_CURSOR: i32 = 923;
pub const ID_ST_BLK_BEHAVIOR: i32 = 924;
pub const ID_ST_BLK_SINGLE_COLOR: i32 = 925;
pub const ID_ST_BLK_POINTS: i32 = 926;
pub const ID_ST_BLK_POINT_COLOR: i32 = 927;
pub const ID_ST_BLK_WINDOW: i32 = 928;
pub const ID_ST_BLK_CYCLES: i32 = 929;
pub const ID_ST_BLK_START_DELAY: i32 = 930;
pub const ID_ST_BLK_TIME_LIMIT: i32 = 931;
pub const ID_ST_BLK_TRAY: i32 = 932;

// Bottom bar
pub const ID_BTN_START: i32 = 501;
pub const ID_BTN_STOP: i32 = 502;
pub const ID_BTN_HOTKEY: i32 = 503;
pub const ID_BTN_TOPMOST: i32 = 504;

pub static SUPPRESS_EDIT: AtomicBool = AtomicBool::new(false);

pub struct SuppressEditGuard(bool);

impl SuppressEditGuard {
    pub fn enter() -> Self {
        let prev = SUPPRESS_EDIT.swap(true, Ordering::AcqRel);
        Self(prev)
    }
}

impl Drop for SuppressEditGuard {
    fn drop(&mut self) {
        SUPPRESS_EDIT.store(self.0, Ordering::Release);
    }
}

#[derive(Clone, Copy)]
pub struct UiFactory {
    pub parent: HWND,
    pub hinst: HINSTANCE,
    pub font: HFONT,
    pub dpi: u32,
}

impl UiFactory {
    pub fn new(parent: HWND, hinst: HINSTANCE, font: HFONT, dpi: u32) -> Self {
        Self {
            parent,
            hinst,
            font,
            dpi,
        }
    }

    pub fn ctrl(
        self,
        class: &str,
        text: &str,
        style: u32,
        ex_style: u32,
        bounds: (i32, i32, i32, i32),
        id: i32,
    ) -> HWND {
        let cls_w = to_wide(class);
        self.ctrl_raw(cls_w.as_ptr(), text, style, ex_style, bounds, id)
    }

    pub fn ctrl_raw(
        self,
        class: *const u16,
        text: &str,
        style: u32,
        ex_style: u32,
        bounds: (i32, i32, i32, i32),
        id: i32,
    ) -> HWND {
        let (x, y, w, h) = bounds;
        let txt_w = to_wide(text);
        unsafe {
            let ctrl = CreateWindowExW(
                ex_style,
                class,
                txt_w.as_ptr(),
                WS_CHILD | WS_VISIBLE | style,
                scale_px(x, self.dpi),
                scale_px(y, self.dpi),
                scale_px(w, self.dpi),
                scale_px(h, self.dpi),
                self.parent,
                id as isize as _,
                self.hinst,
                std::ptr::null(),
            );
            if !ctrl.is_null() && !self.font.is_null() {
                SendMessageW(ctrl, WM_SETFONT, self.font as WPARAM, 1);
            }
            ctrl
        }
    }

    pub fn updown(self, buddy: HWND, id: i32, min: i32, max: i32) -> HWND {
        unsafe {
            let ud = CreateWindowExW(
                0,
                UPDOWN_CLASSW,
                std::ptr::null(),
                WS_CHILD
                    | WS_VISIBLE
                    | UDS_ALIGNRIGHT
                    | UDS_SETBUDDYINT
                    | UDS_ARROWKEYS
                    | UDS_NOTHOUSANDS,
                0,
                0,
                0,
                0,
                self.parent,
                id as isize as _,
                self.hinst,
                std::ptr::null(),
            );
            if !ud.is_null() {
                SendMessageW(ud, UDM_SETBUDDY, buddy as WPARAM, 0);
                SendMessageW(ud, UDM_SETRANGE32, min as WPARAM, max as LPARAM);
                SendMessageW(ud, UDM_SETPOS32, 0, min as LPARAM);
            }
            ud
        }
    }

    pub fn groupbox(self, text: &str, bounds: (i32, i32, i32, i32)) -> HWND {
        self.ctrl("BUTTON", text, BS_GROUPBOX as u32, 0, bounds, 0)
    }

    pub fn label(self, text: &str, bounds: (i32, i32, i32, i32)) -> HWND {
        // SS_NOTIFY (0x0100) allows tooltips to fire when hovering static labels.
        const SS_NOTIFY: u32 = 0x0100;
        self.ctrl("STATIC", text, SS_NOTIFY, 0, bounds, 0)
    }

    pub fn radio(
        self,
        text: &str,
        group_start: bool,
        bounds: (i32, i32, i32, i32),
        id: i32,
    ) -> HWND {
        let grp = if group_start { WS_GROUP } else { 0 };
        self.ctrl(
            "BUTTON",
            text,
            BS_AUTORADIOBUTTON as u32 | grp | WS_TABSTOP,
            0,
            bounds,
            id,
        )
    }

    pub fn checkbox(self, text: &str, bounds: (i32, i32, i32, i32), id: i32) -> HWND {
        self.ctrl(
            "BUTTON",
            text,
            BS_AUTOCHECKBOX as u32 | WS_TABSTOP,
            0,
            bounds,
            id,
        )
    }
}

pub fn populate_combo(combo: HWND, items: &[&str]) {
    for item in items {
        let w = to_wide(item);
        unsafe {
            SendMessageW(combo, CB_ADDSTRING, 0, w.as_ptr() as LPARAM);
        }
    }
}

pub fn move_ctrl(hwnd: HWND, dpi: u32, x: i32, y: i32, w: i32, h: i32) {
    unsafe {
        SetWindowPos(
            hwnd,
            std::ptr::null_mut(),
            scale_px(x, dpi),
            scale_px(y, dpi),
            scale_px(w, dpi),
            scale_px(h, dpi),
            SWP_NOZORDER | SWP_NOACTIVATE,
        );
    }
}

pub fn move_ctrl_nocopy(hwnd: HWND, dpi: u32, x: i32, y: i32, w: i32, h: i32) {
    unsafe {
        SetWindowPos(
            hwnd,
            std::ptr::null_mut(),
            scale_px(x, dpi),
            scale_px(y, dpi),
            scale_px(w, dpi),
            scale_px(h, dpi),
            SWP_NOZORDER | SWP_NOACTIVATE | SWP_NOCOPYBITS,
        );
    }
}

pub fn set_visible(hwnd: HWND, visible: bool) {
    unsafe {
        ShowWindow(hwnd, if visible { SW_SHOW } else { SW_HIDE });
    }
}

pub fn set_enabled(hwnd: HWND, enabled: bool) {
    unsafe {
        EnableWindow(hwnd, if enabled { 1 } else { 0 });
    }
}

pub fn set_check(hwnd: HWND, checked: bool) {
    unsafe {
        SendMessageW(
            hwnd,
            BM_SETCHECK,
            if checked { BST_CHECKED } else { BST_UNCHECKED } as WPARAM,
            0,
        );
    }
}

pub fn is_checked(hwnd: HWND) -> bool {
    unsafe { SendMessageW(hwnd, BM_GETCHECK, 0, 0) as u32 == BST_CHECKED }
}

pub fn set_combo_sel(combo: HWND, idx: usize) {
    unsafe {
        SendMessageW(combo, CB_SETCURSEL, idx, 0);
    }
}

pub fn get_combo_sel(combo: HWND) -> usize {
    let idx = unsafe { SendMessageW(combo, CB_GETCURSEL, 0, 0) };
    if idx < 0 { 0 } else { idx as usize }
}

pub fn set_combo_button(combo: HWND, btn: MouseButton) {
    let idx = match btn {
        MouseButton::Left => 0,
        MouseButton::Right => 1,
        MouseButton::Middle => 2,
    };
    set_combo_sel(combo, idx);
}

pub fn get_combo_button(combo: HWND) -> MouseButton {
    match get_combo_sel(combo) {
        1 => MouseButton::Right,
        2 => MouseButton::Middle,
        _ => MouseButton::Left,
    }
}

pub fn set_color_condition_combo(combo: HWND, cond: ColorCondition) {
    let idx = match cond {
        ColorCondition::Off => 0,
        ColorCondition::WaitUntilMatch => 1,
        ColorCondition::OnlyIfMatch => 2,
        ColorCondition::OnlyIfDifferent => 3,
    };
    set_combo_sel(combo, idx);
}

pub fn get_color_condition_combo(combo: HWND) -> ColorCondition {
    match get_combo_sel(combo) {
        1 => ColorCondition::WaitUntilMatch,
        2 => ColorCondition::OnlyIfMatch,
        3 => ColorCondition::OnlyIfDifferent,
        _ => ColorCondition::Off,
    }
}

pub struct ColorControlGroup {
    pub combo: HWND,
    pub edit_x: HWND,
    pub edit_y: HWND,
    pub btn_pick: HWND,
    pub edit_rgb: HWND,
    pub edit_tol: HWND,
    pub edit_tout: Option<HWND>,
}

pub fn parse_color_trigger_strict(
    cond: ColorCondition,
    grp: &ColorControlGroup,
) -> Result<ColorTrigger, String> {
    if cond == ColorCondition::Off {
        return Ok(ColorTrigger {
            condition: ColorCondition::Off,
            x: get_window_text(grp.edit_x).trim().parse().unwrap_or(0),
            y: get_window_text(grp.edit_y).trim().parse().unwrap_or(0),
            rgb: parse_rgb_hex(&get_window_text(grp.edit_rgb)).unwrap_or(0x00FF_FFFF),
            tolerance: get_window_text(grp.edit_tol).trim().parse().unwrap_or(10),
            timeout_ms: grp
                .edit_tout
                .and_then(|h| get_window_text(h).trim().parse().ok())
                .unwrap_or(0),
        });
    }
    let x = get_window_text(grp.edit_x)
        .trim()
        .parse::<i32>()
        .map_err(|_| "Invalid color pixel X coordinate.".to_string())?;
    let y = get_window_text(grp.edit_y)
        .trim()
        .parse::<i32>()
        .map_err(|_| "Invalid color pixel Y coordinate.".to_string())?;
    let rgb = parse_rgb_hex(&get_window_text(grp.edit_rgb))
        .ok_or_else(|| "Invalid color hex (use #RRGGBB).".to_string())?;
    let tol_u32 = get_window_text(grp.edit_tol)
        .trim()
        .parse::<u32>()
        .map_err(|_| "Invalid color tolerance (0..255).".to_string())?;
    if tol_u32 > 255 {
        return Err("Color tolerance must be between 0 and 255.".to_string());
    }
    let timeout_ms = match grp.edit_tout {
        Some(h) => get_window_text(h)
            .trim()
            .parse::<u64>()
            .map_err(|_| "Invalid color wait timeout (ms).".to_string())?,
        None => 0,
    };
    Ok(ColorTrigger {
        condition: cond,
        x,
        y,
        rgb,
        tolerance: tol_u32 as u8,
        timeout_ms,
    })
}

pub fn load_color_trigger_controls(ct: &ColorTrigger, grp: &ColorControlGroup) {
    set_color_condition_combo(grp.combo, ct.condition);
    set_window_text(grp.edit_x, &ct.x.to_string());
    set_window_text(grp.edit_y, &ct.y.to_string());
    set_window_text(grp.edit_rgb, &format_rgb_hex(ct.rgb));
    set_window_text(grp.edit_tol, &ct.tolerance.to_string());
    if let Some(h) = grp.edit_tout {
        set_window_text(h, &ct.timeout_ms.to_string());
    }
    let active = ct.condition != ColorCondition::Off;
    set_enabled(grp.edit_x, active);
    set_enabled(grp.edit_y, active);
    set_enabled(grp.btn_pick, active);
    set_enabled(grp.edit_rgb, active);
    set_enabled(grp.edit_tol, active);
    if let Some(h) = grp.edit_tout {
        set_enabled(h, ct.condition == ColorCondition::WaitUntilMatch);
    }
}

/// Shared Universal Start Delay + Time Limit + Tray widget cluster on ProfileView.
pub struct TimingWidgets {
    pub grp_timing: HWND,
    pub lbl_sd: HWND,
    pub combo_sd: HWND,
    pub edit_sd1: HWND,
    pub lbl_sd_sep: HWND,
    pub edit_sd2: HWND,
    pub lbl_sd_s: HWND,
    pub chk_tray: HWND,

    pub lbl_tl: HWND,
    pub combo_tl: HWND,
    pub edit_tl1: HWND,
    pub lbl_tl_sep: HWND,
    pub edit_tl2: HWND,
    pub combo_tl_unit: HWND,
    pub lbl_tl_tail: HWND,
}

impl TimingWidgets {
    pub fn create(ui: UiFactory) -> Self {
        let grp_timing = ui.groupbox("Timing && Tray", (8, 380, 428, 76));
        let lbl_sd = ui.label("Start delay:", (18, 401, 64, 16));
        let combo_sd = ui.ctrl(
            "COMBOBOX",
            "",
            CBS_DROPDOWNLIST as u32 | WS_VSCROLL | WS_TABSTOP,
            0,
            (84, 398, 74, 100),
            ID_TIM_COMBO_SD,
        );
        populate_combo(combo_sd, &["None", "Fixed (s)", "Rand (s)"]);
        let edit_sd1 = ui.ctrl(
            "EDIT",
            "3",
            ES_RIGHT as u32 | ES_NUMBER as u32 | WS_TABSTOP,
            WS_EX_CLIENTEDGE,
            (162, 398, 38, 21),
            ID_TIM_EDIT_SD1,
        );
        let lbl_sd_sep = ui.label("-", (203, 401, 8, 16));
        let edit_sd2 = ui.ctrl(
            "EDIT",
            "5",
            ES_RIGHT as u32 | ES_NUMBER as u32 | WS_TABSTOP,
            WS_EX_CLIENTEDGE,
            (214, 398, 38, 21),
            ID_TIM_EDIT_SD2,
        );
        let lbl_sd_s = ui.label("s", (255, 401, 14, 16));
        let chk_tray = ui.checkbox("Minimize to tray", (282, 400, 136, 18), ID_TIM_CHK_TRAY);

        let lbl_tl = ui.label("Time limit:", (18, 427, 64, 16));
        let combo_tl = ui.ctrl(
            "COMBOBOX",
            "",
            CBS_DROPDOWNLIST as u32 | WS_VSCROLL | WS_TABSTOP,
            0,
            (84, 424, 122, 130),
            ID_TIM_COMBO_TL,
        );
        populate_combo(
            combo_tl,
            &[
                "None",
                "Fixed duration",
                "Random duration",
                "Schedule (HH:MM)",
                "Work / Pause",
            ],
        );
        let edit_tl1 = ui.ctrl(
            "EDIT",
            "60",
            ES_RIGHT as u32 | WS_TABSTOP,
            WS_EX_CLIENTEDGE,
            (212, 424, 52, 21),
            ID_TIM_EDIT_TL1,
        );
        let lbl_tl_sep = ui.label("to", (268, 427, 22, 16));
        let edit_tl2 = ui.ctrl(
            "EDIT",
            "120",
            ES_RIGHT as u32 | WS_TABSTOP,
            WS_EX_CLIENTEDGE,
            (294, 424, 52, 21),
            ID_TIM_EDIT_TL2,
        );
        let combo_tl_unit = ui.ctrl(
            "COMBOBOX",
            "",
            CBS_DROPDOWNLIST as u32 | WS_VSCROLL | WS_TABSTOP,
            0,
            (352, 424, 64, 90),
            ID_TIM_COMBO_TL_UNIT,
        );
        populate_combo(combo_tl_unit, &["sec", "min"]);
        let lbl_tl_tail = ui.label("s pause", (352, 427, 64, 16));

        Self {
            grp_timing,
            lbl_sd,
            combo_sd,
            edit_sd1,
            lbl_sd_sep,
            edit_sd2,
            lbl_sd_s,
            chk_tray,
            lbl_tl,
            combo_tl,
            edit_tl1,
            lbl_tl_sep,
            edit_tl2,
            combo_tl_unit,
            lbl_tl_tail,
        }
    }

    /// Position only the enabled subset of Universal blocks and return total height consumed (or 0).
    pub fn layout_filtered(
        &self,
        dpi: u32,
        y: i32,
        box_w: i32,
        show_sd: bool,
        show_tl: bool,
        show_tray: bool,
    ) -> i32 {
        let any = show_sd || show_tl || show_tray;
        if !any {
            set_visible(self.grp_timing, false);
            self.set_row1_sd_visible(false);
            set_visible(self.chk_tray, false);
            self.set_row2_tl_visible(false);
            return 0;
        }

        let row1 = show_sd || show_tray;
        let rows = i32::from(row1) + i32::from(show_tl);
        let box_h = 24 + rows * 26;
        let title = match (show_sd || show_tl, show_tray) {
            (true, true) => "Timing && Tray",
            (true, false) => "Timing",
            (false, true) => "System Tray",
            (false, false) => "",
        };
        set_window_text(self.grp_timing, title);
        move_ctrl(self.grp_timing, dpi, 8, y, box_w, box_h);
        set_visible(self.grp_timing, true);

        let mut cur_row_y = y + 18;
        if row1 {
            if show_sd {
                let x = 18;
                move_ctrl(self.lbl_sd, dpi, x, cur_row_y + 3, 64, 16);
                move_ctrl(self.combo_sd, dpi, x + 66, cur_row_y, 74, 100);
                move_ctrl(self.edit_sd1, dpi, x + 144, cur_row_y, 38, 21);
                move_ctrl(self.lbl_sd_sep, dpi, x + 185, cur_row_y + 3, 8, 16);
                move_ctrl(self.edit_sd2, dpi, x + 196, cur_row_y, 38, 21);
                move_ctrl(self.lbl_sd_s, dpi, x + 237, cur_row_y + 3, 14, 16);
                self.set_row1_sd_visible(true);
            } else {
                self.set_row1_sd_visible(false);
            }

            if show_tray {
                let tray_x = if show_sd { 282 } else { 18 };
                move_ctrl(self.chk_tray, dpi, tray_x, cur_row_y + 2, 136, 18);
                set_visible(self.chk_tray, true);
            } else {
                set_visible(self.chk_tray, false);
            }
            cur_row_y += 26;
        } else {
            self.set_row1_sd_visible(false);
            set_visible(self.chk_tray, false);
        }

        if show_tl {
            let x = 18;
            move_ctrl(self.lbl_tl, dpi, x, cur_row_y + 3, 64, 16);
            move_ctrl(self.combo_tl, dpi, x + 66, cur_row_y, 122, 130);
            move_ctrl(self.edit_tl1, dpi, x + 194, cur_row_y, 52, 21);
            move_ctrl(self.lbl_tl_sep, dpi, x + 250, cur_row_y + 3, 22, 16);
            move_ctrl(self.edit_tl2, dpi, x + 276, cur_row_y, 52, 21);
            move_ctrl(self.combo_tl_unit, dpi, x + 334, cur_row_y, 64, 90);
            move_ctrl(self.lbl_tl_tail, dpi, x + 334, cur_row_y + 3, 64, 16);
            self.set_row2_tl_visible(true);
        } else {
            self.set_row2_tl_visible(false);
        }

        self.refresh_enabled_states(show_tl);
        box_h
    }

    fn set_row1_sd_visible(&self, visible: bool) {
        for h in [
            self.lbl_sd,
            self.combo_sd,
            self.edit_sd1,
            self.lbl_sd_sep,
            self.edit_sd2,
            self.lbl_sd_s,
        ] {
            set_visible(h, visible);
        }
    }

    fn set_row2_tl_visible(&self, visible: bool) {
        for h in [
            self.lbl_tl,
            self.combo_tl,
            self.edit_tl1,
            self.lbl_tl_sep,
            self.edit_tl2,
            self.combo_tl_unit,
            self.lbl_tl_tail,
        ] {
            set_visible(h, visible);
        }
    }

    pub fn load(&self, sd: &StartDelayConfig, tl: &TimeLimitConfig, tray: bool, tl_visible: bool) {
        let sd_idx = match sd.mode {
            StartDelayMode::None => 0,
            StartDelayMode::Fixed => 1,
            StartDelayMode::Random => 2,
        };
        set_combo_sel(self.combo_sd, sd_idx);
        set_window_text(self.edit_sd1, &sd.secs_min.to_string());
        set_window_text(self.edit_sd2, &sd.secs_max.to_string());
        set_check(self.chk_tray, tray);

        let tl_idx = match tl.mode {
            TimeLimitMode::None => 0,
            TimeLimitMode::FixedDuration => 1,
            TimeLimitMode::RandomDuration => 2,
            TimeLimitMode::Schedule => 3,
            TimeLimitMode::WorkPause => 4,
        };
        set_combo_sel(self.combo_tl, tl_idx);
        set_combo_sel(
            self.combo_tl_unit,
            match tl.dur_unit {
                DurationUnit::Seconds => 0,
                DurationUnit::Minutes => 1,
            },
        );
        self.load_tl_texts(tl);
        self.refresh_enabled_states(tl_visible);
    }

    fn load_tl_texts(&self, tl: &TimeLimitConfig) {
        match tl.mode {
            TimeLimitMode::Schedule => {
                set_window_text(self.edit_tl1, &format_hhmm(tl.sched_start_mins));
                set_window_text(self.edit_tl2, &format_hhmm(tl.sched_end_mins));
            }
            TimeLimitMode::WorkPause => {
                set_window_text(self.edit_tl1, &tl.work_secs.to_string());
                set_window_text(self.edit_tl2, &tl.pause_secs.to_string());
            }
            _ => {
                set_window_text(self.edit_tl1, &tl.dur_min.to_string());
                set_window_text(self.edit_tl2, &tl.dur_max.to_string());
            }
        }
    }

    pub fn on_tl_combo_changed(&self, tl: &TimeLimitConfig, tl_visible: bool) {
        let mode = self.selected_tl_mode();
        let mut temp = *tl;
        temp.mode = mode;
        self.load_tl_texts(&temp);
        self.refresh_enabled_states(tl_visible);
    }

    pub fn selected_sd_mode(&self) -> StartDelayMode {
        match get_combo_sel(self.combo_sd) {
            1 => StartDelayMode::Fixed,
            2 => StartDelayMode::Random,
            _ => StartDelayMode::None,
        }
    }

    pub fn selected_tl_mode(&self) -> TimeLimitMode {
        match get_combo_sel(self.combo_tl) {
            1 => TimeLimitMode::FixedDuration,
            2 => TimeLimitMode::RandomDuration,
            3 => TimeLimitMode::Schedule,
            4 => TimeLimitMode::WorkPause,
            _ => TimeLimitMode::None,
        }
    }

    pub fn refresh_enabled_states(&self, tl_visible: bool) {
        let sd_mode = self.selected_sd_mode();
        set_enabled(self.edit_sd1, sd_mode != StartDelayMode::None);
        set_enabled(self.edit_sd2, sd_mode == StartDelayMode::Random);

        let tl_mode = self.selected_tl_mode();
        match tl_mode {
            TimeLimitMode::None => {
                set_enabled(self.edit_tl1, false);
                set_enabled(self.edit_tl2, false);
                set_window_text(self.lbl_tl_sep, "to");
                set_visible(self.combo_tl_unit, tl_visible);
                set_enabled(self.combo_tl_unit, false);
                set_visible(self.lbl_tl_tail, false);
            }
            TimeLimitMode::FixedDuration => {
                set_enabled(self.edit_tl1, true);
                set_enabled(self.edit_tl2, false);
                set_window_text(self.lbl_tl_sep, "to");
                set_visible(self.combo_tl_unit, tl_visible);
                set_enabled(self.combo_tl_unit, true);
                set_visible(self.lbl_tl_tail, false);
            }
            TimeLimitMode::RandomDuration => {
                set_enabled(self.edit_tl1, true);
                set_enabled(self.edit_tl2, true);
                set_window_text(self.lbl_tl_sep, "to");
                set_visible(self.combo_tl_unit, tl_visible);
                set_enabled(self.combo_tl_unit, true);
                set_visible(self.lbl_tl_tail, false);
            }
            TimeLimitMode::Schedule => {
                set_enabled(self.edit_tl1, true);
                set_enabled(self.edit_tl2, true);
                set_window_text(self.lbl_tl_sep, "-");
                set_visible(self.combo_tl_unit, false);
                set_visible(self.lbl_tl_tail, tl_visible);
                set_window_text(self.lbl_tl_tail, "HH:MM");
            }
            TimeLimitMode::WorkPause => {
                set_enabled(self.edit_tl1, true);
                set_enabled(self.edit_tl2, true);
                set_window_text(self.lbl_tl_sep, "s /");
                set_visible(self.combo_tl_unit, false);
                set_visible(self.lbl_tl_tail, tl_visible);
                set_window_text(self.lbl_tl_tail, "s pause");
            }
        }
    }

    pub fn read_strict(
        &self,
        prev_sd: &StartDelayConfig,
        prev_tl: &TimeLimitConfig,
        use_sd: bool,
        use_tl: bool,
    ) -> Result<(StartDelayConfig, TimeLimitConfig), String> {
        let sd = if use_sd {
            let sd_mode = self.selected_sd_mode();
            parse_start_delay_inputs(
                sd_mode,
                prev_sd,
                &get_window_text(self.edit_sd1),
                &get_window_text(self.edit_sd2),
            )?
        } else {
            StartDelayConfig::default()
        };

        let tl = if use_tl {
            let mut tl = *prev_tl;
            tl.mode = self.selected_tl_mode();
            tl.dur_unit = if get_combo_sel(self.combo_tl_unit) == 1 {
                DurationUnit::Minutes
            } else {
                DurationUnit::Seconds
            };

            match tl.mode {
                TimeLimitMode::None => {}
                TimeLimitMode::FixedDuration => {
                    let d = get_window_text(self.edit_tl1)
                        .trim()
                        .parse::<u32>()
                        .map_err(|_| "Invalid duration value.".to_string())?;
                    if d == 0 {
                        return Err("Duration must be at least 1.".to_string());
                    }
                    tl.dur_min = d;
                }
                TimeLimitMode::RandomDuration => {
                    let d1 = get_window_text(self.edit_tl1)
                        .trim()
                        .parse::<u32>()
                        .map_err(|_| "Invalid min duration value.".to_string())?;
                    let d2 = get_window_text(self.edit_tl2)
                        .trim()
                        .parse::<u32>()
                        .map_err(|_| "Invalid max duration value.".to_string())?;
                    if d1 == 0 || d2 == 0 {
                        return Err("Duration values must be at least 1.".to_string());
                    }
                    tl.dur_min = d1;
                    tl.dur_max = d2;
                }
                TimeLimitMode::Schedule => {
                    let s1 = parse_hhmm(&get_window_text(self.edit_tl1))
                        .ok_or_else(|| "Invalid schedule start time (use HH:MM).".to_string())?;
                    let s2 = parse_hhmm(&get_window_text(self.edit_tl2))
                        .ok_or_else(|| "Invalid schedule end time (use HH:MM).".to_string())?;
                    tl.sched_start_mins = s1;
                    tl.sched_end_mins = s2;
                }
                TimeLimitMode::WorkPause => {
                    let w = get_window_text(self.edit_tl1)
                        .trim()
                        .parse::<u32>()
                        .map_err(|_| "Invalid work seconds.".to_string())?;
                    let p = get_window_text(self.edit_tl2)
                        .trim()
                        .parse::<u32>()
                        .map_err(|_| "Invalid pause seconds.".to_string())?;
                    if w == 0 || p == 0 {
                        return Err("Work and pause seconds must be at least 1.".to_string());
                    }
                    tl.work_secs = w;
                    tl.pause_secs = p;
                }
            }
            tl
        } else {
            TimeLimitConfig::default()
        };

        Ok((sd, tl))
    }

    pub fn read_lenient(&self, prev_tl: &TimeLimitConfig) -> (StartDelayConfig, TimeLimitConfig) {
        let sd = StartDelayConfig {
            mode: self.selected_sd_mode(),
            secs_min: get_window_text(self.edit_sd1).trim().parse().unwrap_or(3),
            secs_max: get_window_text(self.edit_sd2).trim().parse().unwrap_or(5),
        };
        let mut tl = *prev_tl;
        tl.mode = self.selected_tl_mode();
        tl.dur_unit = if get_combo_sel(self.combo_tl_unit) == 1 {
            DurationUnit::Minutes
        } else {
            DurationUnit::Seconds
        };
        match tl.mode {
            TimeLimitMode::Schedule => {
                if let Some(s1) = parse_hhmm(&get_window_text(self.edit_tl1)) {
                    tl.sched_start_mins = s1;
                }
                if let Some(s2) = parse_hhmm(&get_window_text(self.edit_tl2)) {
                    tl.sched_end_mins = s2;
                }
            }
            TimeLimitMode::WorkPause => {
                if let Ok(w) = get_window_text(self.edit_tl1).trim().parse::<u32>() {
                    tl.work_secs = w.max(1);
                }
                if let Ok(p) = get_window_text(self.edit_tl2).trim().parse::<u32>() {
                    tl.pause_secs = p.max(1);
                }
            }
            _ => {
                if let Ok(d1) = get_window_text(self.edit_tl1).trim().parse::<u32>() {
                    tl.dur_min = d1.max(1);
                }
                if let Ok(d2) = get_window_text(self.edit_tl2).trim().parse::<u32>() {
                    tl.dur_max = d2.max(1);
                }
            }
        }
        (sd, tl)
    }

    #[cfg(feature = "hints")]
    pub fn register_tooltips(&self, tt: &TooltipManager) {
        let sd_tip = "Пауза перед первым кликом (фиксированная или случайная, в секундах).";
        for ctrl in [self.lbl_sd, self.combo_sd, self.edit_sd1, self.edit_sd2] {
            tt.set(ctrl, sd_tip);
        }
        tt.set(
            self.chk_tray,
            "При сворачивании прятать окно в системный трей (правый клик по иконке — меню).",
        );
        let tl_tip = "Авто-стоп или расписание: фикс./случ. длительность, расписание (HH:MM, вкл. переход через полночь) или циклы Работа/Пауза.";
        for ctrl in [
            self.lbl_tl,
            self.combo_tl,
            self.edit_tl1,
            self.edit_tl2,
            self.combo_tl_unit,
        ] {
            tt.set(ctrl, tl_tip);
        }
    }
}

pub fn parse_start_delay_inputs(
    mode: StartDelayMode,
    prev: &StartDelayConfig,
    s1: &str,
    s2: &str,
) -> Result<StartDelayConfig, String> {
    match mode {
        StartDelayMode::None => Ok(StartDelayConfig {
            mode,
            secs_min: prev.secs_min,
            secs_max: prev.secs_max,
        }),
        StartDelayMode::Fixed => {
            let sd1 = s1
                .trim()
                .parse::<u32>()
                .map_err(|_| "Invalid start delay (seconds).".to_string())?;
            let sd2 = s2.trim().parse::<u32>().unwrap_or(prev.secs_max);
            Ok(StartDelayConfig {
                mode,
                secs_min: sd1,
                secs_max: sd2,
            })
        }
        StartDelayMode::Random => {
            let sd1 = s1
                .trim()
                .parse::<u32>()
                .map_err(|_| "Invalid start delay (seconds).".to_string())?;
            let sd2 = s2
                .trim()
                .parse::<u32>()
                .map_err(|_| "Invalid max start delay (seconds).".to_string())?;
            Ok(StartDelayConfig {
                mode,
                secs_min: sd1,
                secs_max: sd2,
            })
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn start_delay_none_ignores_empty_or_invalid_inputs() {
        let prev = StartDelayConfig {
            mode: StartDelayMode::Fixed,
            secs_min: 7,
            secs_max: 12,
        };
        let none_res =
            parse_start_delay_inputs(StartDelayMode::None, &prev, "", "invalid").expect("none ok");
        assert_eq!(none_res.mode, StartDelayMode::None);
        assert_eq!(none_res.secs_min, 7);
        assert_eq!(none_res.secs_max, 12);

        let fixed_res =
            parse_start_delay_inputs(StartDelayMode::Fixed, &prev, "4", "").expect("fixed ok");
        assert_eq!(fixed_res.secs_min, 4);
        assert_eq!(fixed_res.secs_max, 12);

        assert!(parse_start_delay_inputs(StartDelayMode::Fixed, &prev, "", "5").is_err());
        assert!(parse_start_delay_inputs(StartDelayMode::Random, &prev, "3", "").is_err());
        let rand_res =
            parse_start_delay_inputs(StartDelayMode::Random, &prev, "3", "9").expect("rand ok");
        assert_eq!(rand_res.secs_min, 3);
        assert_eq!(rand_res.secs_max, 9);
    }
}
