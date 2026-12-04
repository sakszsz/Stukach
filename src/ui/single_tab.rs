use windows_sys::Win32::Foundation::{HINSTANCE, HWND, LPARAM};
use windows_sys::Win32::Graphics::Gdi::HFONT;
use windows_sys::Win32::UI::Controls::UDM_SETPOS32;
use windows_sys::Win32::UI::WindowsAndMessaging::{
    BS_AUTOCHECKBOX, BS_PUSHBUTTON, CBS_DROPDOWNLIST, ES_NUMBER, ES_RIGHT, SendMessageW,
    WS_EX_CLIENTEDGE, WS_GROUP, WS_TABSTOP, WS_VSCROLL,
};

use crate::clicker::SingleClickJob;
use crate::config::{AppConfig, ClickType, ColorCondition, CursorMode, IntervalMode, RepeatMode};
use crate::ui::controls::{
    ID_BTN_PICK, ID_COMBO_BUTTON, ID_COMBO_TYPE, ID_EDIT_HOURS, ID_EDIT_MILLIS, ID_EDIT_MINS,
    ID_EDIT_RAND_MAX, ID_EDIT_RAND_MIN, ID_EDIT_REPEAT, ID_EDIT_SECS, ID_EDIT_X, ID_EDIT_Y,
    ID_RADIO_CUR_POS, ID_RADIO_FIXED, ID_RADIO_PICK_POS, ID_RADIO_RANDOM, ID_RADIO_REPEAT_TIMES,
    ID_RADIO_REPEAT_UNTIL, ID_SP_BTN_CPICK, ID_SP_BTN_HELP, ID_SP_CHK_ADV, ID_SP_CHK_HOLD,
    ID_SP_CHK_OFFSET, ID_SP_CHK_TRAY, ID_SP_COMBO_COLOR, ID_SP_COMBO_SD, ID_SP_COMBO_TL,
    ID_SP_COMBO_TL_UNIT, ID_SP_EDIT_CTOL, ID_SP_EDIT_CRGB, ID_SP_EDIT_CX, ID_SP_EDIT_CY,
    ID_SP_EDIT_OFFSET, ID_SP_EDIT_SD1, ID_SP_EDIT_SD2, ID_SP_EDIT_TL1, ID_SP_EDIT_TL2,
    ID_UPDOWN_REPEAT, TimingWidgets, create_ctrl, create_updown, get_color_condition_combo,
    get_combo_button, get_combo_sel, is_checked, load_color_trigger_controls, make_groupbox,
    make_label, make_radio, parse_color_trigger_strict, populate_combo, set_check,
    set_combo_button, set_combo_sel, set_enabled, set_visible,
};
use crate::ui::tooltip::TooltipManager;
use crate::win_util::{get_window_text, set_window_text};

pub struct SingleControls {
    pub radio_fixed: HWND,
    pub radio_random: HWND,
    pub edit_hours: HWND,
    pub edit_mins: HWND,
    pub edit_secs: HWND,
    pub edit_millis: HWND,
    pub edit_rand_min: HWND,
    pub edit_rand_max: HWND,
    pub combo_button: HWND,
    pub combo_type: HWND,
    pub radio_repeat_times: HWND,
    pub radio_repeat_until: HWND,
    pub edit_repeat: HWND,
    pub updown_repeat: HWND,
    pub radio_cur_pos: HWND,
    pub radio_pick_pos: HWND,
    pub btn_pick: HWND,
    pub edit_x: HWND,
    pub edit_y: HWND,

    pub chk_advanced: HWND,
    pub btn_help: HWND,
    pub grp_behavior: HWND,
    pub chk_hold: HWND,
    pub chk_offset: HWND,
    pub edit_offset: HWND,
    pub lbl_offset_px: HWND,

    pub grp_color: HWND,
    pub combo_color: HWND,
    pub lbl_cx: HWND,
    pub edit_cx: HWND,
    pub lbl_cy: HWND,
    pub edit_cy: HWND,
    pub btn_cpick: HWND,
    pub edit_crgb: HWND,
    pub lbl_ctol: HWND,
    pub edit_ctol: HWND,

    pub grp_timing: HWND,
    pub timing: TimingWidgets,
}

impl SingleControls {
    pub fn build(page: HWND, hinst: HINSTANCE, font: HFONT, dpi: u32) -> Self {
        make_groupbox(page, hinst, font, dpi, "Click interval", 8, 4, 428, 84);
        let radio_fixed = make_radio(page, hinst, font, dpi, "Fixed:", true, 18, 26, 52, 18, ID_RADIO_FIXED);
        let radio_random = make_radio(
            page,
            hinst,
            font,
            dpi,
            "Random between:",
            false,
            18,
            56,
            118,
            18,
            ID_RADIO_RANDOM,
        );
        let edit_hours = create_ctrl(
            page,
            hinst,
            font,
            dpi,
            "EDIT",
            "0",
            ES_RIGHT as u32 | ES_NUMBER as u32 | WS_GROUP | WS_TABSTOP,
            WS_EX_CLIENTEDGE,
            72,
            24,
            38,
            21,
            ID_EDIT_HOURS,
        );
        make_label(page, hinst, font, dpi, "hours", 113, 27, 32, 16);
        let edit_mins = create_ctrl(
            page,
            hinst,
            font,
            dpi,
            "EDIT",
            "0",
            ES_RIGHT as u32 | ES_NUMBER as u32 | WS_TABSTOP,
            WS_EX_CLIENTEDGE,
            148,
            24,
            38,
            21,
            ID_EDIT_MINS,
        );
        make_label(page, hinst, font, dpi, "mins", 189, 27, 28, 16);
        let edit_secs = create_ctrl(
            page,
            hinst,
            font,
            dpi,
            "EDIT",
            "0",
            ES_RIGHT as u32 | ES_NUMBER as u32 | WS_TABSTOP,
            WS_EX_CLIENTEDGE,
            220,
            24,
            38,
            21,
            ID_EDIT_SECS,
        );
        make_label(page, hinst, font, dpi, "secs", 261, 27, 26, 16);
        let edit_millis = create_ctrl(
            page,
            hinst,
            font,
            dpi,
            "EDIT",
            "100",
            ES_RIGHT as u32 | ES_NUMBER as u32 | WS_TABSTOP,
            WS_EX_CLIENTEDGE,
            290,
            24,
            54,
            21,
            ID_EDIT_MILLIS,
        );
        make_label(page, hinst, font, dpi, "milliseconds", 348, 27, 74, 16);

        let edit_rand_min = create_ctrl(
            page,
            hinst,
            font,
            dpi,
            "EDIT",
            "100",
            ES_RIGHT as u32 | ES_NUMBER as u32 | WS_TABSTOP,
            WS_EX_CLIENTEDGE,
            140,
            54,
            50,
            21,
            ID_EDIT_RAND_MIN,
        );
        make_label(page, hinst, font, dpi, "ms   and", 195, 57, 50, 16);
        let edit_rand_max = create_ctrl(
            page,
            hinst,
            font,
            dpi,
            "EDIT",
            "200",
            ES_RIGHT as u32 | ES_NUMBER as u32 | WS_TABSTOP,
            WS_EX_CLIENTEDGE,
            250,
            54,
            50,
            21,
            ID_EDIT_RAND_MAX,
        );
        make_label(page, hinst, font, dpi, "ms", 305, 57, 24, 16);

        make_groupbox(page, hinst, font, dpi, "Click options", 8, 94, 209, 84);
        make_label(page, hinst, font, dpi, "Mouse button:", 18, 118, 84, 16);
        let combo_button = create_ctrl(
            page,
            hinst,
            font,
            dpi,
            "COMBOBOX",
            "",
            CBS_DROPDOWNLIST as u32 | WS_VSCROLL | WS_TABSTOP,
            0,
            106,
            114,
            98,
            120,
            ID_COMBO_BUTTON,
        );
        populate_combo(combo_button, &["Left", "Right", "Middle"]);
        make_label(page, hinst, font, dpi, "Click type:", 18, 148, 84, 16);
        let combo_type = create_ctrl(
            page,
            hinst,
            font,
            dpi,
            "COMBOBOX",
            "",
            CBS_DROPDOWNLIST as u32 | WS_VSCROLL | WS_TABSTOP,
            0,
            106,
            144,
            98,
            100,
            ID_COMBO_TYPE,
        );
        populate_combo(combo_type, &["Single", "Double"]);

        make_groupbox(page, hinst, font, dpi, "Click repeat", 227, 94, 209, 84);
        let radio_repeat_times = make_radio(
            page,
            hinst,
            font,
            dpi,
            "Repeat",
            true,
            237,
            117,
            60,
            18,
            ID_RADIO_REPEAT_TIMES,
        );
        let radio_repeat_until = make_radio(
            page,
            hinst,
            font,
            dpi,
            "Repeat until stopped",
            false,
            237,
            147,
            160,
            18,
            ID_RADIO_REPEAT_UNTIL,
        );
        let edit_repeat = create_ctrl(
            page,
            hinst,
            font,
            dpi,
            "EDIT",
            "1",
            ES_RIGHT as u32 | ES_NUMBER as u32 | WS_GROUP | WS_TABSTOP,
            WS_EX_CLIENTEDGE,
            301,
            114,
            68,
            21,
            ID_EDIT_REPEAT,
        );
        let updown_repeat = create_updown(page, hinst, edit_repeat, ID_UPDOWN_REPEAT, 1, 999_999);
        make_label(page, hinst, font, dpi, "times", 374, 117, 46, 16);

        make_groupbox(page, hinst, font, dpi, "Cursor position", 8, 184, 428, 58);
        let radio_cur_pos = make_radio(
            page,
            hinst,
            font,
            dpi,
            "Current location",
            true,
            18,
            209,
            116,
            18,
            ID_RADIO_CUR_POS,
        );
        let radio_pick_pos = make_radio(page, hinst, font, dpi, "", false, 146, 209, 16, 18, ID_RADIO_PICK_POS);
        let btn_pick = create_ctrl(
            page,
            hinst,
            font,
            dpi,
            "BUTTON",
            "Pick location",
            BS_PUSHBUTTON as u32 | WS_GROUP | WS_TABSTOP,
            0,
            166,
            205,
            92,
            25,
            ID_BTN_PICK,
        );
        make_label(page, hinst, font, dpi, "X", 272, 210, 12, 16);
        let edit_x = create_ctrl(
            page,
            hinst,
            font,
            dpi,
            "EDIT",
            "0",
            ES_RIGHT as u32 | WS_TABSTOP,
            WS_EX_CLIENTEDGE,
            286,
            207,
            54,
            21,
            ID_EDIT_X,
        );
        make_label(page, hinst, font, dpi, "Y", 350, 210, 12, 16);
        let edit_y = create_ctrl(
            page,
            hinst,
            font,
            dpi,
            "EDIT",
            "0",
            ES_RIGHT as u32 | WS_TABSTOP,
            WS_EX_CLIENTEDGE,
            364,
            207,
            54,
            21,
            ID_EDIT_Y,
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
            248,
            120,
            20,
            ID_SP_CHK_ADV,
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
            247,
            24,
            21,
            ID_SP_BTN_HELP,
        );

        // --- Single Advanced section ---
        let grp_behavior =
            make_groupbox(page, hinst, font, dpi, "Click behavior && Offset", 8, 272, 428, 48);
        let chk_hold = create_ctrl(
            page,
            hinst,
            font,
            dpi,
            "BUTTON",
            "Hold-to-Click (click while hotkey held)",
            BS_AUTOCHECKBOX as u32 | WS_TABSTOP,
            0,
            18,
            290,
            224,
            18,
            ID_SP_CHK_HOLD,
        );
        let chk_offset = create_ctrl(
            page,
            hinst,
            font,
            dpi,
            "BUTTON",
            "Offset +/-",
            BS_AUTOCHECKBOX as u32 | WS_TABSTOP,
            0,
            252,
            290,
            80,
            18,
            ID_SP_CHK_OFFSET,
        );
        let edit_offset = create_ctrl(
            page,
            hinst,
            font,
            dpi,
            "EDIT",
            "5",
            ES_RIGHT as u32 | ES_NUMBER as u32 | WS_TABSTOP,
            WS_EX_CLIENTEDGE,
            336,
            288,
            46,
            21,
            ID_SP_EDIT_OFFSET,
        );
        let lbl_offset_px = make_label(page, hinst, font, dpi, "px", 388, 291, 24, 16);

        let grp_color = make_groupbox(page, hinst, font, dpi, "Pixel color trigger", 8, 324, 428, 52);
        let combo_color = create_ctrl(
            page,
            hinst,
            font,
            dpi,
            "COMBOBOX",
            "",
            CBS_DROPDOWNLIST as u32 | WS_VSCROLL | WS_TABSTOP,
            0,
            18,
            344,
            114,
            110,
            ID_SP_COMBO_COLOR,
        );
        populate_combo(
            combo_color,
            &[
                "Off",
                "Wait until color",
                "Click while match",
                "Click if different",
            ],
        );
        let lbl_cx = make_label(page, hinst, font, dpi, "X:", 138, 347, 14, 16);
        let edit_cx = create_ctrl(
            page,
            hinst,
            font,
            dpi,
            "EDIT",
            "0",
            ES_RIGHT as u32 | WS_TABSTOP,
            WS_EX_CLIENTEDGE,
            154,
            344,
            44,
            21,
            ID_SP_EDIT_CX,
        );
        let lbl_cy = make_label(page, hinst, font, dpi, "Y:", 202, 347, 14, 16);
        let edit_cy = create_ctrl(
            page,
            hinst,
            font,
            dpi,
            "EDIT",
            "0",
            ES_RIGHT as u32 | WS_TABSTOP,
            WS_EX_CLIENTEDGE,
            218,
            344,
            44,
            21,
            ID_SP_EDIT_CY,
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
            266,
            343,
            40,
            23,
            ID_SP_BTN_CPICK,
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
            310,
            344,
            62,
            21,
            ID_SP_EDIT_CRGB,
        );
        let lbl_ctol = make_label(page, hinst, font, dpi, "Tol:", 376, 347, 22, 16);
        let edit_ctol = create_ctrl(
            page,
            hinst,
            font,
            dpi,
            "EDIT",
            "10",
            ES_RIGHT as u32 | ES_NUMBER as u32 | WS_TABSTOP,
            WS_EX_CLIENTEDGE,
            400,
            344,
            28,
            21,
            ID_SP_EDIT_CTOL,
        );

        let grp_timing = make_groupbox(page, hinst, font, dpi, "Timing && Tray", 8, 380, 428, 76);
        let timing = TimingWidgets::create(
            page,
            hinst,
            font,
            dpi,
            18,
            398,
            ID_SP_CHK_TRAY,
            ID_SP_COMBO_SD,
            ID_SP_EDIT_SD1,
            ID_SP_EDIT_SD2,
            ID_SP_COMBO_TL,
            ID_SP_EDIT_TL1,
            ID_SP_EDIT_TL2,
            ID_SP_COMBO_TL_UNIT,
        );

        Self {
            radio_fixed,
            radio_random,
            edit_hours,
            edit_mins,
            edit_secs,
            edit_millis,
            edit_rand_min,
            edit_rand_max,
            combo_button,
            combo_type,
            radio_repeat_times,
            radio_repeat_until,
            edit_repeat,
            updown_repeat,
            radio_cur_pos,
            radio_pick_pos,
            btn_pick,
            edit_x,
            edit_y,
            chk_advanced,
            btn_help,
            grp_behavior,
            chk_hold,
            chk_offset,
            edit_offset,
            lbl_offset_px,
            grp_color,
            combo_color,
            lbl_cx,
            edit_cx,
            lbl_cy,
            edit_cy,
            btn_cpick,
            edit_crgb,
            lbl_ctol,
            edit_ctol,
            grp_timing,
            timing,
        }
    }

    pub fn set_advanced_visible(&self, visible: bool) {
        for h in [
            self.grp_behavior,
            self.chk_hold,
            self.chk_offset,
            self.edit_offset,
            self.lbl_offset_px,
            self.grp_color,
            self.combo_color,
            self.lbl_cx,
            self.edit_cx,
            self.lbl_cy,
            self.edit_cy,
            self.btn_cpick,
            self.edit_crgb,
            self.lbl_ctol,
            self.edit_ctol,
            self.grp_timing,
        ] {
            set_visible(h, visible);
        }
        self.timing.set_all_visible(visible);
        if visible {
            set_enabled(self.edit_offset, is_checked(self.chk_offset));
            let c_active = get_color_condition_combo(self.combo_color) != ColorCondition::Off;
            for h in [
                self.edit_cx,
                self.edit_cy,
                self.btn_cpick,
                self.edit_crgb,
                self.edit_ctol,
            ] {
                set_enabled(h, c_active);
            }
        }
    }

    pub fn register_tooltips(&self, tt: &TooltipManager) {
        let rand_tip = "Случайная пауза между Min и Max в миллисекундах.";
        for h in [self.radio_random, self.edit_rand_min, self.edit_rand_max] {
            tt.add(h, rand_tip);
        }
        tt.add(
            self.radio_cur_pos,
            "Кликать под курсором. При включённом Offset +/- стартовая точка фиксируется при запуске, чтобы курсор не уползал.",
        );
        tt.add(
            self.btn_pick,
            "Свернуть окно и выбрать координаты клика на экране.",
        );
        tt.add(
            self.chk_advanced,
            "Показать/скрыть Hold-to-Click, разброс координат, триггер по цвету, отложенный старт, лимит времени и трей.",
        );
        tt.add(self.btn_help, "Открыть краткую памятку по функциям.");
        tt.add(
            self.chk_hold,
            "Кликает только пока зажата горячая клавиша (запускается сразу, без Start delay).",
        );
        let offset_tip = "Случайный разброс координат в пределах +/-N px. С 'Current location' базовая точка фиксируется при старте.";
        for h in [self.chk_offset, self.edit_offset, self.lbl_offset_px] {
            tt.add(h, offset_tip);
        }
        let color_tip = "Условие по пикселю (X, Y): Off (выкл.), Wait until color (ждать цвет), Click while match (пока совпадает), Click if different (если отличается).";
        for h in [self.combo_color, self.edit_cx, self.edit_cy, self.edit_crgb] {
            tt.add(h, color_tip);
        }
        tt.add(self.btn_cpick, "Выбрать пиксель на экране и его цвет #RRGGBB.");
        let tol_tip = "Допустимое отклонение по каждому каналу RGB (0 = точное совпадение, 255 = любой цвет).";
        for h in [self.lbl_ctol, self.edit_ctol] {
            tt.add(h, tol_tip);
        }
        self.timing.register_tooltips(tt);
    }

    pub fn apply_config(&self, cfg: &AppConfig) {
        set_check(self.radio_fixed, cfg.interval_mode == IntervalMode::Fixed);
        set_check(self.radio_random, cfg.interval_mode == IntervalMode::Random);
        set_window_text(self.edit_hours, &cfg.hours.to_string());
        set_window_text(self.edit_mins, &cfg.mins.to_string());
        set_window_text(self.edit_secs, &cfg.secs.to_string());
        set_window_text(self.edit_millis, &cfg.millis.to_string());
        set_window_text(self.edit_rand_min, &cfg.rand_min_ms.to_string());
        set_window_text(self.edit_rand_max, &cfg.rand_max_ms.to_string());

        set_combo_button(self.combo_button, cfg.mouse_button);
        set_combo_sel(
            self.combo_type,
            match cfg.click_type {
                ClickType::Single => 0,
                ClickType::Double => 1,
            },
        );

        set_check(self.radio_repeat_times, cfg.repeat_mode == RepeatMode::Times);
        set_check(
            self.radio_repeat_until,
            cfg.repeat_mode == RepeatMode::UntilStopped,
        );
        set_window_text(self.edit_repeat, &cfg.repeat_times.max(1).to_string());
        unsafe {
            SendMessageW(
                self.updown_repeat,
                UDM_SETPOS32,
                0,
                cfg.repeat_times.max(1) as LPARAM,
            );
        }

        set_check(self.radio_cur_pos, cfg.cursor_mode == CursorMode::Current);
        set_check(self.radio_pick_pos, cfg.cursor_mode == CursorMode::Picked);
        set_window_text(self.edit_x, &cfg.x.to_string());
        set_window_text(self.edit_y, &cfg.y.to_string());

        set_check(self.chk_advanced, cfg.single_adv.expanded);
        set_check(self.chk_hold, cfg.single_adv.hold_to_click);
        set_check(self.chk_offset, cfg.single_adv.offset_enabled);
        set_window_text(self.edit_offset, &cfg.single_adv.offset_px.to_string());
        load_color_trigger_controls(
            &cfg.single_adv.color,
            self.combo_color,
            self.edit_cx,
            self.edit_cy,
            self.btn_cpick,
            self.edit_crgb,
            self.edit_ctol,
            None,
        );
        self.timing.load(
            &cfg.single_adv.start_delay,
            &cfg.single_adv.time_limit,
            cfg.minimize_to_tray,
        );
        self.set_advanced_visible(cfg.single_adv.expanded);
    }

    pub fn sync_lenient(&self, cfg: &mut AppConfig) {
        let parse_u32_or = |hwnd: HWND, fallback: u32| -> u32 {
            let s = get_window_text(hwnd);
            let t = s.trim();
            if t.is_empty() { 0 } else { t.parse().unwrap_or(fallback) }
        };
        cfg.interval_mode = if is_checked(self.radio_random) {
            IntervalMode::Random
        } else {
            IntervalMode::Fixed
        };
        cfg.hours = parse_u32_or(self.edit_hours, cfg.hours);
        cfg.mins = parse_u32_or(self.edit_mins, cfg.mins);
        cfg.secs = parse_u32_or(self.edit_secs, cfg.secs);
        cfg.millis = parse_u32_or(self.edit_millis, cfg.millis);
        if let Ok(n) = get_window_text(self.edit_rand_min).trim().parse::<u32>() {
            cfg.rand_min_ms = n.max(1);
        }
        if let Ok(n) = get_window_text(self.edit_rand_max).trim().parse::<u32>() {
            cfg.rand_max_ms = n.max(1);
        }
        cfg.mouse_button = get_combo_button(self.combo_button);
        cfg.click_type = if get_combo_sel(self.combo_type) == 1 {
            ClickType::Double
        } else {
            ClickType::Single
        };
        cfg.repeat_mode = if is_checked(self.radio_repeat_times) {
            RepeatMode::Times
        } else {
            RepeatMode::UntilStopped
        };
        if let Ok(n) = get_window_text(self.edit_repeat).trim().parse::<u32>() {
            if n > 0 {
                cfg.repeat_times = n;
            }
        }
        cfg.cursor_mode = if is_checked(self.radio_pick_pos) {
            CursorMode::Picked
        } else {
            CursorMode::Current
        };
        if let Ok(n) = get_window_text(self.edit_x).trim().parse::<i32>() {
            cfg.x = n;
        }
        if let Ok(n) = get_window_text(self.edit_y).trim().parse::<i32>() {
            cfg.y = n;
        }
        cfg.single_adv.expanded = is_checked(self.chk_advanced);
        cfg.single_adv.hold_to_click = is_checked(self.chk_hold);
        cfg.single_adv.offset_enabled = is_checked(self.chk_offset);
        if let Ok(n) = get_window_text(self.edit_offset).trim().parse::<u32>() {
            cfg.single_adv.offset_px = n;
        }
        let cond = get_color_condition_combo(self.combo_color);
        if let Ok(c) = parse_color_trigger_strict(
            cond,
            self.edit_cx,
            self.edit_cy,
            self.edit_crgb,
            self.edit_ctol,
            None,
        ) {
            cfg.single_adv.color = c;
        } else {
            cfg.single_adv.color.condition = cond;
        }
        let (sd, tl) = self.timing.read_lenient(&cfg.single_adv.time_limit);
        cfg.single_adv.start_delay = sd;
        cfg.single_adv.time_limit = tl;
        cfg.minimize_to_tray = is_checked(self.timing.chk_tray);
    }

    pub fn build_job(&self, cfg: &mut AppConfig, skip_start_delay: bool) -> Result<SingleClickJob, String> {
        let parse_u32_or_zero = |hwnd: HWND, name: &str| -> Result<u32, String> {
            let s = get_window_text(hwnd);
            let t = s.trim();
            if t.is_empty() {
                return Ok(0);
            }
            t.parse::<u32>()
                .map_err(|_| format!("Invalid {name} number."))
        };

        let interval_mode = if is_checked(self.radio_random) {
            IntervalMode::Random
        } else {
            IntervalMode::Fixed
        };
        let h = parse_u32_or_zero(self.edit_hours, "hours")?;
        let m = parse_u32_or_zero(self.edit_mins, "mins")?;
        let s = parse_u32_or_zero(self.edit_secs, "secs")?;
        let ms = parse_u32_or_zero(self.edit_millis, "milliseconds")?;
        let fixed_ms = (h as u64)
            .saturating_mul(3_600_000)
            .saturating_add((m as u64).saturating_mul(60_000))
            .saturating_add((s as u64).saturating_mul(1_000))
            .saturating_add(ms as u64)
            .max(1);

        let (rand_min_ms, rand_max_ms) = if interval_mode == IntervalMode::Random {
            let r1 = get_window_text(self.edit_rand_min)
                .trim()
                .parse::<u32>()
                .map_err(|_| "Invalid random min milliseconds.".to_string())?;
            let r2 = get_window_text(self.edit_rand_max)
                .trim()
                .parse::<u32>()
                .map_err(|_| "Invalid random max milliseconds.".to_string())?;
            (r1.max(1) as u64, r2.max(1) as u64)
        } else {
            (cfg.rand_min_ms as u64, cfg.rand_max_ms as u64)
        };

        let repeat_mode = if is_checked(self.radio_repeat_times) {
            RepeatMode::Times
        } else {
            RepeatMode::UntilStopped
        };
        let repeat_times = if repeat_mode == RepeatMode::Times {
            let n = get_window_text(self.edit_repeat)
                .trim()
                .parse::<u32>()
                .map_err(|_| "Invalid repeat count.".to_string())?;
            if n == 0 {
                return Err("Repeat count must be at least 1.".to_string());
            }
            Some(n as u64)
        } else {
            None
        };

        let cursor_mode = if is_checked(self.radio_pick_pos) {
            CursorMode::Picked
        } else {
            CursorMode::Current
        };
        let coords = if cursor_mode == CursorMode::Picked {
            let x = get_window_text(self.edit_x)
                .trim()
                .parse::<i32>()
                .map_err(|_| "Invalid X coordinate.".to_string())?;
            let y = get_window_text(self.edit_y)
                .trim()
                .parse::<i32>()
                .map_err(|_| "Invalid Y coordinate.".to_string())?;
            Some((x, y))
        } else {
            None
        };

        let adv = is_checked(self.chk_advanced);
        let offset_px = if adv && is_checked(self.chk_offset) {
            get_window_text(self.edit_offset)
                .trim()
                .parse::<u32>()
                .map_err(|_| "Invalid random offset (px).".to_string())?
        } else {
            0
        };

        let color = if adv {
            let cond = get_color_condition_combo(self.combo_color);
            parse_color_trigger_strict(
                cond,
                self.edit_cx,
                self.edit_cy,
                self.edit_crgb,
                self.edit_ctol,
                None,
            )?
        } else {
            crate::config::ColorTrigger::default()
        };

        let (start_delay, time_limit) = if adv {
            self.timing.read_strict(&cfg.single_adv.time_limit)?
        } else {
            (
                crate::config::StartDelayConfig::default(),
                crate::config::TimeLimitConfig::default(),
            )
        };

        self.sync_lenient(cfg);

        Ok(SingleClickJob {
            interval_mode,
            fixed_ms,
            rand_min_ms,
            rand_max_ms,
            button: cfg.mouse_button,
            click_type: cfg.click_type,
            repeat_times,
            coords,
            offset_px,
            color,
            start_delay,
            time_limit,
            skip_start_delay,
        })
    }
}
