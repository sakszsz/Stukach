use std::cell::RefCell;
use std::mem::size_of;
use std::path::{Path, PathBuf};
use windows_sys::Win32::Foundation::HWND;
use windows_sys::Win32::UI::Controls::Dialogs::{
    GetOpenFileNameW, GetSaveFileNameW, OFN_FILEMUSTEXIST, OFN_HIDEREADONLY, OFN_NOCHANGEDIR,
    OFN_OVERWRITEPROMPT, OFN_PATHMUSTEXIST, OPENFILENAMEW,
};

use crate::config::sanitize_imported_hotkeys;
use crate::hotkey;
use crate::ui::controls::SuppressEditGuard;
use crate::ui::profile_ops::refresh_after_config_change;
use crate::ui::status::{refresh_status_and_title, show_app_error};
use crate::ui::AppState;
use crate::win_util::to_wide;

fn sanitize_filename(name: &str) -> String {
    let cleaned: String = name
        .chars()
        .map(|ch| {
            if matches!(ch, '<' | '>' | ':' | '"' | '/' | '\\' | '|' | '?' | '*') || ch.is_control()
            {
                '_'
            } else {
                ch
            }
        })
        .collect();
    let trimmed = cleaned.trim().trim_matches('.');
    if trimmed.is_empty() {
        "profile".to_string()
    } else {
        trimmed.to_string()
    }
}

fn pick_ini_path(
    parent: HWND,
    save: bool,
    initial_name: Option<&Path>,
    default_stem: &str,
    title_str: &str,
) -> Option<PathBuf> {
    let filter_str = "Stukach Profiles (*.ini)\0*.ini\0All Files (*.*)\0*.*\0\0";
    let filter: Vec<u16> = filter_str.encode_utf16().collect();
    let mut file_buf = vec![0u16; 512];
    if let Some(name) = initial_name.and_then(|p| p.file_name()) {
        let w = to_wide(&name.to_string_lossy());
        let len = w.len().min(file_buf.len() - 1);
        file_buf[..len].copy_from_slice(&w[..len]);
    } else if save {
        let default_name = to_wide(&format!("{}.ini", sanitize_filename(default_stem)));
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
    let title = to_wide(title_str);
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

pub(super) fn handle_save_single_dialog(state: &RefCell<AppState>, hwnd: HWND) {
    let (sel_opt, stem, cfg_snap, cur_path) = {
        let st = state.borrow();
        if st.clicker.is_running() {
            return;
        }
        let sel = st
            .settings_selected
            .filter(|&i| i < st.config.profiles.len())
            .or_else(|| {
                st.controls
                    .as_ref()
                    .and_then(|c| c.settings.selected_profile())
            });
        let stem = sel
            .and_then(|i| st.config.profiles.get(i))
            .map_or_else(|| "profile".to_string(), |p| p.name.clone());
        (sel, stem, st.config.clone(), st.profile_path.clone())
    };
    let Some(idx) = sel_opt else {
        return;
    };

    hotkey::set_hotkey_enabled(false);
    let path_opt = pick_ini_path(
        hwnd,
        true,
        cur_path.as_deref(),
        &stem,
        "Save Single Profile (.ini)",
    );
    hotkey::set_hotkey_enabled(true);

    let Some(path) = path_opt else {
        return;
    };
    if let Err(err) = cfg_snap.save_single_profile(idx, &path) {
        show_app_error(hwnd, "Save Error", &err);
        return;
    }
    let name = path
        .file_name()
        .map_or_else(String::new, |n| n.to_string_lossy().into_owned());
    let mut st = state.borrow_mut();
    st.profile_path = Some(path);
    st.profile_dirty = false;
    st.status_hint = Some(format!(
        "Saved profile '{}' to {name}.",
        cfg_snap.profiles[idx].name
    ));
    refresh_status_and_title(&mut st, false);
}

pub(super) fn handle_save_all_dialog(state: &RefCell<AppState>, hwnd: HWND) {
    let (cfg_snap, cur_path) = {
        let st = state.borrow();
        if st.clicker.is_running() || st.config.profiles.is_empty() {
            return;
        }
        (st.config.clone(), st.profile_path.clone())
    };

    hotkey::set_hotkey_enabled(false);
    let path_opt = pick_ini_path(
        hwnd,
        true,
        cur_path.as_deref(),
        "profiles",
        "Save All Profiles & Guide (.ini)",
    );
    hotkey::set_hotkey_enabled(true);

    let Some(path) = path_opt else {
        return;
    };
    if let Err(err) = cfg_snap.save_all_profiles(&path) {
        show_app_error(hwnd, "Save Error", &err);
        return;
    }
    let name = path
        .file_name()
        .map_or_else(String::new, |n| n.to_string_lossy().into_owned());
    let mut st = state.borrow_mut();
    st.profile_path = Some(path);
    st.profile_dirty = false;
    st.status_hint = Some(format!(
        "Saved {} profile(s) + Guide to {name}.",
        cfg_snap.profiles.len()
    ));
    refresh_status_and_title(&mut st, false);
}

pub(super) fn handle_load_profiles_dialog(
    state: &RefCell<AppState>,
    hwnd: HWND,
    replace_all: bool,
) {
    let (running, cur_path, cfg_probe) = {
        let st = state.borrow();
        (st.clicker.is_running(), st.profile_path.clone(), st.config.clone())
    };
    if running {
        return;
    }

    hotkey::set_hotkey_enabled(false);
    let title = if replace_all {
        "Load All Profiles & Guide (.ini)"
    } else {
        "Load Profile (.ini)"
    };
    let path_opt = pick_ini_path(hwnd, false, cur_path.as_deref(), "profiles", title);
    hotkey::set_hotkey_enabled(true);

    let Some(path) = path_opt else {
        return;
    };
    let mut loaded = match cfg_probe.load_profiles_from_file(&path) {
        Ok(res) => res,
        Err(err) => {
            show_app_error(hwnd, "Load Error", &err);
            return;
        }
    };
    if loaded.profiles.is_empty() {
        show_app_error(hwnd, "Load Error", "No profiles found in selected .ini file.");
        return;
    }

    let file_label = path
        .file_name()
        .map_or_else(String::new, |n| n.to_string_lossy().into_owned());
    let count = loaded.profiles.len();
    let has_guide = loaded.guide.is_some();

    let _guard = SuppressEditGuard::enter();
    let mut st = state.borrow_mut();
    let cleared = if replace_all {
        let effective_stop = loaded.stop_hotkey.unwrap_or(st.config.stop_hotkey);
        let c = sanitize_imported_hotkeys(&[], effective_stop, &mut loaded.profiles);
        st.config.profiles = loaded.profiles;
        if let Some(guide) = loaded.guide {
            st.config.guide_text = guide;
        }
        if let Some(stop_hk) = loaded.stop_hotkey {
            st.config.stop_hotkey = stop_hk;
        }
        if let Some(sw) = loaded.switch_mode {
            st.config.switch_mode = sw;
        }
        st.settings_selected = Some(0);
        c
    } else {
        let c = sanitize_imported_hotkeys(
            &st.config.profiles,
            st.config.stop_hotkey,
            &mut loaded.profiles,
        );
        let insert_idx = st.config.profiles.len();
        st.config.profiles.extend(loaded.profiles);
        st.settings_selected = Some(insert_idx);
        c
    };
    st.config.active_tab = st.config.profiles.len();
    st.profile_path = Some(path);
    st.profile_dirty = false;
    let conflict_note = if cleared.is_empty() {
        String::new()
    } else {
        format!(" ({} conflicting bind(s) cleared)", cleared.len())
    };
    st.status_hint = Some(if replace_all && has_guide {
        format!("Loaded {count} profile(s) + Guide from {file_label}{conflict_note}.")
    } else if replace_all {
        format!("Loaded {count} profile(s) from {file_label}{conflict_note}.")
    } else {
        format!("Added {count} profile(s) from {file_label}{conflict_note}.")
    });
    refresh_after_config_change(&mut st);
}
