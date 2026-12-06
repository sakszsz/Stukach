use windows_sys::Win32::Foundation::{HINSTANCE, HWND, LPARAM};
use windows_sys::Win32::Graphics::Gdi::HFONT;
use windows_sys::Win32::UI::WindowsAndMessaging::{
    BS_PUSHBUTTON, CBS_DROPDOWNLIST, LB_ADDSTRING, LB_GETCURSEL, LB_RESETCONTENT, LB_SETCURSEL,
    LBS_NOINTEGRALHEIGHT, LBS_NOTIFY, SendMessageW, WS_BORDER, WS_EX_CLIENTEDGE, WS_TABSTOP,
    WS_VSCROLL,
};

use crate::config::{AppConfig, ProfileBlocks, ProfileConfig, SwitchBindMode};
use crate::hotkey::format_hotkey_opt;
use crate::ui::controls::{
    ID_ST_BLK_BEHAVIOR, ID_ST_BLK_CURSOR, ID_ST_BLK_CYCLES, ID_ST_BLK_INTERVAL,
    ID_ST_BLK_OPTIONS, ID_ST_BLK_POINT_COLOR, ID_ST_BLK_POINTS, ID_ST_BLK_REPEAT,
    ID_ST_BLK_SINGLE_COLOR, ID_ST_BLK_START_DELAY, ID_ST_BLK_TIME_LIMIT, ID_ST_BLK_TRAY,
    ID_ST_BLK_WINDOW, ID_ST_BTN_DEL, ID_ST_BTN_DOWN, ID_ST_BTN_GUIDE, ID_ST_BTN_LOAD_ALL,
    ID_ST_BTN_LOAD_ONE, ID_ST_BTN_NEW, ID_ST_BTN_PROF_BIND, ID_ST_BTN_PROF_BIND_CLR,
    ID_ST_BTN_RENAME, ID_ST_BTN_SAVE_ALL, ID_ST_BTN_SAVE_ONE, ID_ST_BTN_STOP_BIND,
    ID_ST_BTN_STOP_BIND_CLR, ID_ST_BTN_UP, ID_ST_COMBO_SWITCH, ID_ST_EDIT_NAME, ID_ST_LIST,
    SuppressEditGuard, UiFactory, is_checked, move_ctrl, populate_combo, set_check, set_combo_sel,
    set_enabled,
};
#[cfg(feature = "hints")]
use crate::ui::tooltip::TooltipManager;
use crate::win_util::{set_window_text, to_wide};

pub struct SettingsControls {
    pub grp_profiles: HWND,
    pub list_profiles: HWND,
    pub btn_new: HWND,
    pub btn_rename: HWND,
    pub btn_del: HWND,
    pub btn_up: HWND,
    pub btn_down: HWND,
    pub lbl_name: HWND,
    pub edit_name: HWND,

    pub grp_files: HWND,
    pub btn_save_one: HWND,
    pub btn_load_one: HWND,
    pub btn_save_all: HWND,
    pub btn_load_all: HWND,
    pub lbl_files_note: HWND,
    pub btn_guide: HWND,

    pub grp_hotkeys: HWND,
    pub lbl_prof_bind: HWND,
    pub btn_prof_bind: HWND,
    pub btn_prof_bind_clr: HWND,
    pub lbl_stop_bind: HWND,
    pub btn_stop_bind: HWND,
    pub btn_stop_bind_clr: HWND,
    pub lbl_switch: HWND,
    pub combo_switch: HWND,

    pub grp_cat_single: HWND,
    pub chk_interval: HWND,
    pub chk_options: HWND,
    pub chk_repeat: HWND,
    pub chk_cursor: HWND,
    pub chk_behavior: HWND,
    pub chk_single_color: HWND,

    pub grp_cat_multi: HWND,
    pub chk_points: HWND,
    pub chk_point_color: HWND,
    pub chk_window: HWND,
    pub chk_cycles: HWND,

    pub grp_cat_univ: HWND,
    pub chk_start_delay: HWND,
    pub chk_time_limit: HWND,
    pub chk_tray: HWND,
}

impl SettingsControls {
    pub fn build(page: HWND, hinst: HINSTANCE, font: HFONT, dpi: u32) -> Self {
        let ui = UiFactory::new(page, hinst, font, dpi);

        let grp_profiles = ui.groupbox("Profiles", (8, 6, 254, 202));
        let list_profiles = ui.ctrl(
            "LISTBOX",
            "",
            LBS_NOTIFY as u32 | LBS_NOINTEGRALHEIGHT as u32 | WS_VSCROLL | WS_BORDER | WS_TABSTOP,
            0,
            (16, 24, 156, 144),
            ID_ST_LIST,
        );
        let btn_new = ui.ctrl(
            "BUTTON",
            "New",
            BS_PUSHBUTTON as u32 | WS_TABSTOP,
            0,
            (178, 24, 76, 22),
            ID_ST_BTN_NEW,
        );
        let btn_rename = ui.ctrl(
            "BUTTON",
            "Rename",
            BS_PUSHBUTTON as u32 | WS_TABSTOP,
            0,
            (178, 50, 76, 22),
            ID_ST_BTN_RENAME,
        );
        let btn_del = ui.ctrl(
            "BUTTON",
            "Delete",
            BS_PUSHBUTTON as u32 | WS_TABSTOP,
            0,
            (178, 76, 76, 22),
            ID_ST_BTN_DEL,
        );
        let btn_up = ui.ctrl(
            "BUTTON",
            "Up",
            BS_PUSHBUTTON as u32 | WS_TABSTOP,
            0,
            (178, 102, 36, 22),
            ID_ST_BTN_UP,
        );
        let btn_down = ui.ctrl(
            "BUTTON",
            "Down",
            BS_PUSHBUTTON as u32 | WS_TABSTOP,
            0,
            (218, 102, 36, 22),
            ID_ST_BTN_DOWN,
        );
        let lbl_name = ui.label("Name:", (16, 177, 40, 16));
        let edit_name = ui.ctrl(
            "EDIT",
            "",
            WS_TABSTOP,
            WS_EX_CLIENTEDGE,
            (58, 174, 196, 21),
            ID_ST_EDIT_NAME,
        );

        let grp_files = ui.groupbox("Profile Files && Guide", (270, 6, 250, 202));
        let btn_save_one = ui.ctrl(
            "BUTTON",
            "Save Profile...",
            BS_PUSHBUTTON as u32 | WS_TABSTOP,
            0,
            (282, 26, 110, 26),
            ID_ST_BTN_SAVE_ONE,
        );
        let btn_load_one = ui.ctrl(
            "BUTTON",
            "Load Profile...",
            BS_PUSHBUTTON as u32 | WS_TABSTOP,
            0,
            (398, 26, 110, 26),
            ID_ST_BTN_LOAD_ONE,
        );
        let btn_save_all = ui.ctrl(
            "BUTTON",
            "Save All...",
            BS_PUSHBUTTON as u32 | WS_TABSTOP,
            0,
            (282, 60, 110, 26),
            ID_ST_BTN_SAVE_ALL,
        );
        let btn_load_all = ui.ctrl(
            "BUTTON",
            "Load All...",
            BS_PUSHBUTTON as u32 | WS_TABSTOP,
            0,
            (398, 60, 110, 26),
            ID_ST_BTN_LOAD_ALL,
        );
        let lbl_files_note = ui.label(
            "Save/Load Profile: 1 profile per .ini.\nSave/Load All: all profiles + Guide (?) text.",
            (282, 96, 226, 42),
        );
        let btn_guide = ui.ctrl(
            "BUTTON",
            "Guide (?)",
            BS_PUSHBUTTON as u32 | WS_TABSTOP,
            0,
            (282, 156, 226, 32),
            ID_ST_BTN_GUIDE,
        );

        let grp_hotkeys = ui.groupbox("Hotkeys && Profile Switching", (8, 214, 512, 70));
        let lbl_prof_bind = ui.label("Profile bind:", (18, 236, 70, 16));
        let btn_prof_bind = ui.ctrl(
            "BUTTON",
            "None",
            BS_PUSHBUTTON as u32 | WS_TABSTOP,
            0,
            (90, 232, 114, 22),
            ID_ST_BTN_PROF_BIND,
        );
        let btn_prof_bind_clr = ui.ctrl(
            "BUTTON",
            "Clear",
            BS_PUSHBUTTON as u32 | WS_TABSTOP,
            0,
            (208, 232, 46, 22),
            ID_ST_BTN_PROF_BIND_CLR,
        );
        let lbl_stop_bind = ui.label("Global Stop:", (266, 236, 70, 16));
        let btn_stop_bind = ui.ctrl(
            "BUTTON",
            "F7",
            BS_PUSHBUTTON as u32 | WS_TABSTOP,
            0,
            (338, 232, 114, 22),
            ID_ST_BTN_STOP_BIND,
        );
        let btn_stop_bind_clr = ui.ctrl(
            "BUTTON",
            "Clear",
            BS_PUSHBUTTON as u32 | WS_TABSTOP,
            0,
            (456, 232, 54, 22),
            ID_ST_BTN_STOP_BIND_CLR,
        );
        let lbl_switch = ui.label("Switch mode:", (18, 262, 76, 16));
        let combo_switch = ui.ctrl(
            "COMBOBOX",
            "",
            CBS_DROPDOWNLIST as u32 | WS_VSCROLL | WS_TABSTOP,
            0,
            (96, 258, 414, 90),
            ID_ST_COMBO_SWITCH,
        );
        populate_combo(
            combo_switch,
            &[
                "Direct switch: pressing another profile bind stops current & starts new",
                "Stop first: must stop running profile (Global Stop or its bind) first",
            ],
        );

        let grp_cat_single = ui.groupbox("Single Point", (8, 290, 176, 186));
        let chk_interval = ui.checkbox("Click interval", (18, 312, 154, 18), ID_ST_BLK_INTERVAL);
        let chk_options = ui.checkbox("Click options", (18, 336, 154, 18), ID_ST_BLK_OPTIONS);
        let chk_repeat = ui.checkbox("Click repeat", (18, 360, 154, 18), ID_ST_BLK_REPEAT);
        let chk_cursor = ui.checkbox("Cursor position", (18, 384, 154, 18), ID_ST_BLK_CURSOR);
        let chk_behavior =
            ui.checkbox("Click behavior && Offset", (18, 408, 158, 18), ID_ST_BLK_BEHAVIOR);
        let chk_single_color =
            ui.checkbox("Pixel color trigger", (18, 432, 154, 18), ID_ST_BLK_SINGLE_COLOR);

        let grp_cat_multi = ui.groupbox("Multi-Point", (192, 290, 176, 186));
        let chk_points = ui.checkbox("Points list && actions", (202, 312, 158, 18), ID_ST_BLK_POINTS);
        let chk_point_color =
            ui.checkbox("Per-point pixel trigger", (202, 336, 158, 18), ID_ST_BLK_POINT_COLOR);
        let chk_window = ui.checkbox("Window binding", (202, 360, 154, 18), ID_ST_BLK_WINDOW);
        let chk_cycles = ui.checkbox("Cycle repeat", (202, 384, 154, 18), ID_ST_BLK_CYCLES);

        let grp_cat_univ = ui.groupbox("Universal", (376, 290, 144, 186));
        let chk_start_delay = ui.checkbox("Start delay", (386, 312, 126, 18), ID_ST_BLK_START_DELAY);
        let chk_time_limit = ui.checkbox("Time limit", (386, 336, 126, 18), ID_ST_BLK_TIME_LIMIT);
        let chk_tray = ui.checkbox("Minimize to tray", (386, 360, 126, 18), ID_ST_BLK_TRAY);

        Self {
            grp_profiles,
            list_profiles,
            btn_new,
            btn_rename,
            btn_del,
            btn_up,
            btn_down,
            lbl_name,
            edit_name,
            grp_files,
            btn_save_one,
            btn_load_one,
            btn_save_all,
            btn_load_all,
            lbl_files_note,
            btn_guide,
            grp_hotkeys,
            lbl_prof_bind,
            btn_prof_bind,
            btn_prof_bind_clr,
            lbl_stop_bind,
            btn_stop_bind,
            btn_stop_bind_clr,
            lbl_switch,
            combo_switch,
            grp_cat_single,
            chk_interval,
            chk_options,
            chk_repeat,
            chk_cursor,
            chk_behavior,
            chk_single_color,
            grp_cat_multi,
            chk_points,
            chk_point_color,
            chk_window,
            chk_cycles,
            grp_cat_univ,
            chk_start_delay,
            chk_time_limit,
            chk_tray,
        }
    }

    pub fn layout(&self, dpi: u32) {
        move_ctrl(self.grp_profiles, dpi, 8, 6, 254, 202);
        move_ctrl(self.list_profiles, dpi, 16, 24, 156, 144);
        move_ctrl(self.btn_new, dpi, 178, 24, 76, 22);
        move_ctrl(self.btn_rename, dpi, 178, 50, 76, 22);
        move_ctrl(self.btn_del, dpi, 178, 76, 76, 22);
        move_ctrl(self.btn_up, dpi, 178, 102, 36, 22);
        move_ctrl(self.btn_down, dpi, 218, 102, 36, 22);
        move_ctrl(self.lbl_name, dpi, 16, 177, 40, 16);
        move_ctrl(self.edit_name, dpi, 58, 174, 196, 21);

        move_ctrl(self.grp_files, dpi, 270, 6, 250, 202);
        move_ctrl(self.btn_save_one, dpi, 282, 26, 110, 26);
        move_ctrl(self.btn_load_one, dpi, 398, 26, 110, 26);
        move_ctrl(self.btn_save_all, dpi, 282, 60, 110, 26);
        move_ctrl(self.btn_load_all, dpi, 398, 60, 110, 26);
        move_ctrl(self.lbl_files_note, dpi, 282, 96, 226, 42);
        move_ctrl(self.btn_guide, dpi, 282, 156, 226, 32);

        move_ctrl(self.grp_hotkeys, dpi, 8, 214, 512, 70);
        move_ctrl(self.lbl_prof_bind, dpi, 18, 236, 70, 16);
        move_ctrl(self.btn_prof_bind, dpi, 90, 232, 114, 22);
        move_ctrl(self.btn_prof_bind_clr, dpi, 208, 232, 46, 22);
        move_ctrl(self.lbl_stop_bind, dpi, 266, 236, 70, 16);
        move_ctrl(self.btn_stop_bind, dpi, 338, 232, 114, 22);
        move_ctrl(self.btn_stop_bind_clr, dpi, 456, 232, 54, 22);
        move_ctrl(self.lbl_switch, dpi, 18, 262, 76, 16);
        move_ctrl(self.combo_switch, dpi, 96, 258, 414, 90);

        move_ctrl(self.grp_cat_single, dpi, 8, 290, 176, 186);
        move_ctrl(self.chk_interval, dpi, 18, 312, 154, 18);
        move_ctrl(self.chk_options, dpi, 18, 336, 154, 18);
        move_ctrl(self.chk_repeat, dpi, 18, 360, 154, 18);
        move_ctrl(self.chk_cursor, dpi, 18, 384, 154, 18);
        move_ctrl(self.chk_behavior, dpi, 18, 408, 158, 18);
        move_ctrl(self.chk_single_color, dpi, 18, 432, 154, 18);

        move_ctrl(self.grp_cat_multi, dpi, 192, 290, 176, 186);
        move_ctrl(self.chk_points, dpi, 202, 312, 158, 18);
        move_ctrl(self.chk_point_color, dpi, 202, 336, 158, 18);
        move_ctrl(self.chk_window, dpi, 202, 360, 154, 18);
        move_ctrl(self.chk_cycles, dpi, 202, 384, 154, 18);

        move_ctrl(self.grp_cat_univ, dpi, 376, 290, 144, 186);
        move_ctrl(self.chk_start_delay, dpi, 386, 312, 126, 18);
        move_ctrl(self.chk_time_limit, dpi, 386, 336, 126, 18);
        move_ctrl(self.chk_tray, dpi, 386, 360, 126, 18);
    }

    pub fn refresh_from_config(&self, cfg: &AppConfig, select_idx: Option<usize>) {
        let profiles = &cfg.profiles;
        unsafe {
            SendMessageW(self.list_profiles, LB_RESETCONTENT, 0, 0);
            for p in profiles {
                let row_text = match p.hotkey {
                    Some(hk) => format!("{}  [{}]", p.name, format_hotkey_opt(Some(hk))),
                    None => p.name.clone(),
                };
                let w = to_wide(&row_text);
                SendMessageW(self.list_profiles, LB_ADDSTRING, 0, w.as_ptr() as LPARAM);
            }
            if !profiles.is_empty() {
                let idx = select_idx.unwrap_or(0).min(profiles.len() - 1);
                SendMessageW(self.list_profiles, LB_SETCURSEL, idx, 0);
                self.load_profile_selection(&profiles[idx]);
                self.update_buttons(profiles.len(), Some(idx));
            } else {
                set_window_text(self.edit_name, "");
                set_window_text(self.btn_prof_bind, "None");
                self.set_blocks_checked(&ProfileBlocks::none(), false);
                self.update_buttons(0, None);
            }
        }
        set_window_text(self.btn_stop_bind, &format_hotkey_opt(cfg.stop_hotkey));
        set_combo_sel(
            self.combo_switch,
            match cfg.switch_mode {
                SwitchBindMode::DirectSwitch => 0,
                SwitchBindMode::RequireStopFirst => 1,
            },
        );
    }

    pub fn selected_profile(&self) -> Option<usize> {
        let idx = unsafe { SendMessageW(self.list_profiles, LB_GETCURSEL, 0, 0) };
        if idx >= 0 { Some(idx as usize) } else { None }
    }

    pub fn load_profile_selection(&self, prof: &ProfileConfig) {
        set_window_text(self.edit_name, &prof.name);
        set_window_text(self.btn_prof_bind, &format_hotkey_opt(prof.hotkey));
        let mut blocks = prof.blocks;
        blocks.normalize();
        self.set_blocks_checked(&blocks, true);
    }

    fn set_blocks_checked(&self, b: &ProfileBlocks, enabled: bool) {
        for (hwnd, val) in [
            (self.chk_interval, b.interval),
            (self.chk_options, b.options),
            (self.chk_repeat, b.repeat),
            (self.chk_cursor, b.cursor),
            (self.chk_behavior, b.behavior),
            (self.chk_single_color, b.single_color),
            (self.chk_points, b.points),
            (self.chk_point_color, b.point_color),
            (self.chk_window, b.window_binding),
            (self.chk_cycles, b.cycles),
            (self.chk_start_delay, b.start_delay),
            (self.chk_time_limit, b.time_limit),
            (self.chk_tray, b.tray),
        ] {
            set_check(hwnd, val);
            set_enabled(hwnd, enabled);
        }
    }

    pub fn is_single_blk_id(id: i32) -> bool {
        matches!(
            id,
            ID_ST_BLK_INTERVAL
                | ID_ST_BLK_OPTIONS
                | ID_ST_BLK_REPEAT
                | ID_ST_BLK_CURSOR
                | ID_ST_BLK_BEHAVIOR
                | ID_ST_BLK_SINGLE_COLOR
        )
    }

    pub fn is_multi_blk_id(id: i32) -> bool {
        matches!(
            id,
            ID_ST_BLK_POINTS | ID_ST_BLK_POINT_COLOR | ID_ST_BLK_WINDOW | ID_ST_BLK_CYCLES
        )
    }

    /// Read block checkboxes while enforcing mutual exclusion between Single Point and Multi-Point groups.
    pub fn read_blocks_for_click(&self, clicked_id: i32) -> (ProfileBlocks, bool) {
        let mut b = self.read_blocks();
        let mut cleared_opposite = false;

        let clicked_on = match clicked_id {
            ID_ST_BLK_INTERVAL => b.interval,
            ID_ST_BLK_OPTIONS => b.options,
            ID_ST_BLK_REPEAT => b.repeat,
            ID_ST_BLK_CURSOR => b.cursor,
            ID_ST_BLK_BEHAVIOR => b.behavior,
            ID_ST_BLK_SINGLE_COLOR => b.single_color,
            ID_ST_BLK_POINTS => b.points,
            ID_ST_BLK_POINT_COLOR => b.point_color,
            ID_ST_BLK_WINDOW => b.window_binding,
            ID_ST_BLK_CYCLES => b.cycles,
            _ => false,
        };

        if clicked_on && Self::is_single_blk_id(clicked_id) && b.has_any_multi() {
            b.clear_multi();
            let _guard = SuppressEditGuard::enter();
            for hwnd in [
                self.chk_points,
                self.chk_point_color,
                self.chk_window,
                self.chk_cycles,
            ] {
                set_check(hwnd, false);
            }
            cleared_opposite = true;
        } else if clicked_on && Self::is_multi_blk_id(clicked_id) && b.has_any_single() {
            b.clear_single();
            let _guard = SuppressEditGuard::enter();
            for hwnd in [
                self.chk_interval,
                self.chk_options,
                self.chk_repeat,
                self.chk_cursor,
                self.chk_behavior,
                self.chk_single_color,
            ] {
                set_check(hwnd, false);
            }
            cleared_opposite = true;
        } else {
            b.normalize();
        }
        (b, cleared_opposite)
    }

    fn read_blocks(&self) -> ProfileBlocks {
        ProfileBlocks {
            interval: is_checked(self.chk_interval),
            options: is_checked(self.chk_options),
            repeat: is_checked(self.chk_repeat),
            cursor: is_checked(self.chk_cursor),
            behavior: is_checked(self.chk_behavior),
            single_color: is_checked(self.chk_single_color),
            points: is_checked(self.chk_points),
            point_color: is_checked(self.chk_point_color),
            window_binding: is_checked(self.chk_window),
            cycles: is_checked(self.chk_cycles),
            start_delay: is_checked(self.chk_start_delay),
            time_limit: is_checked(self.chk_time_limit),
            tray: is_checked(self.chk_tray),
        }
    }

    pub fn update_buttons(&self, len: usize, sel: Option<usize>) {
        let has_sel = sel.is_some();
        let can_up = sel.is_some_and(|i| i > 0);
        let can_down = sel.is_some_and(|i| i + 1 < len);
        set_enabled(self.btn_rename, has_sel);
        set_enabled(self.btn_del, has_sel);
        set_enabled(self.btn_up, can_up);
        set_enabled(self.btn_down, can_down);
        set_enabled(self.btn_prof_bind, has_sel);
        set_enabled(self.btn_prof_bind_clr, has_sel);
        set_enabled(self.btn_save_one, has_sel);
        set_enabled(self.btn_save_all, len > 0);
    }

    #[cfg(feature = "hints")]
    pub fn register_tooltips(&self, tt: &TooltipManager) {
        tt.set(
            self.btn_new,
            "Создать новый пользовательский профиль с именем из поля Name (без галочки Advanced).",
        );
        tt.set(self.btn_rename, "Переименовать выбранный профиль и его вкладку.");
        tt.set(self.btn_del, "Удалить выбранный профиль из текущего списка вкладок.");
        tt.set(self.btn_up, "Переместить вкладку профиля левее/выше.");
        tt.set(self.btn_down, "Переместить вкладку профиля правее/ниже.");
        tt.set(
            self.btn_prof_bind,
            "Назначить горячую клавишу или кнопку мыши для выбранного профиля (срабатывает из любой вкладки).",
        );
        tt.set(self.btn_prof_bind_clr, "Убрать горячую клавишу у выбранного профиля.");
        tt.set(
            self.btn_stop_bind,
            "Назначить единую клавишу/кнопку мыши Global Stop для мгновенной остановки любого профиля.",
        );
        tt.set(self.btn_stop_bind_clr, "Очистить единый бинд Global Stop.");
        tt.set(
            self.combo_switch,
            "Вариант переключения биндами: 1) сразу переключать на другой профиль; 2) сначала остановить активный (Global Stop или его бинд).",
        );
        tt.set(
            self.btn_save_one,
            "Сохранить только выбранный профиль (1 профиль в 1 файл .ini, без текста Guide).",
        );
        tt.set(
            self.btn_load_one,
            "Загрузить 1 профиль (или набор) из .ini файла и добавить в текущие вкладки.",
        );
        tt.set(
            self.btn_save_all,
            "Сохранить все загруженные профили и отредактированный текст Guide (?) в один .ini файл.",
        );
        tt.set(
            self.btn_load_all,
            "Загрузить все профили (и текст Guide, если он есть в файле) с заменой текущего списка.",
        );
        tt.set(
            self.btn_guide,
            "Открыть редактируемое руководство (EN + RU). Правки сохраняются только через Save All...",
        );
        tt.set(self.chk_interval, "Блок выбора интервала между кликами (обязателен для одиночного запуска).");
        tt.set(self.chk_options, "Блок выбора кнопки мыши и типа клика (обязателен для одиночного запуска).");
        tt.set(self.chk_repeat, "Блок количества повторений (или бесконечно).");
        tt.set(self.chk_cursor, "Блок координат клика (под курсором или выбранная точка).");
        tt.set(self.chk_behavior, "Блок Hold-to-Click и разброса координат Offset +/-.");
        tt.set(self.chk_single_color, "Блок триггера по цвету пикселя для одиночного клика.");
        tt.set(self.chk_points, "Блок списка шагов, записи макроса и редактирования действий (обязателен для Multi-Point).");
        tt.set(self.chk_point_color, "Блок индивидуального цветового триггера для каждого шага.");
        tt.set(self.chk_window, "Блок привязки координат шагов к окну (Pick Win).");
        tt.set(self.chk_cycles, "Блок количества повторов цикла Multi-Point.");
        tt.set(self.chk_start_delay, "Универсальный блок отложенного старта (сек).");
        tt.set(self.chk_time_limit, "Универсальный блок авто-стопа, расписания и циклов Работа/Пауза.");
        tt.set(self.chk_tray, "Универсальный блок сворачивания окна в системный трей.");
    }
}
