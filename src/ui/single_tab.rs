use windows_sys::Win32::Foundation::{HINSTANCE, HWND, LPARAM};
use windows_sys::Win32::Graphics::Gdi::HFONT;
use windows_sys::Win32::UI::Controls::{UDM_SETBUDDY, UDM_SETPOS32};
use windows_sys::Win32::UI::WindowsAndMessaging::{
    BS_AUTOCHECKBOX, BS_PUSHBUTTON, CBS_DROPDOWNLIST, ES_NUMBER, ES_RIGHT, SendMessageW,
    WS_EX_CLIENTEDGE, WS_GROUP, WS_TABSTOP, WS_VSCROLL,
};

use crate::clicker::SingleClickJob;
use crate::config::{
    ClickType, ColorCondition, ColorTrigger, CursorMode, IntervalMode, ProfileConfig, RepeatMode,
};
use crate::ui::controls::{
    ColorControlGroup, ID_BTN_PICK, ID_COMBO_BUTTON, ID_COMBO_TYPE, ID_EDIT_HOURS, ID_EDIT_MILLIS,
    ID_EDIT_MINS, ID_EDIT_RAND_MAX, ID_EDIT_RAND_MIN, ID_EDIT_REPEAT, ID_EDIT_SECS, ID_EDIT_X,
    ID_EDIT_Y, ID_RADIO_CUR_POS, ID_RADIO_FIXED, ID_RADIO_PICK_POS, ID_RADIO_RANDOM,
    ID_RADIO_REPEAT_TIMES, ID_RADIO_REPEAT_UNTIL, ID_SP_BTN_CPICK, ID_SP_CHK_HOLD,
    ID_SP_CHK_OFFSET, ID_SP_COMBO_COLOR, ID_SP_EDIT_CRGB, ID_SP_EDIT_CTOL, ID_SP_EDIT_CX,
    ID_SP_EDIT_CY, ID_SP_EDIT_OFFSET, ID_UPDOWN_REPEAT, TimingWidgets, UiFactory,
    get_color_condition_combo,
    get_combo_button, get_combo_sel, is_checked, load_color_trigger_controls, move_ctrl,
    parse_color_trigger_strict, populate_combo, set_check, set_combo_button, set_combo_sel,
    set_enabled, set_visible,
};
#[cfg(feature = "hints")]
use crate::ui::tooltip::TooltipManager;
use crate::win_util::{get_window_text, set_window_text};

pub struct SingleControls {
    pub grp_interval: HWND,
    pub radio_fixed: HWND,
    pub radio_random: HWND,
    pub edit_hours: HWND,
    pub lbl_hours: HWND,
    pub edit_mins: HWND,
    pub lbl_mins: HWND,
    pub edit_secs: HWND,
    pub lbl_secs: HWND,
    pub edit_millis: HWND,
    pub lbl_millis: HWND,
    pub edit_rand_min: HWND,
    pub lbl_ms_and: HWND,
    pub edit_rand_max: HWND,
    pub lbl_ms: HWND,

    pub grp_options: HWND,
    pub lbl_mouse_btn: HWND,
    pub combo_button: HWND,
    pub lbl_click_type: HWND,
    pub combo_type: HWND,

    pub grp_repeat: HWND,
    pub radio_repeat_times: HWND,
    pub radio_repeat_until: HWND,
    pub edit_repeat: HWND,
    pub updown_repeat: HWND,
    pub lbl_times: HWND,

    pub grp_cursor: HWND,
    pub radio_cur_pos: HWND,
    pub radio_pick_pos: HWND,
    pub btn_pick: HWND,
    pub lbl_x: HWND,
    pub edit_x: HWND,
    pub lbl_y: HWND,
    pub edit_y: HWND,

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
}

impl SingleControls {
    pub fn build(page: HWND, hinst: HINSTANCE, font: HFONT, dpi: u32) -> Self {
        let ui = UiFactory::new(page, hinst, font, dpi);

        let grp_interval = ui.groupbox("Click interval", (8, 4, 428, 84));
        let radio_fixed = ui.radio("Fixed:", true, (18, 26, 52, 18), ID_RADIO_FIXED);
        let radio_random = ui.radio("Random between:", false, (18, 56, 118, 18), ID_RADIO_RANDOM);
        let edit_hours = ui.ctrl(
            "EDIT",
            "0",
            ES_RIGHT as u32 | ES_NUMBER as u32 | WS_GROUP | WS_TABSTOP,
            WS_EX_CLIENTEDGE,
            (72, 24, 38, 21),
            ID_EDIT_HOURS,
        );
        let lbl_hours = ui.label("hours", (113, 27, 32, 16));
        let edit_mins = ui.ctrl(
            "EDIT",
            "0",
            ES_RIGHT as u32 | ES_NUMBER as u32 | WS_TABSTOP,
            WS_EX_CLIENTEDGE,
            (148, 24, 38, 21),
            ID_EDIT_MINS,
        );
        let lbl_mins = ui.label("mins", (189, 27, 28, 16));
        let edit_secs = ui.ctrl(
            "EDIT",
            "0",
            ES_RIGHT as u32 | ES_NUMBER as u32 | WS_TABSTOP,
            WS_EX_CLIENTEDGE,
            (220, 24, 38, 21),
            ID_EDIT_SECS,
        );
        let lbl_secs = ui.label("secs", (261, 27, 26, 16));
        let edit_millis = ui.ctrl(
            "EDIT",
            "100",
            ES_RIGHT as u32 | ES_NUMBER as u32 | WS_TABSTOP,
            WS_EX_CLIENTEDGE,
            (290, 24, 54, 21),
            ID_EDIT_MILLIS,
        );
        let lbl_millis = ui.label("milliseconds", (348, 27, 74, 16));

        let edit_rand_min = ui.ctrl(
            "EDIT",
            "100",
            ES_RIGHT as u32 | ES_NUMBER as u32 | WS_TABSTOP,
            WS_EX_CLIENTEDGE,
            (140, 54, 50, 21),
            ID_EDIT_RAND_MIN,
        );
        let lbl_ms_and = ui.label("ms   and", (195, 57, 50, 16));
        let edit_rand_max = ui.ctrl(
            "EDIT",
            "200",
            ES_RIGHT as u32 | ES_NUMBER as u32 | WS_TABSTOP,
            WS_EX_CLIENTEDGE,
            (250, 54, 50, 21),
            ID_EDIT_RAND_MAX,
        );
        let lbl_ms = ui.label("ms", (305, 57, 24, 16));

        let grp_options = ui.groupbox("Click options", (8, 94, 209, 84));
        let lbl_mouse_btn = ui.label("Mouse button:", (18, 118, 84, 16));
        let combo_button = ui.ctrl(
            "COMBOBOX",
            "",
            CBS_DROPDOWNLIST as u32 | WS_VSCROLL | WS_TABSTOP,
            0,
            (106, 114, 98, 120),
            ID_COMBO_BUTTON,
        );
        populate_combo(combo_button, &["Left", "Right", "Middle"]);
        let lbl_click_type = ui.label("Click type:", (18, 148, 84, 16));
        let combo_type = ui.ctrl(
            "COMBOBOX",
            "",
            CBS_DROPDOWNLIST as u32 | WS_VSCROLL | WS_TABSTOP,
            0,
            (106, 144, 98, 100),
            ID_COMBO_TYPE,
        );
        populate_combo(combo_type, &["Single", "Double"]);

        let grp_repeat = ui.groupbox("Click repeat", (227, 94, 209, 84));
        let radio_repeat_times =
            ui.radio("Repeat", true, (237, 117, 60, 18), ID_RADIO_REPEAT_TIMES);
        let radio_repeat_until = ui.radio(
            "Repeat until stopped",
            false,
            (237, 147, 160, 18),
            ID_RADIO_REPEAT_UNTIL,
        );
        let edit_repeat = ui.ctrl(
            "EDIT",
            "1",
            ES_RIGHT as u32 | ES_NUMBER as u32 | WS_GROUP | WS_TABSTOP,
            WS_EX_CLIENTEDGE,
            (301, 114, 68, 21),
            ID_EDIT_REPEAT,
        );
        let updown_repeat = ui.updown(edit_repeat, ID_UPDOWN_REPEAT, 1, 999_999);
        let lbl_times = ui.label("times", (374, 117, 46, 16));

        let grp_cursor = ui.groupbox("Cursor position", (8, 184, 428, 58));
        let radio_cur_pos =
            ui.radio("Current location", true, (18, 209, 116, 18), ID_RADIO_CUR_POS);
        let radio_pick_pos = ui.radio("", false, (146, 209, 16, 18), ID_RADIO_PICK_POS);
        let btn_pick = ui.ctrl(
            "BUTTON",
            "Pick location",
            BS_PUSHBUTTON as u32 | WS_GROUP | WS_TABSTOP,
            0,
            (166, 205, 92, 25),
            ID_BTN_PICK,
        );
        let lbl_x = ui.label("X", (272, 210, 12, 16));
        let edit_x = ui.ctrl(
            "EDIT",
            "0",
            ES_RIGHT as u32 | WS_TABSTOP,
            WS_EX_CLIENTEDGE,
            (286, 207, 54, 21),
            ID_EDIT_X,
        );
        let lbl_y = ui.label("Y", (350, 210, 12, 16));
        let edit_y = ui.ctrl(
            "EDIT",
            "0",
            ES_RIGHT as u32 | WS_TABSTOP,
            WS_EX_CLIENTEDGE,
            (364, 207, 54, 21),
            ID_EDIT_Y,
        );

        let grp_behavior = ui.groupbox("Click behavior && Offset", (8, 272, 428, 48));
        let chk_hold = ui.ctrl(
            "BUTTON",
            "Hold-to-Click (click while hotkey held)",
            BS_AUTOCHECKBOX as u32 | WS_TABSTOP,
            0,
            (18, 290, 224, 18),
            ID_SP_CHK_HOLD,
        );
        let chk_offset = ui.ctrl(
            "BUTTON",
            "Offset +/-",
            BS_AUTOCHECKBOX as u32 | WS_TABSTOP,
            0,
            (252, 290, 80, 18),
            ID_SP_CHK_OFFSET,
        );
        let edit_offset = ui.ctrl(
            "EDIT",
            "5",
            ES_RIGHT as u32 | ES_NUMBER as u32 | WS_TABSTOP,
            WS_EX_CLIENTEDGE,
            (336, 288, 46, 21),
            ID_SP_EDIT_OFFSET,
        );
        let lbl_offset_px = ui.label("px", (388, 291, 24, 16));

        let grp_color = ui.groupbox("Pixel color trigger", (8, 324, 428, 52));
        let combo_color = ui.ctrl(
            "COMBOBOX",
            "",
            CBS_DROPDOWNLIST as u32 | WS_VSCROLL | WS_TABSTOP,
            0,
            (18, 344, 114, 110),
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
        let lbl_cx = ui.label("X:", (138, 347, 14, 16));
        let edit_cx = ui.ctrl(
            "EDIT",
            "0",
            ES_RIGHT as u32 | WS_TABSTOP,
            WS_EX_CLIENTEDGE,
            (154, 344, 44, 21),
            ID_SP_EDIT_CX,
        );
        let lbl_cy = ui.label("Y:", (202, 347, 14, 16));
        let edit_cy = ui.ctrl(
            "EDIT",
            "0",
            ES_RIGHT as u32 | WS_TABSTOP,
            WS_EX_CLIENTEDGE,
            (218, 344, 44, 21),
            ID_SP_EDIT_CY,
        );
        let btn_cpick = ui.ctrl(
            "BUTTON",
            "Pick",
            BS_PUSHBUTTON as u32 | WS_TABSTOP,
            0,
            (266, 343, 40, 23),
            ID_SP_BTN_CPICK,
        );
        let edit_crgb = ui.ctrl(
            "EDIT",
            "#FFFFFF",
            ES_RIGHT as u32 | WS_TABSTOP,
            WS_EX_CLIENTEDGE,
            (310, 344, 62, 21),
            ID_SP_EDIT_CRGB,
        );
        let lbl_ctol = ui.label("Tol:", (374, 347, 26, 16));
        let edit_ctol = ui.ctrl(
            "EDIT",
            "10",
            ES_RIGHT as u32 | ES_NUMBER as u32 | WS_TABSTOP,
            WS_EX_CLIENTEDGE,
            (402, 344, 26, 21),
            ID_SP_EDIT_CTOL,
        );

        Self {
            grp_interval,
            radio_fixed,
            radio_random,
            edit_hours,
            lbl_hours,
            edit_mins,
            lbl_mins,
            edit_secs,
            lbl_secs,
            edit_millis,
            lbl_millis,
            edit_rand_min,
            lbl_ms_and,
            edit_rand_max,
            lbl_ms,
            grp_options,
            lbl_mouse_btn,
            combo_button,
            lbl_click_type,
            combo_type,
            grp_repeat,
            radio_repeat_times,
            radio_repeat_until,
            edit_repeat,
            updown_repeat,
            lbl_times,
            grp_cursor,
            radio_cur_pos,
            radio_pick_pos,
            btn_pick,
            lbl_x,
            edit_x,
            lbl_y,
            edit_y,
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
        }
    }

    pub fn color_group(&self) -> ColorControlGroup {
        ColorControlGroup {
            combo: self.combo_color,
            edit_x: self.edit_cx,
            edit_y: self.edit_cy,
            btn_pick: self.btn_cpick,
            edit_rgb: self.edit_crgb,
            edit_tol: self.edit_ctol,
            edit_tout: None,
        }
    }

    /// Position enabled Single-Point blocks starting at `start_y` and return updated `y`.
    pub fn layout_blocks(&self, dpi: u32, start_y: i32, prof: &ProfileConfig) -> i32 {
        let mut y = start_y;
        let show_adv = prof.show_advanced();

        let show_interval = prof.blocks.interval;
        if show_interval {
            move_ctrl(self.grp_interval, dpi, 8, y, 428, 84);
            move_ctrl(self.radio_fixed, dpi, 18, y + 22, 52, 18);
            move_ctrl(self.radio_random, dpi, 18, y + 52, 118, 18);
            move_ctrl(self.edit_hours, dpi, 72, y + 20, 38, 21);
            move_ctrl(self.lbl_hours, dpi, 113, y + 23, 32, 16);
            move_ctrl(self.edit_mins, dpi, 148, y + 20, 38, 21);
            move_ctrl(self.lbl_mins, dpi, 189, y + 23, 28, 16);
            move_ctrl(self.edit_secs, dpi, 220, y + 20, 38, 21);
            move_ctrl(self.lbl_secs, dpi, 261, y + 23, 26, 16);
            move_ctrl(self.edit_millis, dpi, 290, y + 20, 54, 21);
            move_ctrl(self.lbl_millis, dpi, 348, y + 23, 74, 16);
            move_ctrl(self.edit_rand_min, dpi, 140, y + 50, 50, 21);
            move_ctrl(self.lbl_ms_and, dpi, 195, y + 53, 50, 16);
            move_ctrl(self.edit_rand_max, dpi, 250, y + 50, 50, 21);
            move_ctrl(self.lbl_ms, dpi, 305, y + 53, 24, 16);
            y += 90;
        }
        for h in [
            self.grp_interval,
            self.radio_fixed,
            self.radio_random,
            self.edit_hours,
            self.lbl_hours,
            self.edit_mins,
            self.lbl_mins,
            self.edit_secs,
            self.lbl_secs,
            self.edit_millis,
            self.lbl_millis,
            self.edit_rand_min,
            self.lbl_ms_and,
            self.edit_rand_max,
            self.lbl_ms,
        ] {
            set_visible(h, show_interval);
        }

        let show_opts = prof.blocks.options;
        let show_rep = prof.blocks.repeat;
        if show_opts {
            move_ctrl(self.grp_options, dpi, 8, y, 209, 84);
            move_ctrl(self.lbl_mouse_btn, dpi, 18, y + 24, 84, 16);
            move_ctrl(self.combo_button, dpi, 106, y + 20, 98, 120);
            move_ctrl(self.lbl_click_type, dpi, 18, y + 54, 84, 16);
            move_ctrl(self.combo_type, dpi, 106, y + 50, 98, 100);
        }
        for h in [
            self.grp_options,
            self.lbl_mouse_btn,
            self.combo_button,
            self.lbl_click_type,
            self.combo_type,
        ] {
            set_visible(h, show_opts);
        }

        if show_rep {
            let rx = if show_opts { 227 } else { 8 };
            move_ctrl(self.grp_repeat, dpi, rx, y, 209, 84);
            move_ctrl(self.radio_repeat_times, dpi, rx + 10, y + 23, 60, 18);
            move_ctrl(self.radio_repeat_until, dpi, rx + 10, y + 53, 160, 18);
            move_ctrl(self.edit_repeat, dpi, rx + 74, y + 20, 68, 21);
            unsafe {
                SendMessageW(self.updown_repeat, UDM_SETBUDDY, self.edit_repeat as usize, 0);
            }
            move_ctrl(self.lbl_times, dpi, rx + 147, y + 23, 46, 16);
        }
        for h in [
            self.grp_repeat,
            self.radio_repeat_times,
            self.radio_repeat_until,
            self.edit_repeat,
            self.updown_repeat,
            self.lbl_times,
        ] {
            set_visible(h, show_rep);
        }
        if show_opts || show_rep {
            y += 90;
        }

        let show_cursor = prof.blocks.cursor;
        if show_cursor {
            move_ctrl(self.grp_cursor, dpi, 8, y, 428, 58);
            move_ctrl(self.radio_cur_pos, dpi, 18, y + 25, 116, 18);
            move_ctrl(self.radio_pick_pos, dpi, 146, y + 25, 16, 18);
            move_ctrl(self.btn_pick, dpi, 166, y + 21, 92, 25);
            move_ctrl(self.lbl_x, dpi, 272, y + 26, 12, 16);
            move_ctrl(self.edit_x, dpi, 286, y + 23, 54, 21);
            move_ctrl(self.lbl_y, dpi, 350, y + 26, 12, 16);
            move_ctrl(self.edit_y, dpi, 364, y + 23, 54, 21);
            y += 64;
        }
        for h in [
            self.grp_cursor,
            self.radio_cur_pos,
            self.radio_pick_pos,
            self.btn_pick,
            self.lbl_x,
            self.edit_x,
            self.lbl_y,
            self.edit_y,
        ] {
            set_visible(h, show_cursor);
        }

        let show_behavior = prof.blocks.behavior && show_adv;
        if show_behavior {
            move_ctrl(self.grp_behavior, dpi, 8, y, 428, 48);
            move_ctrl(self.chk_hold, dpi, 18, y + 18, 224, 18);
            move_ctrl(self.chk_offset, dpi, 252, y + 18, 80, 18);
            move_ctrl(self.edit_offset, dpi, 336, y + 16, 46, 21);
            move_ctrl(self.lbl_offset_px, dpi, 388, y + 19, 24, 16);
            set_enabled(self.edit_offset, is_checked(self.chk_offset));
            y += 54;
        }
        for h in [
            self.grp_behavior,
            self.chk_hold,
            self.chk_offset,
            self.edit_offset,
            self.lbl_offset_px,
        ] {
            set_visible(h, show_behavior);
        }

        let show_color = prof.blocks.single_color && show_adv;
        if show_color {
            move_ctrl(self.grp_color, dpi, 8, y, 428, 52);
            move_ctrl(self.combo_color, dpi, 18, y + 20, 114, 110);
            move_ctrl(self.lbl_cx, dpi, 138, y + 23, 14, 16);
            move_ctrl(self.edit_cx, dpi, 154, y + 20, 44, 21);
            move_ctrl(self.lbl_cy, dpi, 202, y + 23, 14, 16);
            move_ctrl(self.edit_cy, dpi, 218, y + 20, 44, 21);
            move_ctrl(self.btn_cpick, dpi, 266, y + 19, 40, 23);
            move_ctrl(self.edit_crgb, dpi, 310, y + 20, 62, 21);
            move_ctrl(self.lbl_ctol, dpi, 374, y + 23, 26, 16);
            move_ctrl(self.edit_ctol, dpi, 402, y + 20, 26, 21);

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
            y += 58;
        }
        for h in [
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
        ] {
            set_visible(h, show_color);
        }

        y
    }

    #[cfg(feature = "hints")]
    pub fn register_tooltips(&self, tt: &TooltipManager) {
        let rand_tip = "Случайная пауза между Min и Max в миллисекундах.";
        for h in [self.radio_random, self.edit_rand_min, self.edit_rand_max] {
            tt.set(h, rand_tip);
        }
        tt.set(
            self.radio_cur_pos,
            "Кликать под курсором. При включённом Offset +/- стартовая точка фиксируется при запуске, чтобы курсор не уползал.",
        );
        tt.set(
            self.btn_pick,
            "Свернуть окно и выбрать координаты клика на экране.",
        );
        tt.set(
            self.chk_hold,
            "Кликает только пока зажата горячая клавиша (запускается сразу, без Start delay).",
        );
        let offset_tip = "Случайный разброс координат в пределах +/-N px. С 'Current location' базовая точка фиксируется при старте.";
        for h in [self.chk_offset, self.edit_offset, self.lbl_offset_px] {
            tt.set(h, offset_tip);
        }
        let color_tip = "Условие по пикселю (X, Y): Off (выкл.), Wait until color (ждать цвет), Click while match (пока совпадает), Click if different (если отличается).";
        for h in [self.combo_color, self.edit_cx, self.edit_cy, self.edit_crgb] {
            tt.set(h, color_tip);
        }
        tt.set(self.btn_cpick, "Выбрать пиксель на экране и его цвет #RRGGBB.");
        let tol_tip = "Допустимое отклонение по каждому каналу RGB (0 = точное совпадение, 255 = любой цвет).";
        for h in [self.lbl_ctol, self.edit_ctol] {
            tt.set(h, tol_tip);
        }
    }

    pub fn apply_profile(&self, prof: &ProfileConfig) {
        set_check(self.radio_fixed, prof.interval_mode == IntervalMode::Fixed);
        set_check(self.radio_random, prof.interval_mode == IntervalMode::Random);
        set_window_text(self.edit_hours, &prof.hours.to_string());
        set_window_text(self.edit_mins, &prof.mins.to_string());
        set_window_text(self.edit_secs, &prof.secs.to_string());
        set_window_text(self.edit_millis, &prof.millis.to_string());
        set_window_text(self.edit_rand_min, &prof.rand_min_ms.to_string());
        set_window_text(self.edit_rand_max, &prof.rand_max_ms.to_string());

        set_combo_button(self.combo_button, prof.mouse_button);
        set_combo_sel(
            self.combo_type,
            match prof.click_type {
                ClickType::Single => 0,
                ClickType::Double => 1,
            },
        );

        set_check(self.radio_repeat_times, prof.repeat_mode == RepeatMode::Times);
        set_check(
            self.radio_repeat_until,
            prof.repeat_mode == RepeatMode::UntilStopped,
        );
        set_window_text(self.edit_repeat, &prof.repeat_times.max(1).to_string());
        unsafe {
            SendMessageW(
                self.updown_repeat,
                UDM_SETPOS32,
                0,
                prof.repeat_times.max(1) as LPARAM,
            );
        }

        set_check(self.radio_cur_pos, prof.cursor_mode == CursorMode::Current);
        set_check(self.radio_pick_pos, prof.cursor_mode == CursorMode::Picked);
        set_window_text(self.edit_x, &prof.x.to_string());
        set_window_text(self.edit_y, &prof.y.to_string());

        set_check(self.chk_hold, prof.hold_to_click);
        set_check(self.chk_offset, prof.offset_enabled);
        set_window_text(self.edit_offset, &prof.offset_px.to_string());
        load_color_trigger_controls(&prof.single_color, &self.color_group());
    }

    pub fn sync_lenient(&self, prof: &mut ProfileConfig) {
        let parse_u32_or = |hwnd: HWND, fallback: u32| -> u32 {
            let s = get_window_text(hwnd);
            let t = s.trim();
            if t.is_empty() { 0 } else { t.parse().unwrap_or(fallback) }
        };
        if prof.blocks.interval {
            prof.interval_mode = if is_checked(self.radio_random) {
                IntervalMode::Random
            } else {
                IntervalMode::Fixed
            };
            prof.hours = parse_u32_or(self.edit_hours, prof.hours);
            prof.mins = parse_u32_or(self.edit_mins, prof.mins);
            prof.secs = parse_u32_or(self.edit_secs, prof.secs);
            prof.millis = parse_u32_or(self.edit_millis, prof.millis);
            if let Ok(n) = get_window_text(self.edit_rand_min).trim().parse::<u32>() {
                prof.rand_min_ms = n.max(1);
            }
            if let Ok(n) = get_window_text(self.edit_rand_max).trim().parse::<u32>() {
                prof.rand_max_ms = n.max(1);
            }
        }
        if prof.blocks.options {
            prof.mouse_button = get_combo_button(self.combo_button);
            prof.click_type = if get_combo_sel(self.combo_type) == 1 {
                ClickType::Double
            } else {
                ClickType::Single
            };
        }
        if prof.blocks.repeat {
            prof.repeat_mode = if is_checked(self.radio_repeat_times) {
                RepeatMode::Times
            } else {
                RepeatMode::UntilStopped
            };
            if let Ok(n) = get_window_text(self.edit_repeat).trim().parse::<u32>()
                && n > 0
            {
                prof.repeat_times = n;
            }
        }
        if prof.blocks.cursor {
            prof.cursor_mode = if is_checked(self.radio_pick_pos) {
                CursorMode::Picked
            } else {
                CursorMode::Current
            };
            if let Ok(n) = get_window_text(self.edit_x).trim().parse::<i32>() {
                prof.x = n;
            }
            if let Ok(n) = get_window_text(self.edit_y).trim().parse::<i32>() {
                prof.y = n;
            }
        }
        if prof.blocks.behavior && prof.show_advanced() {
            prof.hold_to_click = is_checked(self.chk_hold);
            prof.offset_enabled = is_checked(self.chk_offset);
            if let Ok(n) = get_window_text(self.edit_offset).trim().parse::<u32>() {
                prof.offset_px = n;
            }
        }
        if prof.blocks.single_color && prof.show_advanced() {
            let cond = get_color_condition_combo(self.combo_color);
            if let Ok(c) = parse_color_trigger_strict(cond, &self.color_group()) {
                prof.single_color = c;
            } else {
                prof.single_color.condition = cond;
            }
        }
    }

    pub fn build_job(
        &self,
        prof: &mut ProfileConfig,
        timing: &TimingWidgets,
        skip_start_delay: bool,
    ) -> Result<SingleClickJob, String> {
        let parse_u32_or_zero = |hwnd: HWND, label: &str| -> Result<u32, String> {
            let s = get_window_text(hwnd);
            let t = s.trim();
            if t.is_empty() {
                return Ok(0);
            }
            t.parse::<u32>()
                .map_err(|_| format!("Invalid {label} value."))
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
            (prof.rand_min_ms as u64, prof.rand_max_ms as u64)
        };

        let repeat_times = if prof.blocks.repeat && is_checked(self.radio_repeat_times) {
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

        let coords = if prof.blocks.cursor && is_checked(self.radio_pick_pos) {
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

        let adv = prof.show_advanced();
        let offset_px = if prof.blocks.behavior && adv && is_checked(self.chk_offset) {
            get_window_text(self.edit_offset)
                .trim()
                .parse::<u32>()
                .map_err(|_| "Invalid random offset (px).".to_string())?
        } else {
            0
        };

        let color = if prof.blocks.single_color && adv {
            let cond = get_color_condition_combo(self.combo_color);
            parse_color_trigger_strict(cond, &self.color_group())?
        } else {
            ColorTrigger::default()
        };

        let use_sd = prof.blocks.start_delay && adv;
        let use_tl = prof.blocks.time_limit && adv;
        let (start_delay, time_limit) =
            timing.read_strict(&prof.start_delay, &prof.time_limit, use_sd, use_tl)?;

        self.sync_lenient(prof);

        Ok(SingleClickJob {
            interval_mode,
            fixed_ms,
            rand_min_ms,
            rand_max_ms,
            button: prof.mouse_button,
            click_type: prof.click_type,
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
