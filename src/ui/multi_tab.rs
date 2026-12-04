use windows_sys::Win32::Foundation::{HINSTANCE, HWND, LPARAM};
use windows_sys::Win32::Graphics::Gdi::HFONT;
use windows_sys::Win32::UI::Controls::{
    LVCF_TEXT, LVCF_WIDTH, LVCOLUMNW, LVIF_STATE, LVIF_TEXT, LVIS_FOCUSED, LVIS_SELECTED,
    LVIS_STATEIMAGEMASK, LVITEMW, LVM_DELETEALLITEMS, LVM_DELETECOLUMN, LVM_ENSUREVISIBLE,
    LVM_GETNEXTITEM, LVM_INSERTCOLUMNW, LVM_INSERTITEMW, LVM_SETITEMSTATE, LVM_SETITEMW,
    LVM_SETEXTENDEDLISTVIEWSTYLE, LVNI_SELECTED, LVS_EX_CHECKBOXES, LVS_EX_FULLROWSELECT,
    LVS_EX_GRIDLINES, LVS_REPORT, LVS_SHOWSELALWAYS, LVS_SINGLESEL, UDM_SETBUDDY, UDM_SETPOS32,
    WC_LISTVIEWW,
};
use windows_sys::Win32::UI::WindowsAndMessaging::{
    BS_AUTOCHECKBOX, BS_PUSHBUTTON, CBS_DROPDOWNLIST, ES_NUMBER, ES_READONLY, ES_RIGHT,
    SendMessageW, WS_BORDER, WS_EX_CLIENTEDGE, WS_GROUP, WS_TABSTOP, WS_VSCROLL,
};

use crate::clicker::MultiClickJob;
use crate::config::{AppConfig, ClickPoint, ColorCondition, PointAction, RepeatMode};
use crate::hotkey::vk_name;
use crate::ui::controls::{
    ID_MP_BTN_ADD, ID_MP_BTN_CLEAR, ID_MP_BTN_CLR_WIN, ID_MP_BTN_CPICK, ID_MP_BTN_DEL,
    ID_MP_BTN_DOWN, ID_MP_BTN_HELP, ID_MP_BTN_HIGHLIGHT, ID_MP_BTN_JUMP, ID_MP_BTN_LOAD,
    ID_MP_BTN_PICK_ADD, ID_MP_BTN_PICK_CUR, ID_MP_BTN_PICK_KEY, ID_MP_BTN_PICK_WIN,
    ID_MP_BTN_PICK2, ID_MP_BTN_RECORD, ID_MP_BTN_SAVE, ID_MP_BTN_UP, ID_MP_CHK_ADV,
    ID_MP_CHK_RANDOM,
    ID_MP_CHK_TRAY, ID_MP_CHK_WIN, ID_MP_COMBO_BUTTON, ID_MP_COMBO_COLOR, ID_MP_COMBO_SD,
    ID_MP_COMBO_TL, ID_MP_COMBO_TL_UNIT, ID_MP_COMBO_TYPE, ID_MP_EDIT_CLICKS, ID_MP_EDIT_CRGB,
    ID_MP_EDIT_CTOL, ID_MP_EDIT_CTOUT, ID_MP_EDIT_CX, ID_MP_EDIT_CY, ID_MP_EDIT_CYCLES,
    ID_MP_EDIT_DELAY, ID_MP_EDIT_DELAY_MAX, ID_MP_EDIT_HOLD_MS, ID_MP_EDIT_SD1, ID_MP_EDIT_SD2,
    ID_MP_EDIT_TL1, ID_MP_EDIT_TL2, ID_MP_EDIT_WIN, ID_MP_EDIT_X, ID_MP_EDIT_X2, ID_MP_EDIT_Y,
    ID_MP_EDIT_Y2, ID_MP_LIST, ID_MP_RADIO_TIMES, ID_MP_RADIO_UNTIL, ID_MP_UPDOWN_CLICKS,
    ID_MP_UPDOWN_CYCLES, TimingWidgets, create_ctrl, create_ctrl_raw, create_updown, get_color_condition_combo, get_combo_button, get_combo_sel, is_checked,
    load_color_trigger_controls, make_groupbox, make_label, make_radio, move_ctrl,
    parse_color_trigger_strict, populate_combo, set_check, set_combo_button, set_combo_sel,
    set_enabled, set_visible,
};
use crate::ui::tooltip::TooltipManager;
use crate::win_util::{format_rgb_hex, get_window_text, set_window_text, scale_px, to_wide};

pub struct MultiControls {
    pub list: HWND,
    pub col_count: usize,
    pub btn_pick_add: HWND,
    pub btn_add: HWND,
    pub btn_del: HWND,
    pub btn_up: HWND,
    pub btn_down: HWND,
    pub btn_clear: HWND,
    pub btn_record: HWND,
    pub btn_highlight: HWND,
    pub btn_jump: HWND,
    pub btn_save: HWND,
    pub btn_load: HWND,

    pub grp_point: HWND,
    pub lbl_x: HWND,
    pub edit_x: HWND,
    pub lbl_y: HWND,
    pub edit_y: HWND,
    pub btn_pick_cur: HWND,
    pub lbl_btn: HWND,
    pub combo_button: HWND,
    pub btn_pick_key: HWND,
    pub lbl_type: HWND,
    pub combo_type: HWND,
    pub combo_action: HWND,
    pub lbl_clicks: HWND,
    pub edit_clicks: HWND,
    pub updown_clicks: HWND,
    pub lbl_hold: HWND,
    pub edit_hold_ms: HWND,
    pub lbl_x2: HWND,
    pub edit_x2: HWND,
    pub lbl_y2: HWND,
    pub edit_y2: HWND,
    pub btn_pick2: HWND,
    pub lbl_delay: HWND,
    pub edit_delay: HWND,
    pub lbl_ms1: HWND,
    pub chk_random: HWND,
    pub edit_delay_max: HWND,
    pub lbl_ms2: HWND,

    pub grp_color: HWND,
    pub lbl_cond: HWND,
    pub combo_color: HWND,
    pub lbl_cx: HWND,
    pub edit_cx: HWND,
    pub lbl_cy: HWND,
    pub edit_cy: HWND,
    pub btn_cpick: HWND,
    pub edit_crgb: HWND,
    pub lbl_ctol: HWND,
    pub edit_ctol: HWND,
    pub lbl_ctout: HWND,
    pub edit_ctout: HWND,
    pub lbl_ctout_ms: HWND,

    pub grp_win: HWND,
    pub chk_win: HWND,
    pub btn_pick_win: HWND,
    pub btn_clr_win: HWND,
    pub edit_win: HWND,

    pub grp_repeat: HWND,
    pub radio_until: HWND,
    pub radio_times: HWND,
    pub edit_cycles: HWND,
    pub updown_cycles: HWND,
    pub lbl_cycles: HWND,
    pub timing: TimingWidgets,

    pub chk_advanced: HWND,
    pub btn_help: HWND,
    pub selected_key_vk: u32,
}

impl MultiControls {
    pub fn build(page: HWND, hinst: HINSTANCE, font: HFONT, dpi: u32) -> Self {
        let list = create_ctrl_raw(
            page,
            hinst,
            font,
            dpi,
            WC_LISTVIEWW,
            "",
            LVS_REPORT | LVS_SINGLESEL | LVS_SHOWSELALWAYS | WS_BORDER | WS_TABSTOP,
            0,
            8,
            6,
            336,
            116,
            ID_MP_LIST,
        );
        unsafe {
            SendMessageW(
                list,
                LVM_SETEXTENDEDLISTVIEWSTYLE,
                (LVS_EX_FULLROWSELECT | LVS_EX_GRIDLINES) as usize,
                (LVS_EX_FULLROWSELECT | LVS_EX_GRIDLINES) as LPARAM,
            );
        }

        let btn_pick_add = create_ctrl(
            page,
            hinst,
            font,
            dpi,
            "BUTTON",
            "Pick && Add",
            BS_PUSHBUTTON as u32 | WS_TABSTOP,
            0,
            350,
            6,
            86,
            22,
            ID_MP_BTN_PICK_ADD,
        );
        let btn_add = create_ctrl(
            page,
            hinst,
            font,
            dpi,
            "BUTTON",
            "Add",
            BS_PUSHBUTTON as u32 | WS_TABSTOP,
            0,
            350,
            30,
            86,
            22,
            ID_MP_BTN_ADD,
        );
        let btn_del = create_ctrl(
            page,
            hinst,
            font,
            dpi,
            "BUTTON",
            "Delete",
            BS_PUSHBUTTON as u32 | WS_TABSTOP,
            0,
            350,
            54,
            86,
            22,
            ID_MP_BTN_DEL,
        );
        let btn_up = create_ctrl(
            page,
            hinst,
            font,
            dpi,
            "BUTTON",
            "Up",
            BS_PUSHBUTTON as u32 | WS_TABSTOP,
            0,
            350,
            78,
            41,
            22,
            ID_MP_BTN_UP,
        );
        let btn_down = create_ctrl(
            page,
            hinst,
            font,
            dpi,
            "BUTTON",
            "Down",
            BS_PUSHBUTTON as u32 | WS_TABSTOP,
            0,
            395,
            78,
            41,
            22,
            ID_MP_BTN_DOWN,
        );
        let btn_clear = create_ctrl(
            page,
            hinst,
            font,
            dpi,
            "BUTTON",
            "Clear",
            BS_PUSHBUTTON as u32 | WS_TABSTOP,
            0,
            350,
            102,
            86,
            20,
            ID_MP_BTN_CLEAR,
        );

        let btn_record = create_ctrl(
            page,
            hinst,
            font,
            dpi,
            "BUTTON",
            "Record",
            BS_PUSHBUTTON as u32 | WS_TABSTOP,
            0,
            460,
            136,
            96,
            23,
            ID_MP_BTN_RECORD,
        );
        let btn_highlight = create_ctrl(
            page,
            hinst,
            font,
            dpi,
            "BUTTON",
            "Highlight",
            BS_PUSHBUTTON as u32 | WS_TABSTOP,
            0,
            460,
            162,
            96,
            22,
            ID_MP_BTN_HIGHLIGHT,
        );
        let btn_jump = create_ctrl(
            page,
            hinst,
            font,
            dpi,
            "BUTTON",
            "Jump",
            BS_PUSHBUTTON as u32 | WS_TABSTOP,
            0,
            460,
            186,
            96,
            22,
            ID_MP_BTN_JUMP,
        );

        let grp_point = make_groupbox(page, hinst, font, dpi, "Point settings", 8, 126, 428, 78);
        let lbl_x = make_label(page, hinst, font, dpi, "X:", 18, 149, 14, 16);
        let edit_x = create_ctrl(
            page,
            hinst,
            font,
            dpi,
            "EDIT",
            "0",
            ES_RIGHT as u32 | WS_TABSTOP,
            WS_EX_CLIENTEDGE,
            34,
            146,
            52,
            21,
            ID_MP_EDIT_X,
        );
        let lbl_y = make_label(page, hinst, font, dpi, "Y:", 92, 149, 14, 16);
        let edit_y = create_ctrl(
            page,
            hinst,
            font,
            dpi,
            "EDIT",
            "0",
            ES_RIGHT as u32 | WS_TABSTOP,
            WS_EX_CLIENTEDGE,
            108,
            146,
            52,
            21,
            ID_MP_EDIT_Y,
        );
        let btn_pick_cur = create_ctrl(
            page,
            hinst,
            font,
            dpi,
            "BUTTON",
            "Pick",
            BS_PUSHBUTTON as u32 | WS_TABSTOP,
            0,
            166,
            145,
            48,
            23,
            ID_MP_BTN_PICK_CUR,
        );
        let lbl_btn = make_label(page, hinst, font, dpi, "Button:", 222, 149, 44, 16);
        let combo_button = create_ctrl(
            page,
            hinst,
            font,
            dpi,
            "COMBOBOX",
            "",
            CBS_DROPDOWNLIST as u32 | WS_VSCROLL | WS_TABSTOP,
            0,
            268,
            145,
            62,
            110,
            ID_MP_COMBO_BUTTON,
        );
        populate_combo(combo_button, &["Left", "Right", "Middle"]);
        let btn_pick_key = create_ctrl(
            page,
            hinst,
            font,
            dpi,
            "BUTTON",
            "SPACE",
            BS_PUSHBUTTON as u32 | WS_TABSTOP,
            0,
            186,
            154,
            72,
            22,
            ID_MP_BTN_PICK_KEY,
        );
        let lbl_type = make_label(page, hinst, font, dpi, "Type:", 336, 149, 32, 16);
        let combo_type = create_ctrl(
            page,
            hinst,
            font,
            dpi,
            "COMBOBOX",
            "",
            CBS_DROPDOWNLIST as u32 | WS_VSCROLL | WS_TABSTOP,
            0,
            370,
            145,
            58,
            100,
            ID_MP_COMBO_TYPE,
        );
        populate_combo(combo_type, &["Single", "Double"]);
        let combo_action = create_ctrl(
            page,
            hinst,
            font,
            dpi,
            "COMBOBOX",
            "",
            CBS_DROPDOWNLIST as u32 | WS_VSCROLL | WS_TABSTOP,
            0,
            60,
            154,
            82,
            150,
            ID_MP_COMBO_TYPE,
        );
        populate_combo(
            combo_action,
            &[
                "Single",
                "Double",
                "Hold",
                "Drag",
                "Scroll Up",
                "Scroll Dn",
                "Key",
            ],
        );

        let lbl_clicks = make_label(page, hinst, font, dpi, "Clicks:", 18, 178, 38, 16);
        let edit_clicks = create_ctrl(
            page,
            hinst,
            font,
            dpi,
            "EDIT",
            "1",
            ES_RIGHT as u32 | ES_NUMBER as u32 | WS_TABSTOP,
            WS_EX_CLIENTEDGE,
            58,
            175,
            54,
            21,
            ID_MP_EDIT_CLICKS,
        );
        let updown_clicks = create_updown(page, hinst, edit_clicks, ID_MP_UPDOWN_CLICKS, 1, 9999);
        let lbl_hold = make_label(page, hinst, font, dpi, "Hold:", 360, 157, 28, 16);
        let edit_hold_ms = create_ctrl(
            page,
            hinst,
            font,
            dpi,
            "EDIT",
            "250",
            ES_RIGHT as u32 | ES_NUMBER as u32 | WS_TABSTOP,
            WS_EX_CLIENTEDGE,
            390,
            154,
            52,
            21,
            ID_MP_EDIT_HOLD_MS,
        );

        let lbl_x2 = make_label(page, hinst, font, dpi, "To X2:", 212, 185, 36, 16);
        let edit_x2 = create_ctrl(
            page,
            hinst,
            font,
            dpi,
            "EDIT",
            "0",
            ES_RIGHT as u32 | WS_TABSTOP,
            WS_EX_CLIENTEDGE,
            250,
            182,
            48,
            21,
            ID_MP_EDIT_X2,
        );
        let lbl_y2 = make_label(page, hinst, font, dpi, "Y2:", 304, 185, 16, 16);
        let edit_y2 = create_ctrl(
            page,
            hinst,
            font,
            dpi,
            "EDIT",
            "0",
            ES_RIGHT as u32 | WS_TABSTOP,
            WS_EX_CLIENTEDGE,
            322,
            182,
            48,
            21,
            ID_MP_EDIT_Y2,
        );
        let btn_pick2 = create_ctrl(
            page,
            hinst,
            font,
            dpi,
            "BUTTON",
            "Pick 2",
            BS_PUSHBUTTON as u32 | WS_TABSTOP,
            0,
            376,
            181,
            56,
            23,
            ID_MP_BTN_PICK2,
        );

        let lbl_delay = make_label(page, hinst, font, dpi, "Delay:", 120, 178, 36, 16);
        let edit_delay = create_ctrl(
            page,
            hinst,
            font,
            dpi,
            "EDIT",
            "100",
            ES_RIGHT as u32 | ES_NUMBER as u32 | WS_TABSTOP,
            WS_EX_CLIENTEDGE,
            158,
            175,
            52,
            21,
            ID_MP_EDIT_DELAY,
        );
        let lbl_ms1 = make_label(page, hinst, font, dpi, "ms", 214, 178, 22, 16);
        let chk_random = create_ctrl(
            page,
            hinst,
            font,
            dpi,
            "BUTTON",
            "Random up to:",
            BS_AUTOCHECKBOX as u32 | WS_TABSTOP,
            0,
            246,
            177,
            104,
            18,
            ID_MP_CHK_RANDOM,
        );
        let edit_delay_max = create_ctrl(
            page,
            hinst,
            font,
            dpi,
            "EDIT",
            "200",
            ES_RIGHT as u32 | ES_NUMBER as u32 | WS_TABSTOP,
            WS_EX_CLIENTEDGE,
            354,
            175,
            52,
            21,
            ID_MP_EDIT_DELAY_MAX,
        );
        let lbl_ms2 = make_label(page, hinst, font, dpi, "ms", 410, 178, 20, 16);

        // --- Per-point color trigger ---
        let grp_color = make_groupbox(page, hinst, font, dpi, "Per-point pixel trigger", 8, 264, 548, 48);
        let lbl_cond = make_label(page, hinst, font, dpi, "Trigger:", 18, 285, 44, 16);
        let combo_color = create_ctrl(
            page,
            hinst,
            font,
            dpi,
            "COMBOBOX",
            "",
            CBS_DROPDOWNLIST as u32 | WS_VSCROLL | WS_TABSTOP,
            0,
            64,
            282,
            104,
            110,
            ID_MP_COMBO_COLOR,
        );
        populate_combo(
            combo_color,
            &["Off", "Wait color", "Only if match", "Skip if match"],
        );
        let lbl_cx = make_label(page, hinst, font, dpi, "X:", 174, 285, 14, 16);
        let edit_cx = create_ctrl(
            page,
            hinst,
            font,
            dpi,
            "EDIT",
            "0",
            ES_RIGHT as u32 | WS_TABSTOP,
            WS_EX_CLIENTEDGE,
            190,
            282,
            44,
            21,
            ID_MP_EDIT_CX,
        );
        let lbl_cy = make_label(page, hinst, font, dpi, "Y:", 238, 285, 14, 16);
        let edit_cy = create_ctrl(
            page,
            hinst,
            font,
            dpi,
            "EDIT",
            "0",
            ES_RIGHT as u32 | WS_TABSTOP,
            WS_EX_CLIENTEDGE,
            254,
            282,
            44,
            21,
            ID_MP_EDIT_CY,
        );
        let btn_cpick = create_ctrl(
            page,
            hinst,
            font,
            dpi,
            "BUTTON",
            "Pick",
            BS_PUSHBUTTON as u32 | WS_TABSTOP,
            0,
            302,
            281,
            40,
            23,
            ID_MP_BTN_CPICK,
        );
        let edit_crgb = create_ctrl(
            page,
            hinst,
            font,
            dpi,
            "EDIT",
            "#FFFFFF",
            ES_RIGHT as u32 | WS_TABSTOP,
            WS_EX_CLIENTEDGE,
            346,
            282,
            58,
            21,
            ID_MP_EDIT_CRGB,
        );
        let lbl_ctol = make_label(page, hinst, font, dpi, "Tol:", 408, 285, 22, 16);
        let edit_ctol = create_ctrl(
            page,
            hinst,
            font,
            dpi,
            "EDIT",
            "10",
            ES_RIGHT as u32 | ES_NUMBER as u32 | WS_TABSTOP,
            WS_EX_CLIENTEDGE,
            432,
            282,
            28,
            21,
            ID_MP_EDIT_CTOL,
        );
        let lbl_ctout = make_label(page, hinst, font, dpi, "Max:", 464, 285, 26, 16);
        let edit_ctout = create_ctrl(
            page,
            hinst,
            font,
            dpi,
            "EDIT",
            "0",
            ES_RIGHT as u32 | ES_NUMBER as u32 | WS_TABSTOP,
            WS_EX_CLIENTEDGE,
            492,
            282,
            40,
            21,
            ID_MP_EDIT_CTOUT,
        );
        let lbl_ctout_ms = make_label(page, hinst, font, dpi, "ms", 535, 285, 18, 16);

        // --- Window binding ---
        let grp_win = make_groupbox(page, hinst, font, dpi, "Window binding", 8, 316, 548, 46);
        let chk_win = create_ctrl(
            page,
            hinst,
            font,
            dpi,
            "BUTTON",
            "Relative to window",
            BS_AUTOCHECKBOX as u32 | WS_TABSTOP,
            0,
            18,
            334,
            130,
            18,
            ID_MP_CHK_WIN,
        );
        let btn_pick_win = create_ctrl(
            page,
            hinst,
            font,
            dpi,
            "BUTTON",
            "Pick Win",
            BS_PUSHBUTTON as u32 | WS_TABSTOP,
            0,
            154,
            331,
            66,
            23,
            ID_MP_BTN_PICK_WIN,
        );
        let btn_clr_win = create_ctrl(
            page,
            hinst,
            font,
            dpi,
            "BUTTON",
            "Clear",
            BS_PUSHBUTTON as u32 | WS_TABSTOP,
            0,
            224,
            331,
            46,
            23,
            ID_MP_BTN_CLR_WIN,
        );
        let edit_win = create_ctrl(
            page,
            hinst,
            font,
            dpi,
            "EDIT",
            "(no window bound)",
            ES_READONLY as u32,
            WS_EX_CLIENTEDGE,
            276,
            332,
            270,
            21,
            ID_MP_EDIT_WIN,
        );

        // --- Cycle repeat, Timing & Tray ---
        let grp_repeat = make_groupbox(page, hinst, font, dpi, "Cycle repeat", 8, 208, 336, 44);
        let radio_until = make_radio(
            page,
            hinst,
            font,
            dpi,
            "Repeat until stopped",
            true,
            18,
            225,
            134,
            18,
            ID_MP_RADIO_UNTIL,
        );
        let radio_times = make_radio(
            page,
            hinst,
            font,
            dpi,
            "Repeat",
            false,
            158,
            225,
            56,
            18,
            ID_MP_RADIO_TIMES,
        );
        let edit_cycles = create_ctrl(
            page,
            hinst,
            font,
            dpi,
            "EDIT",
            "1",
            ES_RIGHT as u32 | ES_NUMBER as u32 | WS_GROUP | WS_TABSTOP,
            WS_EX_CLIENTEDGE,
            216,
            222,
            62,
            21,
            ID_MP_EDIT_CYCLES,
        );
        let updown_cycles = create_updown(page, hinst, edit_cycles, ID_MP_UPDOWN_CYCLES, 1, 999_999);
        let lbl_cycles = make_label(page, hinst, font, dpi, "cycles", 282, 225, 46, 16);

        let timing = TimingWidgets::create(
            page,
            hinst,
            font,
            dpi,
            18,
            406,
            ID_MP_CHK_TRAY,
            ID_MP_COMBO_SD,
            ID_MP_EDIT_SD1,
            ID_MP_EDIT_SD2,
            ID_MP_COMBO_TL,
            ID_MP_EDIT_TL1,
            ID_MP_EDIT_TL2,
            ID_MP_COMBO_TL_UNIT,
        );

        let btn_save = create_ctrl(
            page,
            hinst,
            font,
            dpi,
            "BUTTON",
            "Save...",
            BS_PUSHBUTTON as u32 | WS_TABSTOP,
            0,
            350,
            208,
            86,
            21,
            ID_MP_BTN_SAVE,
        );
        let btn_load = create_ctrl(
            page,
            hinst,
            font,
            dpi,
            "BUTTON",
            "Load...",
            BS_PUSHBUTTON as u32 | WS_TABSTOP,
            0,
            350,
            231,
            86,
            21,
            ID_MP_BTN_LOAD,
        );

        let chk_advanced = create_ctrl(
            page,
            hinst,
            font,
            dpi,
            "BUTTON",
            "Advanced",
            BS_AUTOCHECKBOX as u32 | WS_TABSTOP,
            0,
            8,
            256,
            120,
            20,
            ID_MP_CHK_ADV,
        );
        let btn_help = create_ctrl(
            page,
            hinst,
            font,
            dpi,
            "BUTTON",
            "?",
            BS_PUSHBUTTON as u32 | WS_TABSTOP,
            0,
            412,
            255,
            24,
            21,
            ID_MP_BTN_HELP,
        );

        let mut mc = Self {
            list,
            col_count: 0,
            btn_pick_add,
            btn_add,
            btn_del,
            btn_up,
            btn_down,
            btn_clear,
            btn_record,
            btn_highlight,
            btn_jump,
            btn_save,
            btn_load,
            grp_point,
            lbl_x,
            edit_x,
            lbl_y,
            edit_y,
            btn_pick_cur,
            lbl_btn,
            combo_button,
            btn_pick_key,
            lbl_type,
            combo_type,
            combo_action,
            lbl_clicks,
            edit_clicks,
            updown_clicks,
            lbl_hold,
            edit_hold_ms,
            lbl_x2,
            edit_x2,
            lbl_y2,
            edit_y2,
            btn_pick2,
            lbl_delay,
            edit_delay,
            lbl_ms1,
            chk_random,
            edit_delay_max,
            lbl_ms2,
            grp_color,
            lbl_cond,
            combo_color,
            lbl_cx,
            edit_cx,
            lbl_cy,
            edit_cy,
            btn_cpick,
            edit_crgb,
            lbl_ctol,
            edit_ctol,
            lbl_ctout,
            edit_ctout,
            lbl_ctout_ms,
            grp_win,
            chk_win,
            btn_pick_win,
            btn_clr_win,
            edit_win,
            grp_repeat,
            radio_until,
            radio_times,
            edit_cycles,
            updown_cycles,
            lbl_cycles,
            timing,
            chk_advanced,
            btn_help,
            selected_key_vk: 0x20,
        };
        mc.configure_columns(false, dpi);
        mc
    }

    pub fn configure_columns(&mut self, advanced: bool, dpi: u32) {
        while self.col_count > 0 {
            unsafe {
                SendMessageW(self.list, LVM_DELETECOLUMN, 0, 0);
            }
            self.col_count -= 1;
        }
        let ex_style = (LVS_EX_FULLROWSELECT | LVS_EX_GRIDLINES)
            | if advanced { LVS_EX_CHECKBOXES } else { 0 };
        unsafe {
            SendMessageW(
                self.list,
                LVM_SETEXTENDEDLISTVIEWSTYLE,
                (LVS_EX_FULLROWSELECT | LVS_EX_GRIDLINES | LVS_EX_CHECKBOXES) as usize,
                ex_style as LPARAM,
            );
        }

        let cols: &[(&str, i32)] = if advanced {
            &[
                ("#", 42),
                ("X, Y", 82),
                ("Action", 74),
                ("Input", 62),
                ("Clicks", 44),
                ("Delay", 66),
                ("Color", 70),
            ]
        } else {
            &[
                ("#", 28),
                ("X, Y", 84),
                ("Button", 56),
                ("Type", 52),
                ("Clicks", 44),
                ("Delay (ms)", 68),
            ]
        };
        for (idx, (title, width)) in cols.iter().enumerate() {
            let mut txt = to_wide(title);
            let col = LVCOLUMNW {
                mask: LVCF_TEXT | LVCF_WIDTH,
                fmt: 0,
                cx: scale_px(*width, dpi),
                pszText: txt.as_mut_ptr(),
                cchTextMax: 0,
                iSubItem: idx as i32,
                iImage: 0,
                iOrder: 0,
                cxMin: 0,
                cxDefault: 0,
                cxIdeal: 0,
            };
            unsafe {
                SendMessageW(self.list, LVM_INSERTCOLUMNW, idx, &col as *const _ as LPARAM);
            }
        }
        self.col_count = cols.len();
    }

    pub fn layout(&mut self, advanced: bool, dpi: u32, points: &[ClickPoint]) {
        self.configure_columns(advanced, dpi);

        if advanced {
            move_ctrl(self.list, dpi, 8, 6, 444, 126);
            move_ctrl(self.btn_pick_add, dpi, 460, 6, 96, 22);
            move_ctrl(self.btn_add, dpi, 460, 30, 96, 22);
            move_ctrl(self.btn_del, dpi, 460, 54, 96, 22);
            move_ctrl(self.btn_up, dpi, 460, 78, 46, 22);
            move_ctrl(self.btn_down, dpi, 510, 78, 46, 22);
            move_ctrl(self.btn_clear, dpi, 460, 102, 96, 22);
            move_ctrl(self.btn_record, dpi, 460, 136, 96, 23);
            move_ctrl(self.btn_highlight, dpi, 460, 162, 96, 22);
            move_ctrl(self.btn_jump, dpi, 460, 186, 96, 22);
            move_ctrl(self.btn_save, dpi, 460, 214, 96, 22);
            move_ctrl(self.btn_load, dpi, 460, 238, 96, 22);

            move_ctrl(self.grp_point, dpi, 8, 136, 444, 104);
            set_window_text(self.grp_point, "Point && Macro Action");
            move_ctrl(self.lbl_type, dpi, 18, 157, 40, 16);
            set_window_text(self.lbl_type, "Action:");
            move_ctrl(self.combo_action, dpi, 60, 154, 82, 150);
            move_ctrl(self.lbl_btn, dpi, 148, 157, 36, 16);
            set_window_text(self.lbl_btn, "Input:");
            move_ctrl(self.combo_button, dpi, 186, 154, 72, 110);
            move_ctrl(self.btn_pick_key, dpi, 186, 154, 72, 22);
            move_ctrl(self.lbl_clicks, dpi, 264, 157, 38, 16);
            move_ctrl(self.edit_clicks, dpi, 304, 154, 50, 21);
            unsafe {
                SendMessageW(self.updown_clicks, UDM_SETBUDDY, self.edit_clicks as usize, 0);
            }
            move_ctrl(self.lbl_hold, dpi, 360, 157, 28, 16);
            move_ctrl(self.edit_hold_ms, dpi, 390, 154, 52, 21);

            move_ctrl(self.lbl_x, dpi, 18, 185, 14, 16);
            move_ctrl(self.edit_x, dpi, 34, 182, 48, 21);
            move_ctrl(self.lbl_y, dpi, 88, 185, 14, 16);
            move_ctrl(self.edit_y, dpi, 104, 182, 48, 21);
            move_ctrl(self.btn_pick_cur, dpi, 158, 181, 44, 23);
            move_ctrl(self.lbl_x2, dpi, 212, 185, 36, 16);
            move_ctrl(self.edit_x2, dpi, 250, 182, 48, 21);
            move_ctrl(self.lbl_y2, dpi, 304, 185, 16, 16);
            move_ctrl(self.edit_y2, dpi, 322, 182, 48, 21);
            move_ctrl(self.btn_pick2, dpi, 376, 181, 56, 23);

            move_ctrl(self.lbl_delay, dpi, 18, 213, 36, 16);
            move_ctrl(self.edit_delay, dpi, 56, 210, 56, 21);
            move_ctrl(self.lbl_ms1, dpi, 116, 213, 20, 16);
            move_ctrl(self.chk_random, dpi, 146, 212, 104, 18);
            move_ctrl(self.edit_delay_max, dpi, 254, 210, 56, 21);
            move_ctrl(self.lbl_ms2, dpi, 314, 213, 22, 16);

            move_ctrl(self.grp_repeat, dpi, 8, 366, 548, 96);
            set_window_text(self.grp_repeat, "Cycle repeat, Timing && Tray");
            move_ctrl(self.radio_until, dpi, 18, 384, 134, 18);
            move_ctrl(self.radio_times, dpi, 160, 384, 56, 18);
            move_ctrl(self.edit_cycles, dpi, 218, 381, 62, 21);
            unsafe {
                SendMessageW(self.updown_cycles, UDM_SETBUDDY, self.edit_cycles as usize, 0);
            }
            move_ctrl(self.lbl_cycles, dpi, 284, 384, 46, 16);
            move_ctrl(self.chk_advanced, dpi, 8, 466, 120, 20);
            move_ctrl(self.btn_help, dpi, 532, 465, 24, 21);
        } else {
            move_ctrl(self.list, dpi, 8, 6, 336, 116);
            move_ctrl(self.btn_pick_add, dpi, 350, 6, 86, 22);
            move_ctrl(self.btn_add, dpi, 350, 30, 86, 22);
            move_ctrl(self.btn_del, dpi, 350, 54, 86, 22);
            move_ctrl(self.btn_up, dpi, 350, 78, 41, 22);
            move_ctrl(self.btn_down, dpi, 395, 78, 41, 22);
            move_ctrl(self.btn_clear, dpi, 350, 102, 86, 20);

            move_ctrl(self.grp_point, dpi, 8, 126, 428, 78);
            set_window_text(self.grp_point, "Point settings");
            move_ctrl(self.lbl_x, dpi, 18, 149, 14, 16);
            move_ctrl(self.edit_x, dpi, 34, 146, 52, 21);
            move_ctrl(self.lbl_y, dpi, 92, 149, 14, 16);
            move_ctrl(self.edit_y, dpi, 108, 146, 52, 21);
            move_ctrl(self.btn_pick_cur, dpi, 166, 145, 48, 23);
            move_ctrl(self.lbl_btn, dpi, 222, 149, 44, 16);
            set_window_text(self.lbl_btn, "Button:");
            move_ctrl(self.combo_button, dpi, 268, 145, 62, 110);
            move_ctrl(self.lbl_type, dpi, 336, 149, 32, 16);
            set_window_text(self.lbl_type, "Type:");
            move_ctrl(self.combo_type, dpi, 370, 145, 58, 100);

            move_ctrl(self.lbl_clicks, dpi, 18, 178, 38, 16);
            move_ctrl(self.edit_clicks, dpi, 58, 175, 54, 21);
            unsafe {
                SendMessageW(self.updown_clicks, UDM_SETBUDDY, self.edit_clicks as usize, 0);
            }
            move_ctrl(self.lbl_delay, dpi, 120, 178, 36, 16);
            move_ctrl(self.edit_delay, dpi, 158, 175, 52, 21);
            move_ctrl(self.lbl_ms1, dpi, 214, 178, 22, 16);
            move_ctrl(self.chk_random, dpi, 246, 177, 104, 18);
            move_ctrl(self.edit_delay_max, dpi, 354, 175, 52, 21);
            move_ctrl(self.lbl_ms2, dpi, 410, 178, 20, 16);

            move_ctrl(self.grp_repeat, dpi, 8, 208, 336, 44);
            set_window_text(self.grp_repeat, "Cycle repeat");
            move_ctrl(self.radio_until, dpi, 18, 225, 134, 18);
            move_ctrl(self.radio_times, dpi, 158, 225, 56, 18);
            move_ctrl(self.edit_cycles, dpi, 216, 222, 62, 21);
            unsafe {
                SendMessageW(self.updown_cycles, UDM_SETBUDDY, self.edit_cycles as usize, 0);
            }
            move_ctrl(self.lbl_cycles, dpi, 282, 225, 46, 16);
            move_ctrl(self.btn_save, dpi, 350, 208, 86, 21);
            move_ctrl(self.btn_load, dpi, 350, 231, 86, 21);
            move_ctrl(self.chk_advanced, dpi, 8, 256, 120, 20);
            move_ctrl(self.btn_help, dpi, 412, 255, 24, 21);
        }

        set_visible(self.combo_type, !advanced);
        set_visible(self.combo_action, advanced);
        for h in [
            self.btn_record,
            self.btn_highlight,
            self.btn_jump,
            self.lbl_hold,
            self.edit_hold_ms,
            self.lbl_x2,
            self.edit_x2,
            self.lbl_y2,
            self.edit_y2,
            self.btn_pick2,
            self.grp_color,
            self.lbl_cond,
            self.combo_color,
            self.lbl_cx,
            self.edit_cx,
            self.lbl_cy,
            self.edit_cy,
            self.btn_cpick,
            self.edit_crgb,
            self.lbl_ctol,
            self.edit_ctol,
            self.lbl_ctout,
            self.edit_ctout,
            self.lbl_ctout_ms,
            self.grp_win,
            self.chk_win,
            self.btn_pick_win,
            self.btn_clr_win,
            self.edit_win,
        ] {
            set_visible(h, advanced);
        }
        set_visible(self.btn_pick_key, false);
        self.timing.set_all_visible(advanced);

        let sel = self.selected_row();
        self.rebuild_listview(points, advanced);
        if let Some(idx) = sel.filter(|&i| i < points.len()) {
            self.select_row(idx);
            self.load_point_into_editor(&points[idx], advanced);
        } else if !points.is_empty() {
            self.select_row(0);
            self.load_point_into_editor(&points[0], advanced);
        } else {
            self.load_point_into_editor(&ClickPoint::default(), advanced);
        }
    }

    pub fn apply_config(&mut self, cfg: &AppConfig, dpi: u32) {
        let adv = cfg.multi_adv.expanded;
        set_check(self.chk_advanced, adv);
        set_check(
            self.radio_until,
            cfg.multi_repeat_mode == RepeatMode::UntilStopped,
        );
        set_check(
            self.radio_times,
            cfg.multi_repeat_mode == RepeatMode::Times,
        );
        set_window_text(self.edit_cycles, &cfg.multi_repeat_times.max(1).to_string());
        unsafe {
            SendMessageW(
                self.updown_cycles,
                UDM_SETPOS32,
                0,
                cfg.multi_repeat_times.max(1) as LPARAM,
            );
        }

        set_check(self.chk_win, cfg.multi_adv.window_binding.enabled);
        set_window_text(self.edit_win, &cfg.multi_adv.window_binding.display_label());
        self.timing.load(
            &cfg.multi_adv.start_delay,
            &cfg.multi_adv.time_limit,
            cfg.minimize_to_tray,
        );
        self.layout(adv, dpi, &cfg.points);
        self.update_buttons_enabled(cfg.points.len(), self.selected_row(), false, adv);
    }

    pub fn register_tooltips(&self, tt: &TooltipManager) {
        tt.add(
            self.btn_pick_add,
            "Свернуть окно и кликнуть по экрану, чтобы сразу добавить новый шаг.",
        );
        tt.add(
            self.btn_record,
            "Запись макроса: клики, удержания (>=180 мс), перетаскивания (>8 px), скролл и клавиши с реальными паузами. Стоп: Esc или горячая клавиша.",
        );
        tt.add(
            self.btn_highlight,
            "Подсветить на экране прицел (1.2 с) или линию перетаскивания для выбранного шага.",
        );
        tt.add(
            self.btn_jump,
            "Мгновенно переместить курсор в координаты выбранного шага.",
        );
        tt.add(
            self.btn_save,
            "Сохранить шаги Multi-Point, повторы, привязку к окну и тайминги в .ini профиль.",
        );
        tt.add(
            self.btn_load,
            "Загрузить .ini профиль Multi-Point без изменения настроек Single Point и хоткея.",
        );
        let action_tip = "Тип шага: Single, Double, Hold (Hold мс), Drag (X,Y -> X2,Y2), Scroll Up/Dn (шаги) или Key (клавиша).";
        for h in [self.lbl_type, self.combo_action] {
            tt.add(h, action_tip);
        }
        tt.add(
            self.btn_pick_key,
            "Выбрать клавишу клавиатуры для удержания в шаге Key.",
        );
        let hold_tip = "Время удержания кнопки/клавиши (Hold, мс) или длительность перетаскивания (Dur, мс).";
        for h in [self.lbl_hold, self.edit_hold_ms] {
            tt.add(h, hold_tip);
        }
        let drag_tip = "Конечные координаты перетаскивания (используются для действия Drag).";
        for h in [self.lbl_x2, self.edit_x2, self.lbl_y2, self.edit_y2, self.btn_pick2] {
            tt.add(h, drag_tip);
        }
        tt.add(
            self.chk_random,
            "Случайная пауза после шага в диапазоне от Delay до указанного максимума (мс).",
        );
        let color_tip = "Триггер по пикселю для шага: Off (выкл.), Wait color (ждать цвет), Only if match (если совпал), Skip if match (пропустить, если совпал).";
        for h in [
            self.lbl_cond,
            self.combo_color,
            self.edit_cx,
            self.edit_cy,
            self.edit_crgb,
        ] {
            tt.add(h, color_tip);
        }
        tt.add(self.btn_cpick, "Выбрать пиксель на экране и его цвет #RRGGBB.");
        for h in [self.lbl_ctol, self.edit_ctol] {
            tt.add(
                h,
                "Допустимое отклонение по каждому каналу RGB (0 = точное совпадение, 255 = любой цвет).",
            );
        }
        for h in [self.lbl_ctout, self.edit_ctout] {
            tt.add(
                h,
                "Таймаут ожидания (мс) для 'Wait color': 0 — ждать бесконечно; >0 — пропустить шаг по таймауту.",
            );
        }
        tt.add(
            self.chk_win,
            "Отсчитывать координаты X/Y от клиентской области привязанного окна.",
        );
        tt.add(
            self.btn_pick_win,
            "Выбрать целевое окно на экране для относительных координат (находится даже после перезапуска).",
        );
        tt.add(self.btn_clr_win, "Отвязать окно и вернуть экранные координаты.");
        tt.add(
            self.chk_advanced,
            "Показать/скрыть чекбоксы шагов, Record, Highlight/Jump, Drag/Hold/Key, триггер цвета, привязку к окну и тайминги.",
        );
        tt.add(self.btn_help, "Открыть краткую памятку по функциям.");
        self.timing.register_tooltips(tt);
    }

    pub fn rebuild_listview(&self, points: &[ClickPoint], advanced: bool) {
        unsafe {
            SendMessageW(self.list, LVM_DELETEALLITEMS, 0, 0);
        }
        for (idx, pt) in points.iter().enumerate() {
            let mut num_w = to_wide(&(idx + 1).to_string());
            let item = LVITEMW {
                mask: LVIF_TEXT,
                iItem: idx as i32,
                iSubItem: 0,
                state: 0,
                stateMask: 0,
                pszText: num_w.as_mut_ptr(),
                cchTextMax: 0,
                iImage: 0,
                lParam: 0,
                iIndent: 0,
                iGroupId: 0,
                cColumns: 0,
                puColumns: std::ptr::null_mut(),
                piColFmt: std::ptr::null_mut(),
                iGroup: 0,
            };
            unsafe {
                SendMessageW(self.list, LVM_INSERTITEMW, 0, &item as *const _ as LPARAM);
            }
            self.update_row(idx, pt, advanced);
        }
    }

    pub fn update_row(&self, row: usize, pt: &ClickPoint, advanced: bool) {
        set_lv_cell(self.list, row, 0, &(row + 1).to_string());
        let coords = if pt.action == PointAction::KeyPress {
            "-".to_string()
        } else {
            format!("{}, {}", pt.x, pt.y)
        };
        set_lv_cell(self.list, row, 1, &coords);

        if advanced {
            set_lv_cell(self.list, row, 2, pt.action.label());
            let input_str = match pt.action {
                PointAction::KeyPress => {
                    vk_name(pt.key_vk).unwrap_or_else(|| format!("VK_{:#X}", pt.key_vk))
                }
                PointAction::ScrollUp | PointAction::ScrollDown => "-".to_string(),
                _ => pt.button.label().to_string(),
            };
            set_lv_cell(self.list, row, 3, &input_str);
            set_lv_cell(self.list, row, 4, &pt.clicks.max(1).to_string());
            set_lv_cell(self.list, row, 5, &format_delay_cell(pt));
            let color_str = if pt.color.condition == ColorCondition::Off {
                "Off".to_string()
            } else {
                format_rgb_hex(pt.color.rgb)
            };
            set_lv_cell(self.list, row, 6, &color_str);

            let check_state = if pt.enabled { 2u32 << 12 } else { 1u32 << 12 };
            let item = LVITEMW {
                mask: LVIF_STATE,
                iItem: row as i32,
                iSubItem: 0,
                state: check_state,
                stateMask: LVIS_STATEIMAGEMASK,
                pszText: std::ptr::null_mut(),
                cchTextMax: 0,
                iImage: 0,
                lParam: 0,
                iIndent: 0,
                iGroupId: 0,
                cColumns: 0,
                puColumns: std::ptr::null_mut(),
                piColFmt: std::ptr::null_mut(),
                iGroup: 0,
            };
            unsafe {
                SendMessageW(self.list, LVM_SETITEMSTATE, row, &item as *const _ as LPARAM);
            }
        } else {
            set_lv_cell(self.list, row, 2, pt.button.label());
            let t_label = match pt.action {
                PointAction::Double => "Double",
                _ => pt.action.label(),
            };
            set_lv_cell(self.list, row, 3, t_label);
            set_lv_cell(self.list, row, 4, &pt.clicks.max(1).to_string());
            set_lv_cell(self.list, row, 5, &format_delay_cell(pt));
        }
    }

    pub fn selected_row(&self) -> Option<usize> {
        let idx = unsafe { SendMessageW(self.list, LVM_GETNEXTITEM, usize::MAX, LVNI_SELECTED as LPARAM) };
        if idx >= 0 { Some(idx as usize) } else { None }
    }

    pub fn select_row(&self, idx: usize) {
        let item = LVITEMW {
            mask: LVIF_STATE,
            iItem: idx as i32,
            iSubItem: 0,
            state: LVIS_SELECTED | LVIS_FOCUSED,
            stateMask: LVIS_SELECTED | LVIS_FOCUSED,
            pszText: std::ptr::null_mut(),
            cchTextMax: 0,
            iImage: 0,
            lParam: 0,
            iIndent: 0,
            iGroupId: 0,
            cColumns: 0,
            puColumns: std::ptr::null_mut(),
            piColFmt: std::ptr::null_mut(),
            iGroup: 0,
        };
        unsafe {
            SendMessageW(self.list, LVM_SETITEMSTATE, idx, &item as *const _ as LPARAM);
            SendMessageW(self.list, LVM_ENSUREVISIBLE, idx, 0);
        }
    }

    pub fn load_point_into_editor(&mut self, pt: &ClickPoint, advanced: bool) {
        self.selected_key_vk = pt.key_vk;
        set_window_text(self.edit_x, &pt.x.to_string());
        set_window_text(self.edit_y, &pt.y.to_string());
        set_window_text(self.edit_x2, &pt.x2.to_string());
        set_window_text(self.edit_y2, &pt.y2.to_string());
        set_window_text(self.edit_hold_ms, &pt.hold_ms.max(1).to_string());
        set_combo_button(self.combo_button, pt.button);
        let key_label = vk_name(pt.key_vk).unwrap_or_else(|| "SPACE".to_string());
        set_window_text(self.btn_pick_key, &key_label);

        set_combo_sel(
            self.combo_type,
            if pt.action == PointAction::Double { 1 } else { 0 },
        );
        set_combo_sel(self.combo_action, action_to_idx(pt.action));

        set_window_text(self.edit_clicks, &pt.clicks.max(1).to_string());
        unsafe {
            SendMessageW(
                self.updown_clicks,
                UDM_SETPOS32,
                0,
                pt.clicks.max(1) as LPARAM,
            );
        }
        set_window_text(self.edit_delay, &pt.delay_ms.max(1).to_string());
        set_check(self.chk_random, pt.random_delay);
        set_window_text(self.edit_delay_max, &pt.delay_max_ms.max(1).to_string());
        set_enabled(self.edit_delay_max, pt.random_delay);

        if advanced {
            self.refresh_action_fields(pt.action);
            load_color_trigger_controls(
                &pt.color,
                self.combo_color,
                self.edit_cx,
                self.edit_cy,
                self.btn_cpick,
                self.edit_crgb,
                self.edit_ctol,
                Some(self.edit_ctout),
            );
        } else {
            set_visible(self.combo_button, true);
            set_visible(self.btn_pick_key, false);
            set_enabled(self.edit_x, true);
            set_enabled(self.edit_y, true);
            set_enabled(self.btn_pick_cur, true);
            set_enabled(self.combo_button, true);
            set_enabled(self.edit_clicks, true);
        }
    }

    pub fn refresh_action_fields(&self, action: PointAction) {
        let is_key = action == PointAction::KeyPress;
        let is_drag = action == PointAction::Drag;
        let is_hold_or_drag = matches!(action, PointAction::Hold | PointAction::Drag | PointAction::KeyPress);
        let is_scroll = matches!(action, PointAction::ScrollUp | PointAction::ScrollDown);

        set_visible(self.combo_button, !is_key);
        set_visible(self.btn_pick_key, is_key);
        set_enabled(self.combo_button, !is_scroll);
        set_enabled(self.edit_x, !is_key);
        set_enabled(self.edit_y, !is_key);
        set_enabled(self.btn_pick_cur, !is_key);
        set_enabled(self.edit_x2, is_drag);
        set_enabled(self.edit_y2, is_drag);
        set_enabled(self.btn_pick2, is_drag);
        set_enabled(self.edit_hold_ms, is_hold_or_drag);
        set_window_text(self.lbl_clicks, if is_scroll { "Steps:" } else { "Clicks:" });
        set_window_text(self.lbl_hold, if is_drag { "Dur:" } else { "Hold:" });
    }

    pub fn read_point_lenient(&self, fallback: &ClickPoint, advanced: bool) -> ClickPoint {
        let action = if advanced {
            idx_to_action(get_combo_sel(self.combo_action))
        } else if get_combo_sel(self.combo_type) == 1 {
            PointAction::Double
        } else if matches!(fallback.action, PointAction::Single | PointAction::Double) {
            PointAction::Single
        } else {
            fallback.action
        };

        let mut pt = fallback.clone();
        pt.action = action;
        pt.x = get_window_text(self.edit_x).trim().parse().unwrap_or(fallback.x);
        pt.y = get_window_text(self.edit_y).trim().parse().unwrap_or(fallback.y);
        pt.x2 = get_window_text(self.edit_x2).trim().parse().unwrap_or(fallback.x2);
        pt.y2 = get_window_text(self.edit_y2).trim().parse().unwrap_or(fallback.y2);
        pt.button = get_combo_button(self.combo_button);
        pt.key_vk = self.selected_key_vk;
        pt.hold_ms = get_window_text(self.edit_hold_ms)
            .trim()
            .parse::<u64>()
            .unwrap_or(fallback.hold_ms)
            .max(1);
        pt.clicks = get_window_text(self.edit_clicks)
            .trim()
            .parse::<u32>()
            .unwrap_or(fallback.clicks)
            .max(1);
        pt.delay_ms = get_window_text(self.edit_delay)
            .trim()
            .parse::<u64>()
            .unwrap_or(fallback.delay_ms)
            .max(1);
        pt.random_delay = is_checked(self.chk_random);
        pt.delay_max_ms = get_window_text(self.edit_delay_max)
            .trim()
            .parse::<u64>()
            .unwrap_or(fallback.delay_max_ms)
            .max(1);

        if advanced {
            let cond = get_color_condition_combo(self.combo_color);
            if let Ok(c) = parse_color_trigger_strict(
                cond,
                self.edit_cx,
                self.edit_cy,
                self.edit_crgb,
                self.edit_ctol,
                Some(self.edit_ctout),
            ) {
                pt.color = c;
            } else {
                pt.color.condition = cond;
            }
        }
        pt
    }

    pub fn update_buttons_enabled(
        &self,
        len: usize,
        sel: Option<usize>,
        running: bool,
        advanced: bool,
    ) {
        let has_sel = sel.is_some();
        let can_up = sel.is_some_and(|i| i > 0);
        let can_down = sel.is_some_and(|i| i + 1 < len);
        set_enabled(self.btn_pick_add, !running);
        set_enabled(self.btn_add, !running);
        set_enabled(self.btn_del, !running && has_sel);
        set_enabled(self.btn_up, !running && can_up);
        set_enabled(self.btn_down, !running && can_down);
        set_enabled(self.btn_clear, !running && len > 0);
        set_enabled(self.btn_save, !running && len > 0);
        set_enabled(self.btn_load, !running);
        set_enabled(self.btn_record, !running);
        set_enabled(self.btn_highlight, !running && has_sel);
        set_enabled(self.btn_jump, !running && has_sel);
        set_enabled(self.btn_pick_win, !running && advanced);
        set_enabled(self.btn_clr_win, !running && advanced);
        if !running && advanced {
            let cur_act = idx_to_action(get_combo_sel(self.combo_action));
            self.refresh_action_fields(cur_act);
        } else if running {
            set_enabled(self.btn_pick_cur, false);
            set_enabled(self.btn_pick2, false);
        }
    }

    pub fn sync_lenient(&self, cfg: &mut AppConfig) {
        cfg.multi_adv.expanded = is_checked(self.chk_advanced);
        cfg.multi_repeat_mode = if is_checked(self.radio_times) {
            RepeatMode::Times
        } else {
            RepeatMode::UntilStopped
        };
        if let Ok(n) = get_window_text(self.edit_cycles).trim().parse::<u32>() {
            if n > 0 {
                cfg.multi_repeat_times = n;
            }
        }
        cfg.multi_adv.window_binding.enabled = is_checked(self.chk_win);
        let (sd, tl) = self.timing.read_lenient(&cfg.multi_adv.time_limit);
        cfg.multi_adv.start_delay = sd;
        cfg.multi_adv.time_limit = tl;
        cfg.minimize_to_tray = is_checked(self.timing.chk_tray);
    }

    pub fn build_job(&self, cfg: &mut AppConfig) -> Result<MultiClickJob, String> {
        let adv = is_checked(self.chk_advanced);
        if let Some(idx) = self.selected_row() {
            if idx < cfg.points.len() {
                let x = get_window_text(self.edit_x)
                    .trim()
                    .parse::<i32>()
                    .map_err(|_| "Invalid X coordinate in selected point.".to_string())?;
                let y = get_window_text(self.edit_y)
                    .trim()
                    .parse::<i32>()
                    .map_err(|_| "Invalid Y coordinate in selected point.".to_string())?;
                let x2 = if adv {
                    get_window_text(self.edit_x2)
                        .trim()
                        .parse::<i32>()
                        .map_err(|_| "Invalid X2 coordinate in selected point.".to_string())?
                } else {
                    cfg.points[idx].x2
                };
                let y2 = if adv {
                    get_window_text(self.edit_y2)
                        .trim()
                        .parse::<i32>()
                        .map_err(|_| "Invalid Y2 coordinate in selected point.".to_string())?
                } else {
                    cfg.points[idx].y2
                };
                let clicks = get_window_text(self.edit_clicks)
                    .trim()
                    .parse::<u32>()
                    .map_err(|_| "Invalid clicks/steps count in selected point.".to_string())?;
                if clicks == 0 {
                    return Err("Clicks/steps count must be at least 1.".to_string());
                }
                let delay_ms = get_window_text(self.edit_delay)
                    .trim()
                    .parse::<u64>()
                    .map_err(|_| "Invalid delay (ms) in selected point.".to_string())?;
                let random_delay = is_checked(self.chk_random);
                let delay_max_ms = if random_delay {
                    get_window_text(self.edit_delay_max)
                        .trim()
                        .parse::<u64>()
                        .map_err(|_| "Invalid max random delay (ms).".to_string())?
                } else {
                    cfg.points[idx].delay_max_ms
                };
                let hold_ms = if adv {
                    get_window_text(self.edit_hold_ms)
                        .trim()
                        .parse::<u64>()
                        .map_err(|_| "Invalid hold/duration (ms).".to_string())?
                        .max(1)
                } else {
                    cfg.points[idx].hold_ms
                };
                let color = if adv {
                    let cond = get_color_condition_combo(self.combo_color);
                    parse_color_trigger_strict(
                        cond,
                        self.edit_cx,
                        self.edit_cy,
                        self.edit_crgb,
                        self.edit_ctol,
                        Some(self.edit_ctout),
                    )?
                } else {
                    cfg.points[idx].color
                };

                let mut updated = self.read_point_lenient(&cfg.points[idx], adv);
                updated.x = x;
                updated.y = y;
                updated.x2 = x2;
                updated.y2 = y2;
                updated.clicks = clicks;
                updated.delay_ms = delay_ms.max(1);
                updated.random_delay = random_delay;
                updated.delay_max_ms = delay_max_ms.max(1);
                updated.hold_ms = hold_ms;
                updated.color = color;
                cfg.points[idx] = updated;
                self.update_row(idx, &cfg.points[idx], adv);
            }
        }

        if cfg.points.is_empty() {
            return Err("Add at least one point before starting Multi-Point mode.".to_string());
        }
        if adv && !cfg.points.iter().any(|p| p.enabled) {
            return Err("Enable at least one point checkbox before starting.".to_string());
        }

        let repeat_mode = if is_checked(self.radio_times) {
            RepeatMode::Times
        } else {
            RepeatMode::UntilStopped
        };
        let repeat_cycles = if repeat_mode == RepeatMode::Times {
            let n = get_window_text(self.edit_cycles)
                .trim()
                .parse::<u32>()
                .map_err(|_| "Invalid cycle repeat count.".to_string())?;
            if n == 0 {
                return Err("Cycle repeat count must be at least 1.".to_string());
            }
            Some(n as u64)
        } else {
            None
        };

        let (start_delay, time_limit) = if adv {
            self.timing.read_strict(&cfg.multi_adv.time_limit)?
        } else {
            (
                crate::config::StartDelayConfig::default(),
                crate::config::TimeLimitConfig::default(),
            )
        };

        let mut binding = cfg.multi_adv.window_binding.clone();
        binding.enabled = adv && is_checked(self.chk_win);
        if binding.enabled
            && binding.exe_name.is_empty()
            && binding.class_name.is_empty()
            && binding.title.is_empty()
        {
            return Err("Pick a target window or uncheck 'Relative to window'.".to_string());
        }

        self.sync_lenient(cfg);

        let points_to_run = if adv {
            cfg.points.clone()
        } else {
            cfg.points
                .iter()
                .map(|p| {
                    let mut c = p.clone();
                    c.enabled = true;
                    c
                })
                .collect()
        };

        Ok(MultiClickJob {
            points: points_to_run,
            repeat_cycles,
            window_binding: binding,
            start_delay,
            time_limit,
        })
    }
}

pub fn action_to_idx(action: PointAction) -> usize {
    match action {
        PointAction::Single => 0,
        PointAction::Double => 1,
        PointAction::Hold => 2,
        PointAction::Drag => 3,
        PointAction::ScrollUp => 4,
        PointAction::ScrollDown => 5,
        PointAction::KeyPress => 6,
    }
}

pub fn idx_to_action(idx: usize) -> PointAction {
    match idx {
        1 => PointAction::Double,
        2 => PointAction::Hold,
        3 => PointAction::Drag,
        4 => PointAction::ScrollUp,
        5 => PointAction::ScrollDown,
        6 => PointAction::KeyPress,
        _ => PointAction::Single,
    }
}

fn format_delay_cell(pt: &ClickPoint) -> String {
    if pt.random_delay {
        format!("{}-{}", pt.delay_ms, pt.delay_max_ms)
    } else {
        pt.delay_ms.to_string()
    }
}

fn set_lv_cell(lv: HWND, row: usize, col: i32, text: &str) {
    let mut wide = to_wide(text);
    let item = LVITEMW {
        mask: LVIF_TEXT,
        iItem: row as i32,
        iSubItem: col,
        state: 0,
        stateMask: 0,
        pszText: wide.as_mut_ptr(),
        cchTextMax: 0,
        iImage: 0,
        lParam: 0,
        iIndent: 0,
        iGroupId: 0,
        cColumns: 0,
        puColumns: std::ptr::null_mut(),
        piColFmt: std::ptr::null_mut(),
        iGroup: 0,
    };
    unsafe {
        SendMessageW(lv, LVM_SETITEMW, 0, &item as *const _ as LPARAM);
    }
}
