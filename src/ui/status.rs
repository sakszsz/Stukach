use std::sync::atomic::Ordering;
use windows_sys::Win32::Foundation::{HWND, LPARAM};
use windows_sys::Win32::UI::Controls::SB_SETTEXTW;
use windows_sys::Win32::UI::WindowsAndMessaging::{
    HWND_NOTOPMOST, HWND_TOPMOST, SW_RESTORE, SW_SHOW, SWP_NOACTIVATE, SWP_NOMOVE, SWP_NOSIZE,
    SendMessageW, SetForegroundWindow, SetWindowPos, ShowWindow,
};

use crate::clicker::ClickerPhase;
use crate::config::AppConfig;
#[cfg(feature = "hints")]
use crate::config::{ColorCondition, PointAction, StartDelayMode, TimeLimitMode};
use crate::hotkey::{self, format_hotkey};
use crate::ui::controls::set_enabled;
use crate::ui::{AppState, Controls, active_profile};
use crate::win_util::{pick_random_index, set_window_text, show_error, to_wide};

pub(super) fn missing_block_msg(block_name: &str) -> String {
    match pick_random_index(4) {
        0 => format!("на парашу и без {block_name}?"),
        1 => format!("обоснуй за {block_name}"),
        2 => format!("не в масть тебе {block_name}"),
        _ => format!("браток, точно нет {block_name}?"),
    }
}

pub(super) fn update_hotkey_labels(c: &Controls, cfg: &AppConfig) {
    let start_label = match active_profile(cfg).and_then(|p| p.hotkey) {
        Some(hk) => format!("Start ({})", format_hotkey(hk)),
        None => "Start".to_string(),
    };
    let stop_label = match cfg.stop_hotkey {
        Some(hk) => format!("Stop ({})", format_hotkey(hk)),
        None => "Stop".to_string(),
    };
    set_window_text(c.btn_start, &start_label);
    set_window_text(c.btn_stop, &stop_label);
}

pub(super) fn update_topmost_ui(hwnd: HWND, btn_topmost: HWND, topmost: bool) {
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

pub(super) fn show_app_error(hwnd: HWND, title: &str, msg: &str) {
    hotkey::set_hotkey_enabled(false);
    show_error(hwnd, title, msg);
    hotkey::set_hotkey_enabled(true);
}

pub(super) fn set_running_ui(st: &AppState, running: bool) {
    let prof_opt = active_profile(&st.config);
    let can_start = !running && prof_opt.is_some();
    if let Some(c) = st.controls.as_ref() {
        set_enabled(c.tab_mode, !running);
        set_enabled(c.btn_start, can_start);
        set_enabled(c.btn_stop, running);
        set_enabled(c.btn_hotkey, !running);
        set_enabled(c.chk_advanced, !running);
        set_enabled(c.single.btn_pick, !running);
        set_enabled(c.single.btn_cpick, !running);
        if let Some(prof) = prof_opt
            && prof.blocks.points
        {
            c.multi.update_buttons_enabled(
                prof.points.len(),
                c.multi.selected_row(),
                running,
                prof.show_advanced(),
            );
        }
    }
}

pub(super) fn restore_from_tray(st: &mut AppState) {
    st.tray.remove(st.hwnd);
    unsafe {
        ShowWindow(st.hwnd, SW_SHOW);
        ShowWindow(st.hwnd, SW_RESTORE);
        SetForegroundWindow(st.hwnd);
    }
}

pub(super) fn format_window_title(st: &AppState) -> String {
    let base = match active_profile(&st.config) {
        Some(prof) => {
            if let Some(path) = &st.profile_path
                && let Some(name) = path.file_name()
            {
                let mark = if st.profile_dirty { "*" } else { "" };
                format!(
                    "Stukach — {} [{}]{mark}",
                    prof.name,
                    name.to_string_lossy()
                )
            } else {
                format!("Stukach — {}", prof.name)
            }
        }
        None => {
            if let Some(path) = &st.profile_path
                && let Some(name) = path.file_name()
            {
                let mark = if st.profile_dirty { "*" } else { "" };
                format!("Stukach — Settings [{}]{mark}", name.to_string_lossy())
            } else {
                "Stukach — Settings".to_string()
            }
        }
    };
    if st.clicker.is_running() {
        let rname = st
            .running_profile
            .and_then(|i| st.config.profiles.get(i))
            .map_or("Active", |p| p.name.as_str());
        format!("{base} [Running: {rname}]")
    } else {
        base
    }
}

pub(super) fn compute_status_parts(st: &AppState) -> [String; 3] {
    let running = st.clicker.is_running();
    let tel = st.clicker.telemetry();
    let clicks = tel.clicks_done.load(Ordering::Acquire);
    let cycles = tel.cycles_done.load(Ordering::Acquire);
    let phase = ClickerPhase::from_u8(tel.phase.load(Ordering::Acquire));
    let detail = tel.detail_secs.load(Ordering::Acquire);

    let p0 = if st.is_recording {
        format!("REC: {} events", hotkey::recorded_event_count())
    } else if running {
        match phase {
            ClickerPhase::Countdown => format!("Starting in {detail}s..."),
            ClickerPhase::WaitingSchedule => "Waiting schedule...".to_string(),
            ClickerPhase::PausedWorkCycle => format!("Paused ({detail}s)..."),
            ClickerPhase::WaitingColor => "Waiting color...".to_string(),
            ClickerPhase::WindowNotFound => "Window not found...".to_string(),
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

    let stats_prof = st
        .running_profile
        .and_then(|i| st.config.profiles.get(i))
        .or_else(|| active_profile(&st.config));
    let p1 = match stats_prof {
        Some(prof) if prof.blocks.points => {
            if running || clicks > 0 || cycles > 0 {
                format!("Clicks: {clicks} ({cycles} cyc)")
            } else {
                let enabled = prof.points.iter().filter(|p| p.enabled).count();
                format!("Steps: {enabled}/{}", prof.points.len())
            }
        }
        Some(_) => format!("Clicks: {clicks}"),
        None => format!("Profiles: {}", st.config.profiles.len()),
    };

    let p2 = if running {
        let rname = st
            .running_profile
            .and_then(|i| st.config.profiles.get(i))
            .map_or("Profile", |p| p.name.as_str());
        let stop_txt = hotkey::format_hotkey_opt(st.config.stop_hotkey);
        format!("{rname} | Stop: {stop_txt}")
    } else {
        match active_profile(&st.config) {
            Some(prof) => {
                let hk = hotkey::format_hotkey_opt(prof.hotkey);
                if prof.is_hold_mode_active() {
                    format!("Hold | {hk}")
                } else {
                    format!("{} | {hk}", prof.name)
                }
            }
            None => format!(
                "Stop: {}",
                hotkey::format_hotkey_opt(st.config.stop_hotkey)
            ),
        }
    };

    [p0, p1, p2]
}

pub(super) fn refresh_status_and_title(st: &mut AppState, force: bool) {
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

#[cfg(feature = "hints")]
pub(super) fn color_status_hint(cond: ColorCondition) -> &'static str {
    match cond {
        ColorCondition::Off => "Цвет пикселя: выключено.",
        ColorCondition::WaitUntilMatch => "Цвет пикселя: ждать совпадения.",
        ColorCondition::OnlyIfMatch => "Цвет пикселя: кликать пока совпадает.",
        ColorCondition::OnlyIfDifferent => "Цвет пикселя: кликать пока отличается.",
    }
}

#[cfg(feature = "hints")]
pub(super) fn sd_status_hint(mode: StartDelayMode) -> &'static str {
    match mode {
        StartDelayMode::None => "Start delay: без задержки перед стартом.",
        StartDelayMode::Fixed => "Start delay: фиксированная пауза в секундах.",
        StartDelayMode::Random => "Start delay: случайная пауза Min–Max (сек).",
    }
}

#[cfg(feature = "hints")]
pub(super) fn tl_status_hint(mode: TimeLimitMode) -> &'static str {
    match mode {
        TimeLimitMode::None => "Time limit: без ограничения времени.",
        TimeLimitMode::FixedDuration => "Time limit: авто-стоп через заданную длительность.",
        TimeLimitMode::RandomDuration => "Time limit: авто-стоп через случайную длительность.",
        TimeLimitMode::Schedule => "Time limit: запуск и остановка по расписанию ЧЧ:ММ.",
        TimeLimitMode::WorkPause => "Time limit: чередование циклов Работа / Пауза.",
    }
}

#[cfg(feature = "hints")]
pub(super) fn action_status_hint(act: PointAction) -> &'static str {
    match act {
        PointAction::Single => "Действие: одиночный клик.",
        PointAction::Double => "Действие: двойной клик.",
        PointAction::Hold => "Действие: удержание кнопки мыши (Hold мс).",
        PointAction::Drag => "Действие: перетаскивание X,Y -> X2,Y2 за Dur мс.",
        PointAction::ScrollUp => "Действие: прокрутка колеса вверх.",
        PointAction::ScrollDown => "Действие: прокрутка колеса вниз.",
        PointAction::KeyPress => "Действие: нажатие/удержание клавиши или комбинации.",
    }
}
