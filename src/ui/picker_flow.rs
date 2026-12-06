use std::cell::RefCell;
use std::sync::atomic::Ordering;
use windows_sys::Win32::Foundation::HWND;
use windows_sys::Win32::UI::WindowsAndMessaging::{
    SW_MINIMIZE, SW_RESTORE, SetCursorPos, SetForegroundWindow, ShowWindow,
};

use crate::config::{ClickPoint, ColorCondition, CursorMode, PointAction, ProfileConfig};
use crate::hotkey::{self, format_hotkey};
use crate::picker::HudMode;
use crate::recorder::compile_recorded_events;
use crate::ui::controls::{
    SUPPRESS_EDIT, SuppressEditGuard, get_color_condition_combo, is_checked, set_check,
    set_color_condition_combo, set_enabled,
};
use crate::ui::status::refresh_status_and_title;
use crate::ui::{AppState, PickerPurpose, active_profile, active_profile_idx, active_profile_mut};
use crate::win_probe::{
    describe_window, read_screen_pixel, resolve_window, root_window_at, screen_to_window_client,
    window_client_to_screen,
};
use crate::win_util::{format_rgb_hex, set_window_text};

fn screen_to_multi_space(prof: &ProfileConfig, sx: i32, sy: i32) -> (i32, i32) {
    if prof.window_binding.enabled
        && let Some(wh) = resolve_window(&prof.window_binding)
        && let Some(pt) = screen_to_window_client(wh, sx, sy)
    {
        return pt;
    }
    (sx, sy)
}

fn multi_to_screen(prof: &ProfileConfig, x: i32, y: i32) -> Result<(i32, i32), String> {
    if prof.window_binding.enabled {
        let Some(wh) = resolve_window(&prof.window_binding) else {
            return Err("Bound target window is not open right now.".to_string());
        };
        window_client_to_screen(wh, x, y)
            .ok_or_else(|| "Failed to convert client coordinates of bound window.".to_string())
    } else {
        Ok((x, y))
    }
}

pub(super) fn convert_points_space(points: &mut [ClickPoint], target_hwnd: HWND, to_client: bool) {
    for pt in points.iter_mut() {
        let cvt = |x: i32, y: i32| {
            if to_client {
                screen_to_window_client(target_hwnd, x, y).unwrap_or((x, y))
            } else {
                window_client_to_screen(target_hwnd, x, y).unwrap_or((x, y))
            }
        };
        if pt.action != PointAction::KeyPress {
            let (nx, ny) = cvt(pt.x, pt.y);
            pt.x = nx;
            pt.y = ny;
        }
        if pt.action == PointAction::Drag {
            let (nx2, ny2) = cvt(pt.x2, pt.y2);
            pt.x2 = nx2;
            pt.y2 = ny2;
        }
        if pt.color.condition != ColorCondition::Off {
            let (cx, cy) = cvt(pt.color.x, pt.color.y);
            pt.color.x = cx;
            pt.color.y = cy;
        }
    }
}

pub(super) fn start_picker(state: &RefCell<AppState>, purpose: PickerPurpose) {
    let hwnd = {
        let mut st = state.borrow_mut();
        if st.clicker.is_running()
            || st.picker.is_active()
            || st.is_recording
            || active_profile(&st.config).is_none()
        {
            return;
        }
        st.highlight.hide();
        st.picker_purpose = purpose;
        hotkey::set_hotkey_enabled(false);
        let hwnd = st.hwnd;
        let hud_mode = match purpose {
            PickerPurpose::MultiWindow => HudMode::WindowSelect,
            _ => HudMode::LocationAndColor,
        };
        st.picker.start(hwnd, hud_mode, "");
        hotkey::set_picker_active(true);
        hwnd
    };
    unsafe {
        ShowWindow(hwnd, SW_MINIMIZE);
    }
}

pub(super) fn finish_picker(state: &RefCell<AppState>, picked: Option<(i32, i32)>) {
    let (hwnd, purpose) = {
        let mut st = state.borrow_mut();
        st.picker.stop();
        hotkey::set_picker_active(false);
        hotkey::set_hotkey_enabled(true);
        (st.hwnd, st.picker_purpose)
    };

    unsafe {
        ShowWindow(hwnd, SW_RESTORE);
        SetForegroundWindow(hwnd);
    }

    let Some((sx, sy)) = picked else {
        return;
    };

    let _guard = SuppressEditGuard::enter();
    let mut st_ref = state.borrow_mut();
    let st = &mut *st_ref;
    if active_profile(&st.config).is_none() {
        return;
    }

    match purpose {
        PickerPurpose::SingleLocation => {
            if let Some(prof) = active_profile_mut(&mut st.config) {
                prof.x = sx;
                prof.y = sy;
                prof.cursor_mode = CursorMode::Picked;
            }
            if let Some(c) = st.controls.as_ref() {
                set_check(c.single.radio_cur_pos, false);
                set_check(c.single.radio_pick_pos, true);
                set_window_text(c.single.edit_x, &sx.to_string());
                set_window_text(c.single.edit_y, &sy.to_string());
            }
            st.profile_dirty = true;
            st.status_hint = Some(format!("Picked location ({sx}, {sy})."));
        }
        PickerPurpose::SingleColor => {
            let rgb = read_screen_pixel(sx, sy).unwrap_or(0);
            let prev_cond = st.controls.as_ref().map_or_else(
                || {
                    active_profile(&st.config)
                        .map_or(ColorCondition::Off, |p| p.single_color.condition)
                },
                |c| get_color_condition_combo(c.single.combo_color),
            );
            let cond = if prev_cond == ColorCondition::Off {
                ColorCondition::WaitUntilMatch
            } else {
                prev_cond
            };
            if let Some(prof) = active_profile_mut(&mut st.config) {
                prof.single_color.condition = cond;
                prof.single_color.x = sx;
                prof.single_color.y = sy;
                prof.single_color.rgb = rgb;
            }
            if let Some(c) = st.controls.as_ref() {
                set_color_condition_combo(c.single.combo_color, cond);
                set_window_text(c.single.edit_cx, &sx.to_string());
                set_window_text(c.single.edit_cy, &sy.to_string());
                set_window_text(c.single.edit_crgb, &format_rgb_hex(rgb));
                for h in [
                    c.single.edit_cx,
                    c.single.edit_cy,
                    c.single.btn_cpick,
                    c.single.edit_crgb,
                    c.single.edit_ctol,
                ] {
                    set_enabled(h, true);
                }
            }
            st.profile_dirty = true;
            st.status_hint = Some(format!("Picked color {} at ({sx}, {sy}).", format_rgb_hex(rgb)));
        }
        PickerPurpose::MultiAdd => {
            let idx = active_profile_idx(&st.config).unwrap();
            let (px, py) = screen_to_multi_space(&st.config.profiles[idx], sx, sy);
            let adv = st.config.profiles[idx].show_advanced();
            let mut new_pt = if let Some(c) = st.controls.as_ref() {
                let mut pt = c.multi.read_point_lenient(&ClickPoint::default(), adv);
                pt.enabled = true;
                if pt.action == PointAction::KeyPress {
                    pt.action = PointAction::Single;
                }
                pt
            } else {
                ClickPoint::default()
            };
            new_pt.x = px;
            new_pt.y = py;
            st.config.profiles[idx].points.push(new_pt);
            let new_idx = st.config.profiles[idx].points.len() - 1;
            let pts = &st.config.profiles[idx].points;
            if let Some(c) = st.controls.as_mut() {
                c.multi.rebuild_listview(pts, adv);
                c.multi.select_row(new_idx);
                c.multi.load_point_into_editor(&pts[new_idx], adv);
                c.multi
                    .update_buttons_enabled(pts.len(), Some(new_idx), false, adv);
            }
            st.profile_dirty = true;
            st.status_hint = Some(format!("Added point #{} ({px}, {py}).", new_idx + 1));
        }
        PickerPurpose::MultiEditSelected => {
            let idx = active_profile_idx(&st.config).unwrap();
            let (px, py) = screen_to_multi_space(&st.config.profiles[idx], sx, sy);
            let adv = st.config.profiles[idx].show_advanced();
            if let Some(c) = st.controls.as_mut() {
                set_window_text(c.multi.edit_x, &px.to_string());
                set_window_text(c.multi.edit_y, &py.to_string());
                if let Some(row) = c.multi.selected_row()
                    && let Some(pt) = st.config.profiles[idx].points.get_mut(row)
                {
                    pt.x = px;
                    pt.y = py;
                    c.multi.update_row(row, pt, adv);
                    st.profile_dirty = true;
                }
            }
            st.status_hint = Some(format!("Updated X, Y to ({px}, {py})."));
        }
        PickerPurpose::MultiEditEnd => {
            let idx = active_profile_idx(&st.config).unwrap();
            let (px, py) = screen_to_multi_space(&st.config.profiles[idx], sx, sy);
            let adv = st.config.profiles[idx].show_advanced();
            if let Some(c) = st.controls.as_mut() {
                set_window_text(c.multi.edit_x2, &px.to_string());
                set_window_text(c.multi.edit_y2, &py.to_string());
                if let Some(row) = c.multi.selected_row()
                    && let Some(pt) = st.config.profiles[idx].points.get_mut(row)
                {
                    pt.x2 = px;
                    pt.y2 = py;
                    c.multi.update_row(row, pt, adv);
                    st.profile_dirty = true;
                }
            }
            st.status_hint = Some(format!("Updated drag end X2, Y2 to ({px}, {py})."));
        }
        PickerPurpose::MultiPointColor => {
            let idx = active_profile_idx(&st.config).unwrap();
            let rgb = read_screen_pixel(sx, sy).unwrap_or(0);
            let (cx, cy) = screen_to_multi_space(&st.config.profiles[idx], sx, sy);
            let adv = st.config.profiles[idx].show_advanced();
            if let Some(c) = st.controls.as_mut() {
                let prev_cond = get_color_condition_combo(c.multi.combo_color);
                let cond = if prev_cond == ColorCondition::Off {
                    ColorCondition::WaitUntilMatch
                } else {
                    prev_cond
                };
                set_color_condition_combo(c.multi.combo_color, cond);
                set_window_text(c.multi.edit_cx, &cx.to_string());
                set_window_text(c.multi.edit_cy, &cy.to_string());
                set_window_text(c.multi.edit_crgb, &format_rgb_hex(rgb));
                for h in [
                    c.multi.edit_cx,
                    c.multi.edit_cy,
                    c.multi.btn_cpick,
                    c.multi.edit_crgb,
                    c.multi.edit_ctol,
                ] {
                    set_enabled(h, true);
                }
                set_enabled(c.multi.edit_ctout, cond == ColorCondition::WaitUntilMatch);
                if let Some(row) = c.multi.selected_row()
                    && let Some(pt) = st.config.profiles[idx].points.get_mut(row)
                {
                    pt.color.condition = cond;
                    pt.color.x = cx;
                    pt.color.y = cy;
                    pt.color.rgb = rgb;
                    c.multi.update_row(row, pt, adv);
                    st.profile_dirty = true;
                }
            }
            st.status_hint = Some(format!("Point color {} at ({cx}, {cy}).", format_rgb_hex(rgb)));
        }
        PickerPurpose::MultiWindow => {
            let Some(target) = root_window_at(sx, sy, hwnd) else {
                st.status_hint = Some("No target window found at that spot.".to_string());
                refresh_status_and_title(st, false);
                return;
            };
            let idx = active_profile_idx(&st.config).unwrap();
            let was_enabled = st.config.profiles[idx].window_binding.enabled;
            let prev_hwnd = if was_enabled {
                resolve_window(&st.config.profiles[idx].window_binding)
            } else {
                None
            };
            let pts = &mut st.config.profiles[idx].points;
            if let Some(ph) = prev_hwnd {
                if ph != target {
                    convert_points_space(pts, ph, false);
                    convert_points_space(pts, target, true);
                }
            } else if !pts.is_empty() {
                convert_points_space(pts, target, true);
            }

            let binding = describe_window(target);
            let label = binding.display_label();
            st.config.profiles[idx].window_binding = binding;
            let adv = st.config.profiles[idx].show_advanced();
            let pts = &st.config.profiles[idx].points;
            if let Some(c) = st.controls.as_mut() {
                set_check(c.multi.chk_win, true);
                set_window_text(c.multi.edit_win, &label);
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
            st.status_hint = Some(format!("Bound to {label}."));
        }
    }

    st.config.save_if_exists();
    refresh_status_and_title(st, false);
}

pub(super) fn handle_multi_add(st: &mut AppState) {
    if st.clicker.is_running() {
        return;
    }
    let Some(idx) = active_profile_idx(&st.config) else {
        return;
    };
    let _guard = SuppressEditGuard::enter();
    let adv = st.config.profiles[idx].show_advanced();
    let fallback = st
        .controls
        .as_ref()
        .and_then(|c| c.multi.selected_row())
        .and_then(|i| st.config.profiles[idx].points.get(i))
        .cloned()
        .unwrap_or_default();

    let mut new_pt = if let Some(c) = st.controls.as_ref() {
        c.multi.read_point_lenient(&fallback, adv)
    } else {
        fallback
    };
    new_pt.enabled = true;
    st.config.profiles[idx].points.push(new_pt);
    let new_idx = st.config.profiles[idx].points.len() - 1;
    let pts = &st.config.profiles[idx].points;
    if let Some(c) = st.controls.as_mut() {
        c.multi.rebuild_listview(pts, adv);
        c.multi.select_row(new_idx);
        c.multi.load_point_into_editor(&pts[new_idx], adv);
        c.multi
            .update_buttons_enabled(pts.len(), Some(new_idx), false, adv);
    }
    st.profile_dirty = true;
    st.config.save_if_exists();
    st.status_hint = Some(format!("Added step #{}.", new_idx + 1));
    refresh_status_and_title(st, false);
}

pub(super) fn handle_multi_delete(st: &mut AppState) {
    if st.clicker.is_running() {
        return;
    }
    let Some(idx) = active_profile_idx(&st.config) else {
        return;
    };
    let _guard = SuppressEditGuard::enter();
    let adv = st.config.profiles[idx].show_advanced();
    let Some(row) = st.controls.as_ref().and_then(|c| c.multi.selected_row()) else {
        return;
    };
    if row >= st.config.profiles[idx].points.len() {
        return;
    }
    st.config.profiles[idx].points.remove(row);

    let pts = &st.config.profiles[idx].points;
    let len = pts.len();
    let next_sel = if len == 0 {
        None
    } else {
        Some(row.min(len - 1))
    };

    if let Some(c) = st.controls.as_mut() {
        c.multi.rebuild_listview(pts, adv);
        if let Some(ns) = next_sel {
            c.multi.select_row(ns);
            c.multi.load_point_into_editor(&pts[ns], adv);
        } else {
            c.multi.load_point_into_editor(&ClickPoint::default(), adv);
        }
        c.multi.update_buttons_enabled(len, next_sel, false, adv);
    }
    st.profile_dirty = true;
    st.config.save_if_exists();
    st.status_hint = Some("Deleted selected step.".to_string());
    refresh_status_and_title(st, false);
}

pub(super) fn handle_multi_move(st: &mut AppState, delta: isize) {
    if st.clicker.is_running() {
        return;
    }
    let Some(idx) = active_profile_idx(&st.config) else {
        return;
    };
    let _guard = SuppressEditGuard::enter();
    let adv = st.config.profiles[idx].show_advanced();
    let Some(row) = st.controls.as_ref().and_then(|c| c.multi.selected_row()) else {
        return;
    };
    let target = row as isize + delta;
    if target < 0 || target as usize >= st.config.profiles[idx].points.len() {
        return;
    }
    let new_idx = target as usize;
    st.config.profiles[idx].points.swap(row, new_idx);
    let pts = &st.config.profiles[idx].points;
    if let Some(c) = st.controls.as_mut() {
        c.multi.rebuild_listview(pts, adv);
        c.multi.select_row(new_idx);
        c.multi.load_point_into_editor(&pts[new_idx], adv);
        c.multi
            .update_buttons_enabled(pts.len(), Some(new_idx), false, adv);
    }
    st.profile_dirty = true;
    st.config.save_if_exists();
    refresh_status_and_title(st, false);
}

pub(super) fn handle_multi_clear(st: &mut AppState) {
    if st.clicker.is_running() {
        return;
    }
    let Some(idx) = active_profile_idx(&st.config) else {
        return;
    };
    let _guard = SuppressEditGuard::enter();
    let adv = st.config.profiles[idx].show_advanced();
    st.config.profiles[idx].points.clear();
    if let Some(c) = st.controls.as_mut() {
        c.multi.rebuild_listview(&[], adv);
        c.multi.load_point_into_editor(&ClickPoint::default(), adv);
        c.multi.update_buttons_enabled(0, None, false, adv);
    }
    st.profile_dirty = true;
    st.config.save_if_exists();
    st.status_hint = Some("Cleared all steps.".to_string());
    refresh_status_and_title(st, false);
}

pub(super) fn handle_multi_highlight(st: &mut AppState) -> Result<(), String> {
    if st.clicker.is_running() {
        return Ok(());
    }
    let Some(prof) = active_profile(&st.config) else {
        return Ok(());
    };
    let adv = prof.show_advanced();
    let Some(row) = st.controls.as_ref().and_then(|c| c.multi.selected_row()) else {
        return Ok(());
    };
    let Some(base_pt) = prof.points.get(row) else {
        return Ok(());
    };
    let pt = if let Some(c) = st.controls.as_ref() {
        c.multi.read_point_lenient(base_pt, adv)
    } else {
        base_pt.clone()
    };
    if pt.action == PointAction::KeyPress {
        st.status_hint = Some("Key action has no screen position.".to_string());
        refresh_status_and_title(st, false);
        return Ok(());
    }
    let p1 = multi_to_screen(prof, pt.x, pt.y)?;
    let p2 = if pt.action == PointAction::Drag {
        Some(multi_to_screen(prof, pt.x2, pt.y2)?)
    } else {
        None
    };
    st.highlight.show(p1, p2);
    st.status_hint = Some(format!("Highlighted step #{}.", row + 1));
    refresh_status_and_title(st, false);
    Ok(())
}

pub(super) fn handle_multi_jump(st: &mut AppState) -> Result<(), String> {
    if st.clicker.is_running() {
        return Ok(());
    }
    let Some(prof) = active_profile(&st.config) else {
        return Ok(());
    };
    let adv = prof.show_advanced();
    let Some(row) = st.controls.as_ref().and_then(|c| c.multi.selected_row()) else {
        return Ok(());
    };
    let Some(base_pt) = prof.points.get(row) else {
        return Ok(());
    };
    let pt = if let Some(c) = st.controls.as_ref() {
        c.multi.read_point_lenient(base_pt, adv)
    } else {
        base_pt.clone()
    };
    if pt.action == PointAction::KeyPress {
        st.status_hint = Some("Key action has no screen position.".to_string());
        refresh_status_and_title(st, false);
        return Ok(());
    }
    let (sx, sy) = multi_to_screen(prof, pt.x, pt.y)?;
    unsafe {
        SetCursorPos(sx, sy);
    }
    st.status_hint = Some(format!("Moved cursor to ({sx}, {sy})."));
    refresh_status_and_title(st, false);
    Ok(())
}

pub(super) fn record_stop_label(cfg: &crate::config::AppConfig) -> String {
    let stop_opt = active_profile(cfg)
        .and_then(|p| p.hotkey)
        .filter(|h| hotkey::record_can_use_hotkey(*h))
        .or_else(|| cfg.stop_hotkey.filter(|h| hotkey::record_can_use_hotkey(*h)));
    if let Some(hk) = stop_opt {
        format!("Esc or {}", format_hotkey(hk))
    } else {
        "Esc".to_string()
    }
}

pub(super) fn start_macro_recording(state: &RefCell<AppState>) {
    let hwnd = {
        let mut st = state.borrow_mut();
        if st.clicker.is_running()
            || st.picker.is_active()
            || st.is_recording
            || active_profile(&st.config).is_none()
        {
            return;
        }
        st.highlight.hide();
        st.is_recording = true;
        hotkey::set_hotkey_enabled(false);
        let stop_lbl = record_stop_label(&st.config);
        let hwnd = st.hwnd;
        st.picker.start(
            hwnd,
            HudMode::RecordingBanner,
            &format!("REC | 0 events captured — Press {stop_lbl} to finish"),
        );
        hotkey::start_recording();
        st.status_hint = Some("Recording actions...".to_string());
        refresh_status_and_title(&mut st, false);
        hwnd
    };
    unsafe {
        ShowWindow(hwnd, SW_MINIMIZE);
    }
}

pub(super) fn finish_macro_recording(state: &RefCell<AppState>) {
    let (hwnd, events) = {
        let mut st = state.borrow_mut();
        if !st.is_recording {
            return;
        }
        st.is_recording = false;
        st.picker.stop();
        let events = hotkey::stop_recording_and_take();
        hotkey::set_hotkey_enabled(true);
        (st.hwnd, events)
    };

    unsafe {
        ShowWindow(hwnd, SW_RESTORE);
        SetForegroundWindow(hwnd);
    }

    let mut st_ref = state.borrow_mut();
    let st = &mut *st_ref;
    let Some(idx) = active_profile_idx(&st.config) else {
        return;
    };

    let rel_hwnd = if st.config.profiles[idx].window_binding.enabled {
        resolve_window(&st.config.profiles[idx].window_binding)
    } else {
        None
    };
    let steps = compile_recorded_events(&events, rel_hwnd);
    let added_count = steps.len();
    if added_count > 0 {
        let _guard = SuppressEditGuard::enter();
        let insert_idx = st.config.profiles[idx].points.len();
        st.config.profiles[idx].points.extend(steps);
        let adv = st.config.profiles[idx].show_advanced();
        let pts = &st.config.profiles[idx].points;
        if let Some(c) = st.controls.as_mut() {
            c.multi.rebuild_listview(pts, adv);
            c.multi.select_row(insert_idx);
            c.multi.load_point_into_editor(&pts[insert_idx], adv);
            c.multi
                .update_buttons_enabled(pts.len(), Some(insert_idx), false, adv);
        }
        st.profile_dirty = true;
        st.config.save_if_exists();
        st.status_hint = Some(format!("Recorded {added_count} macro step(s)."));
    } else {
        st.status_hint = Some("Recording finished with no actions.".to_string());
    }
    refresh_status_and_title(st, false);
}

pub(super) fn sync_multi_editor_to_selected_point(st: &mut AppState) {
    if SUPPRESS_EDIT.load(Ordering::Acquire) {
        return;
    }
    let Some(idx) = active_profile_idx(&st.config) else {
        return;
    };
    let adv = st.config.profiles[idx].show_advanced();
    let Some(c) = st.controls.as_ref() else {
        return;
    };
    set_enabled(c.multi.edit_delay_max, is_checked(c.multi.chk_random));

    if adv {
        let cond = get_color_condition_combo(c.multi.combo_color);
        let c_active = cond != ColorCondition::Off;
        for h in [
            c.multi.edit_cx,
            c.multi.edit_cy,
            c.multi.btn_cpick,
            c.multi.edit_crgb,
            c.multi.edit_ctol,
        ] {
            set_enabled(h, c_active);
        }
        set_enabled(c.multi.edit_ctout, cond == ColorCondition::WaitUntilMatch);
    }

    let Some(row) = c.multi.selected_row() else {
        return;
    };
    if row >= st.config.profiles[idx].points.len() {
        return;
    }
    let updated = c
        .multi
        .read_point_lenient(&st.config.profiles[idx].points[row], adv);
    if st.config.profiles[idx].points[row] != updated {
        st.config.profiles[idx].points[row] = updated.clone();
        c.multi.update_row(row, &updated, adv);
        st.profile_dirty = true;
        refresh_status_and_title(st, false);
    }
}
