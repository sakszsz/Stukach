use std::sync::atomic::{AtomicBool, Ordering};
use windows_sys::Win32::Foundation::{HINSTANCE, HWND, LPARAM, WPARAM};
use windows_sys::Win32::Graphics::Gdi::HFONT;
use windows_sys::Win32::UI::Controls::{
    BST_CHECKED, BST_UNCHECKED, UDM_SETBUDDY, UDM_SETPOS32, UDM_SETRANGE32, UDS_ALIGNRIGHT,
    UDS_ARROWKEYS, UDS_NOTHOUSANDS, UDS_SETBUDDYINT, UPDOWN_CLASSW,
};
use windows_sys::Win32::UI::Input::KeyboardAndMouse::EnableWindow;
use windows_sys::Win32::UI::WindowsAndMessaging::{
    BM_GETCHECK, BM_SETCHECK, BS_AUTOCHECKBOX, BS_AUTORADIOBUTTON, CB_ADDSTRING, CB_GETCURSEL,
    CB_SETCURSEL, CBS_DROPDOWNLIST, CreateWindowExW, ES_NUMBER, ES_RIGHT, SW_HIDE, SW_SHOW,
    SWP_NOACTIVATE, SWP_NOZORDER, SendMessageW, SetWindowPos, ShowWindow, WM_SETFONT, WS_CHILD,
    WS_EX_CLIENTEDGE, WS_GROUP, WS_TABSTOP, WS_VISIBLE, WS_VSCROLL,
};

use crate::config::{
    ColorCondition, ColorTrigger, DurationUnit, MouseButton, StartDelayConfig, StartDelayMode,
    TimeLimitConfig, TimeLimitMode,
};
use crate::ui::tooltip::TooltipManager;
use crate::win_util::{
    format_hhmm, format_rgb_hex, get_window_text, parse_hhmm, parse_rgb_hex, scale_px,
    set_window_text, to_wide,
};

pub const ID_TAB_MODE: i32 = 50;
pub const ID_STATUSBAR: i32 = 51;

// Single Point tab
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

// Single Advanced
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
pub const ID_SP_COMBO_SD: i32 = 430;
pub const ID_SP_EDIT_SD1: i32 = 431;
pub const ID_SP_EDIT_SD2: i32 = 432;
pub const ID_SP_CHK_TRAY: i32 = 433;
pub const ID_SP_COMBO_TL: i32 = 434;
pub const ID_SP_EDIT_TL1: i32 = 435;
pub const ID_SP_EDIT_TL2: i32 = 436;
pub const ID_SP_COMBO_TL_UNIT: i32 = 437;
pub const ID_SP_BTN_HELP: i32 = 438;

// Multi Point tab
pub const ID_MP_LIST: i32 = 701;
pub const ID_MP_BTN_PICK_ADD: i32 = 702;
pub const ID_MP_BTN_ADD: i32 = 703;
pub const ID_MP_BTN_DEL: i32 = 704;
pub const ID_MP_BTN_UP: i32 = 705;
pub const ID_MP_BTN_DOWN: i32 = 706;
pub const ID_MP_BTN_CLEAR: i32 = 707;
pub const ID_MP_BTN_SAVE: i32 = 708;
pub const ID_MP_BTN_LOAD: i32 = 709;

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

// Multi Advanced
pub const ID_MP_CHK_ADV: i32 = 730;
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

pub const ID_MP_CHK_TRAY: i32 = 755;
pub const ID_MP_COMBO_SD: i32 = 756;
pub const ID_MP_EDIT_SD1: i32 = 757;
pub const ID_MP_EDIT_SD2: i32 = 758;
pub const ID_MP_COMBO_TL: i32 = 759;
pub const ID_MP_EDIT_TL1: i32 = 760;
pub const ID_MP_EDIT_TL2: i32 = 761;
pub const ID_MP_COMBO_TL_UNIT: i32 = 762;
pub const ID_MP_BTN_HELP: i32 = 763;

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

pub fn create_ctrl(
    parent: HWND,
    hinst: HINSTANCE,
    font: HFONT,
    dpi: u32,
    class: &str,
    text: &str,
    style: u32,
    ex_style: u32,
    x: i32,
    y: i32,
    w: i32,
    h: i32,
    id: i32,
) -> HWND {
    let cls_w = to_wide(class);
    create_ctrl_raw(
        parent,
        hinst,
        font,
        dpi,
        cls_w.as_ptr(),
        text,
        style,
        ex_style,
        x,
        y,
        w,
        h,
        id,
    )
}

pub fn create_ctrl_raw(
    parent: HWND,
    hinst: HINSTANCE,
    font: HFONT,
    dpi: u32,
    class: *const u16,
    text: &str,
    style: u32,
    ex_style: u32,
    x: i32,
    y: i32,
    w: i32,
    h: i32,
    id: i32,
) -> HWND {
    let txt_w = to_wide(text);
    unsafe {
        let ctrl = CreateWindowExW(
            ex_style,
            class,
            txt_w.as_ptr(),
            WS_CHILD | WS_VISIBLE | style,
            scale_px(x, dpi),
            scale_px(y, dpi),
            scale_px(w, dpi),
            scale_px(h, dpi),
            parent,
            id as isize as _,
            hinst,
            std::ptr::null(),
        );
        if !ctrl.is_null() && !font.is_null() {
            SendMessageW(ctrl, WM_SETFONT, font as WPARAM, 1);
        }
        ctrl
    }
}

pub fn create_updown(
    parent: HWND,
    hinst: HINSTANCE,
    buddy: HWND,
    id: i32,
    min: i32,
    max: i32,
) -> HWND {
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
            parent,
            id as isize as _,
            hinst,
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

pub fn parse_color_trigger_strict(
    cond: ColorCondition,
    edit_x: HWND,
    edit_y: HWND,
    edit_rgb: HWND,
    edit_tol: HWND,
    edit_tout: Option<HWND>,
) -> Result<ColorTrigger, String> {
    if cond == ColorCondition::Off {
        return Ok(ColorTrigger {
            condition: ColorCondition::Off,
            x: get_window_text(edit_x).trim().parse().unwrap_or(0),
            y: get_window_text(edit_y).trim().parse().unwrap_or(0),
            rgb: parse_rgb_hex(&get_window_text(edit_rgb)).unwrap_or(0x00FF_FFFF),
            tolerance: get_window_text(edit_tol).trim().parse().unwrap_or(10),
            timeout_ms: edit_tout
                .and_then(|h| get_window_text(h).trim().parse().ok())
                .unwrap_or(0),
        });
    }
    let x = get_window_text(edit_x)
        .trim()
        .parse::<i32>()
        .map_err(|_| "Invalid color pixel X coordinate.".to_string())?;
    let y = get_window_text(edit_y)
        .trim()
        .parse::<i32>()
        .map_err(|_| "Invalid color pixel Y coordinate.".to_string())?;
    let rgb = parse_rgb_hex(&get_window_text(edit_rgb))
        .ok_or_else(|| "Invalid color hex (use #RRGGBB).".to_string())?;
    let tol_u32 = get_window_text(edit_tol)
        .trim()
        .parse::<u32>()
        .map_err(|_| "Invalid color tolerance (0..255).".to_string())?;
    if tol_u32 > 255 {
        return Err("Color tolerance must be between 0 and 255.".to_string());
    }
    let timeout_ms = match edit_tout {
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

pub fn load_color_trigger_controls(
    ct: &ColorTrigger,
    combo: HWND,
    edit_x: HWND,
    edit_y: HWND,
    btn_pick: HWND,
    edit_rgb: HWND,
    edit_tol: HWND,
    edit_tout: Option<HWND>,
) {
    set_color_condition_combo(combo, ct.condition);
    set_window_text(edit_x, &ct.x.to_string());
    set_window_text(edit_y, &ct.y.to_string());
    set_window_text(edit_rgb, &format_rgb_hex(ct.rgb));
    set_window_text(edit_tol, &ct.tolerance.to_string());
    if let Some(h) = edit_tout {
        set_window_text(h, &ct.timeout_ms.to_string());
    }
    let active = ct.condition != ColorCondition::Off;
    set_enabled(edit_x, active);
    set_enabled(edit_y, active);
    set_enabled(btn_pick, active);
    set_enabled(edit_rgb, active);
    set_enabled(edit_tol, active);
    if let Some(h) = edit_tout {
        set_enabled(h, ct.condition == ColorCondition::WaitUntilMatch);
    }
}

/// Shared Start Delay + Time Limit widget cluster reused by both Single Advanced and Multi Advanced.
pub struct TimingWidgets {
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
    #[allow(clippy::too_many_arguments)]
    pub fn create(
        parent: HWND,
        hinst: HINSTANCE,
        font: HFONT,
        dpi: u32,
        x: i32,
        y: i32,
        id_tray: i32,
        id_sd: i32,
        id_sd1: i32,
        id_sd2: i32,
        id_tl: i32,
        id_tl1: i32,
        id_tl2: i32,
        id_tl_unit: i32,
    ) -> Self {
        let lbl_sd = create_ctrl(
            parent,
            hinst,
            font,
            dpi,
            "STATIC",
            "Start delay:",
            0,
            0,
            x,
            y + 3,
            64,
            16,
            0,
        );
        let combo_sd = create_ctrl(
            parent,
            hinst,
            font,
            dpi,
            "COMBOBOX",
            "",
            CBS_DROPDOWNLIST as u32 | WS_VSCROLL | WS_TABSTOP,
            0,
            x + 66,
            y,
            74,
            100,
            id_sd,
        );
        populate_combo(combo_sd, &["None", "Fixed (s)", "Rand (s)"]);
        let edit_sd1 = create_ctrl(
            parent,
            hinst,
            font,
            dpi,
            "EDIT",
            "3",
            ES_RIGHT as u32 | ES_NUMBER as u32 | WS_TABSTOP,
            WS_EX_CLIENTEDGE,
            x + 144,
            y,
            38,
            21,
            id_sd1,
        );
        let lbl_sd_sep = create_ctrl(
            parent,
            hinst,
            font,
            dpi,
            "STATIC",
            "-",
            0,
            0,
            x + 185,
            y + 3,
            8,
            16,
            0,
        );
        let edit_sd2 = create_ctrl(
            parent,
            hinst,
            font,
            dpi,
            "EDIT",
            "5",
            ES_RIGHT as u32 | ES_NUMBER as u32 | WS_TABSTOP,
            WS_EX_CLIENTEDGE,
            x + 196,
            y,
            38,
            21,
            id_sd2,
        );
        let lbl_sd_s = create_ctrl(
            parent,
            hinst,
            font,
            dpi,
            "STATIC",
            "s",
            0,
            0,
            x + 237,
            y + 3,
            12,
            16,
            0,
        );
        let chk_tray = create_ctrl(
            parent,
            hinst,
            font,
            dpi,
            "BUTTON",
            "Minimize to tray",
            BS_AUTOCHECKBOX as u32 | WS_TABSTOP,
            0,
            x + 264,
            y + 2,
            136,
            18,
            id_tray,
        );

        let y2 = y + 26;
        let lbl_tl = create_ctrl(
            parent,
            hinst,
            font,
            dpi,
            "STATIC",
            "Time limit:",
            0,
            0,
            x,
            y2 + 3,
            64,
            16,
            0,
        );
        let combo_tl = create_ctrl(
            parent,
            hinst,
            font,
            dpi,
            "COMBOBOX",
            "",
            CBS_DROPDOWNLIST as u32 | WS_VSCROLL | WS_TABSTOP,
            0,
            x + 66,
            y2,
            122,
            130,
            id_tl,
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
        let edit_tl1 = create_ctrl(
            parent,
            hinst,
            font,
            dpi,
            "EDIT",
            "60",
            ES_RIGHT as u32 | WS_TABSTOP,
            WS_EX_CLIENTEDGE,
            x + 194,
            y2,
            52,
            21,
            id_tl1,
        );
        let lbl_tl_sep = create_ctrl(
            parent,
            hinst,
            font,
            dpi,
            "STATIC",
            "to",
            0,
            0,
            x + 250,
            y2 + 3,
            22,
            16,
            0,
        );
        let edit_tl2 = create_ctrl(
            parent,
            hinst,
            font,
            dpi,
            "EDIT",
            "120",
            ES_RIGHT as u32 | WS_TABSTOP,
            WS_EX_CLIENTEDGE,
            x + 276,
            y2,
            52,
            21,
            id_tl2,
        );
        let combo_tl_unit = create_ctrl(
            parent,
            hinst,
            font,
            dpi,
            "COMBOBOX",
            "",
            CBS_DROPDOWNLIST as u32 | WS_VSCROLL | WS_TABSTOP,
            0,
            x + 334,
            y2,
            64,
            90,
            id_tl_unit,
        );
        populate_combo(combo_tl_unit, &["sec", "min"]);
        let lbl_tl_tail = create_ctrl(
            parent,
            hinst,
            font,
            dpi,
            "STATIC",
            "s pause",
            0,
            0,
            x + 334,
            y2 + 3,
            64,
            16,
            0,
        );

        Self {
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

    pub fn set_all_visible(&self, visible: bool) {
        for h in [
            self.lbl_sd,
            self.combo_sd,
            self.edit_sd1,
            self.lbl_sd_sep,
            self.edit_sd2,
            self.lbl_sd_s,
            self.chk_tray,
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
        if visible {
            self.refresh_enabled_states();
        }
    }

    pub fn load(&self, sd: &StartDelayConfig, tl: &TimeLimitConfig, tray: bool) {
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
        self.refresh_enabled_states();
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

    pub fn on_tl_combo_changed(&self, tl: &TimeLimitConfig) {
        let mode = self.selected_tl_mode();
        let mut temp = *tl;
        temp.mode = mode;
        self.load_tl_texts(&temp);
        self.refresh_enabled_states();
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

    pub fn refresh_enabled_states(&self) {
        let sd_mode = self.selected_sd_mode();
        set_enabled(self.edit_sd1, sd_mode != StartDelayMode::None);
        set_enabled(self.edit_sd2, sd_mode == StartDelayMode::Random);

        let tl_mode = self.selected_tl_mode();
        match tl_mode {
            TimeLimitMode::None => {
                set_enabled(self.edit_tl1, false);
                set_enabled(self.edit_tl2, false);
                set_window_text(self.lbl_tl_sep, "to");
                set_visible(self.combo_tl_unit, true);
                set_enabled(self.combo_tl_unit, false);
                set_visible(self.lbl_tl_tail, false);
            }
            TimeLimitMode::FixedDuration => {
                set_enabled(self.edit_tl1, true);
                set_enabled(self.edit_tl2, false);
                set_window_text(self.lbl_tl_sep, "to");
                set_visible(self.combo_tl_unit, true);
                set_enabled(self.combo_tl_unit, true);
                set_visible(self.lbl_tl_tail, false);
            }
            TimeLimitMode::RandomDuration => {
                set_enabled(self.edit_tl1, true);
                set_enabled(self.edit_tl2, true);
                set_window_text(self.lbl_tl_sep, "to");
                set_visible(self.combo_tl_unit, true);
                set_enabled(self.combo_tl_unit, true);
                set_visible(self.lbl_tl_tail, false);
            }
            TimeLimitMode::Schedule => {
                set_enabled(self.edit_tl1, true);
                set_enabled(self.edit_tl2, true);
                set_window_text(self.lbl_tl_sep, "-");
                set_visible(self.combo_tl_unit, false);
                set_visible(self.lbl_tl_tail, true);
                set_window_text(self.lbl_tl_tail, "HH:MM");
            }
            TimeLimitMode::WorkPause => {
                set_enabled(self.edit_tl1, true);
                set_enabled(self.edit_tl2, true);
                set_window_text(self.lbl_tl_sep, "s /");
                set_visible(self.combo_tl_unit, false);
                set_visible(self.lbl_tl_tail, true);
                set_window_text(self.lbl_tl_tail, "s pause");
            }
        }
    }

    pub fn read_strict(
        &self,
        prev_tl: &TimeLimitConfig,
    ) -> Result<(StartDelayConfig, TimeLimitConfig), String> {
        let sd_mode = self.selected_sd_mode();
        let sd1 = get_window_text(self.edit_sd1)
            .trim()
            .parse::<u32>()
            .map_err(|_| "Invalid start delay (seconds).".to_string())?;
        let sd2 = if sd_mode == StartDelayMode::Random {
            get_window_text(self.edit_sd2)
                .trim()
                .parse::<u32>()
                .map_err(|_| "Invalid max start delay (seconds).".to_string())?
        } else {
            get_window_text(self.edit_sd2)
                .trim()
                .parse::<u32>()
                .unwrap_or(5)
        };
        let sd = StartDelayConfig {
            mode: sd_mode,
            secs_min: sd1,
            secs_max: sd2,
        };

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

    pub fn register_tooltips(&self, tt: &TooltipManager) {
        let sd_tip = "Пауза перед первым кликом (фиксированная или случайная, в секундах).";
        for h in [self.lbl_sd, self.combo_sd, self.edit_sd1, self.edit_sd2] {
            tt.add(h, sd_tip);
        }
        tt.add(
            self.chk_tray,
            "При сворачивании прятать окно в системный трей (правый клик по иконке — меню).",
        );
        let tl_tip = "Авто-стоп или расписание: фикс./случ. длительность, расписание (ЧЧ:ММ, вкл. переход через полночь) или циклы Работа/Пауза.";
        for h in [
            self.lbl_tl,
            self.combo_tl,
            self.edit_tl1,
            self.edit_tl2,
            self.combo_tl_unit,
        ] {
            tt.add(h, tl_tip);
        }
    }
}

pub fn make_groupbox(
    parent: HWND,
    hinst: HINSTANCE,
    font: HFONT,
    dpi: u32,
    text: &str,
    x: i32,
    y: i32,
    w: i32,
    h: i32,
) -> HWND {
    create_ctrl(
        parent,
        hinst,
        font,
        dpi,
        "BUTTON",
        text,
        windows_sys::Win32::UI::WindowsAndMessaging::BS_GROUPBOX as u32,
        0,
        x,
        y,
        w,
        h,
        0,
    )
}

pub fn make_label(
    parent: HWND,
    hinst: HINSTANCE,
    font: HFONT,
    dpi: u32,
    text: &str,
    x: i32,
    y: i32,
    w: i32,
    h: i32,
) -> HWND {
    // SS_NOTIFY (0x0100) allows tooltips to fire when hovering static labels.
    const SS_NOTIFY: u32 = 0x0100;
    create_ctrl(
        parent,
        hinst,
        font,
        dpi,
        "STATIC",
        text,
        SS_NOTIFY,
        0,
        x,
        y,
        w,
        h,
        0,
    )
}

pub fn make_radio(
    parent: HWND,
    hinst: HINSTANCE,
    font: HFONT,
    dpi: u32,
    text: &str,
    group_start: bool,
    x: i32,
    y: i32,
    w: i32,
    h: i32,
    id: i32,
) -> HWND {
    let grp = if group_start { WS_GROUP } else { 0 };
    create_ctrl(
        parent,
        hinst,
        font,
        dpi,
        "BUTTON",
        text,
        BS_AUTORADIOBUTTON as u32 | grp | WS_TABSTOP,
        0,
        x,
        y,
        w,
        h,
        id,
    )
}
