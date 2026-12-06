use std::cell::RefCell;
use windows_sys::Win32::Foundation::HWND;

use crate::config::{AppConfig, Hotkey, ProfileConfig, SwitchBindMode};
use crate::hotkey;
use crate::ui::controls::SuppressEditGuard;
use crate::ui::status::{refresh_status_and_title, show_app_error, update_hotkey_labels};
use crate::ui::{
    AppState, active_profile_idx, start_profile_clicking, stop_clicking, sync_tab_strip,
};
use crate::win_util::get_window_text;

fn next_default_profile_name(profiles: &[ProfileConfig]) -> String {
    let mut n = 1usize;
    loop {
        let candidate = format!("Profile {n}");
        if !profiles.iter().any(|p| p.name.eq_ignore_ascii_case(&candidate)) {
            return candidate;
        }
        n += 1;
    }
}

pub(super) fn check_profile_bind_conflict(
    cfg: &AppConfig,
    target_idx: usize,
    hk: Hotkey,
) -> Option<String> {
    if cfg.stop_hotkey == Some(hk) {
        return Some("That hotkey is already assigned to Global Stop.".to_string());
    }
    for (i, p) in cfg.profiles.iter().enumerate() {
        if i != target_idx && p.hotkey == Some(hk) {
            return Some(format!(
                "That hotkey is already assigned to profile '{}'.",
                p.name
            ));
        }
    }
    None
}

pub(super) fn check_stop_bind_conflict(cfg: &AppConfig, hk: Hotkey) -> Option<String> {
    if let Some(p) = cfg.profiles.iter().find(|p| p.hotkey == Some(hk)) {
        return Some(format!(
            "Global Stop hotkey conflicts with profile '{}'.",
            p.name
        ));
    }
    None
}

pub(super) fn collect_other_profile_hotkeys(
    cfg: &AppConfig,
    exclude_idx: Option<usize>,
) -> Vec<(String, Hotkey)> {
    cfg.profiles
        .iter()
        .enumerate()
        .filter_map(|(i, p)| {
            if Some(i) == exclude_idx {
                None
            } else {
                p.hotkey.map(|hk| (p.name.clone(), hk))
            }
        })
        .collect()
}

pub(super) fn refresh_after_config_change(st: &mut AppState) {
    hotkey::sync_binds(&st.config);
    let sel = st.settings_selected;
    if let Some(c) = st.controls.as_ref() {
        c.settings.refresh_from_config(&st.config, sel);
        sync_tab_strip(c.tab_mode, &st.config.profiles, st.config.active_tab);
        update_hotkey_labels(c, &st.config);
    }
    st.config.save_if_exists();
    refresh_status_and_title(st, false);
}

pub(super) fn handle_settings_new(st: &mut AppState) {
    if st.clicker.is_running() {
        return;
    }
    let _guard = SuppressEditGuard::enter();
    let raw_name = st
        .controls
        .as_ref()
        .map_or_else(String::new, |c| get_window_text(c.settings.edit_name));
    let trimmed = raw_name.trim();
    let selected_same = st
        .settings_selected
        .and_then(|i| st.config.profiles.get(i))
        .is_some_and(|p| p.name == trimmed);
    let name = if trimmed.is_empty() || selected_same {
        next_default_profile_name(&st.config.profiles)
    } else {
        trimmed.to_string()
    };

    st.config.profiles.push(ProfileConfig::new_custom(name.clone()));
    let new_idx = st.config.profiles.len() - 1;
    st.settings_selected = Some(new_idx);
    st.config.active_tab = st.config.profiles.len();
    st.profile_dirty = true;
    st.status_hint = Some(format!("Created profile '{name}'."));
    refresh_after_config_change(st);
}

pub(super) fn handle_settings_rename(st: &mut AppState, hwnd: HWND) {
    if st.clicker.is_running() {
        return;
    }
    let Some(idx) = st.controls.as_ref().and_then(|c| c.settings.selected_profile()) else {
        return;
    };
    if idx >= st.config.profiles.len() {
        return;
    }
    let new_name = st
        .controls
        .as_ref()
        .map_or_else(String::new, |c| get_window_text(c.settings.edit_name));
    let trimmed = new_name.trim();
    if trimmed.is_empty() {
        show_app_error(hwnd, "Rename Profile", "Profile name cannot be empty.");
        return;
    }

    let _guard = SuppressEditGuard::enter();
    st.config.profiles[idx].name = trimmed.to_string();
    st.settings_selected = Some(idx);
    st.profile_dirty = true;
    st.status_hint = Some(format!("Renamed profile to '{trimmed}'."));
    refresh_after_config_change(st);
}

pub(super) fn handle_settings_delete(st: &mut AppState) {
    if st.clicker.is_running() {
        return;
    }
    let Some(idx) = st.controls.as_ref().and_then(|c| c.settings.selected_profile()) else {
        return;
    };
    if idx >= st.config.profiles.len() {
        return;
    }
    let _guard = SuppressEditGuard::enter();
    let removed = st.config.profiles.remove(idx).name;
    st.config.active_tab = st.config.profiles.len();
    let next_sel = if st.config.profiles.is_empty() {
        None
    } else {
        Some(idx.min(st.config.profiles.len() - 1))
    };
    st.settings_selected = next_sel;
    st.profile_dirty = true;
    st.status_hint = Some(format!("Deleted profile '{removed}'."));
    refresh_after_config_change(st);
}

pub(super) fn handle_settings_move(st: &mut AppState, delta: isize) {
    if st.clicker.is_running() {
        return;
    }
    let Some(idx) = st.controls.as_ref().and_then(|c| c.settings.selected_profile()) else {
        return;
    };
    let target = idx as isize + delta;
    if target < 0 || target as usize >= st.config.profiles.len() {
        return;
    }
    let _guard = SuppressEditGuard::enter();
    let new_idx = target as usize;
    st.config.profiles.swap(idx, new_idx);
    st.settings_selected = Some(new_idx);
    st.config.active_tab = st.config.profiles.len();
    st.profile_dirty = true;
    refresh_after_config_change(st);
}

fn switch_or_start_profile(
    st: &mut AppState,
    target_idx: usize,
    skip_start_delay: bool,
) -> Result<(), String> {
    if !st.clicker.is_running() {
        return start_profile_clicking(st, target_idx, skip_start_delay);
    }
    match st.config.switch_mode {
        SwitchBindMode::DirectSwitch => {
            stop_clicking(st);
            start_profile_clicking(st, target_idx, skip_start_delay)
        }
        SwitchBindMode::RequireStopFirst => {
            let running_name = st
                .running_profile
                .and_then(|i| st.config.profiles.get(i))
                .map_or("active profile", |p| p.name.as_str())
                .to_string();
            st.status_hint = Some(format!("Stop '{running_name}' first before switching."));
            refresh_status_and_title(st, false);
            Ok(())
        }
    }
}

pub(super) fn handle_profile_bind_trigger(
    state: &RefCell<AppState>,
    hwnd: HWND,
    target_idx: usize,
) {
    let res = {
        let mut st = state.borrow_mut();
        if st.picker.is_active() || st.is_recording || target_idx >= st.config.profiles.len() {
            Ok(())
        } else if st.clicker.is_running() && st.running_profile == Some(target_idx) {
            stop_clicking(&mut st);
            Ok(())
        } else {
            switch_or_start_profile(&mut st, target_idx, false)
        }
    };
    if let Err(err) = res {
        show_app_error(hwnd, "Invalid Input", &err);
    }
}

pub(super) fn handle_profile_hold_start(
    state: &RefCell<AppState>,
    hwnd: HWND,
    target_idx: usize,
) {
    let res = {
        let mut st = state.borrow_mut();
        if st.picker.is_active()
            || st.is_recording
            || !st
                .config
                .profiles
                .get(target_idx)
                .is_some_and(|p| p.is_hold_mode_active())
            || (st.clicker.is_running() && st.running_profile == Some(target_idx))
        {
            Ok(())
        } else {
            switch_or_start_profile(&mut st, target_idx, true)
        }
    };
    if let Err(err) = res {
        show_app_error(hwnd, "Invalid Input", &err);
    }
}

pub(super) fn toggle_active_clicking_with_dialog(state: &RefCell<AppState>, hwnd: HWND) {
    let res = {
        let mut st = state.borrow_mut();
        if st.clicker.is_running() {
            stop_clicking(&mut st);
            Ok(())
        } else if let Some(idx) = active_profile_idx(&st.config) {
            start_profile_clicking(&mut st, idx, false)
        } else {
            st.status_hint = Some("Switch to a profile tab to start.".to_string());
            refresh_status_and_title(&mut st, false);
            Ok(())
        }
    };
    if let Err(err) = res {
        show_app_error(hwnd, "Invalid Input", &err);
    }
}
