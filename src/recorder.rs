use std::time::Instant;
use windows_sys::Win32::Foundation::HWND;

use crate::config::{ClickPoint, MouseButton, PointAction};
use crate::win_probe::screen_to_window_client;

#[derive(Clone, Debug)]
pub enum RawRecordEvent {
    MouseDown {
        x: i32,
        y: i32,
        button: MouseButton,
        time: Instant,
    },
    MouseUp {
        x: i32,
        y: i32,
        button: MouseButton,
        time: Instant,
    },
    Wheel {
        x: i32,
        y: i32,
        delta: i16,
        time: Instant,
    },
    KeyDown {
        vk: u32,
        mods: u8,
        time: Instant,
    },
    KeyUp {
        vk: u32,
        time: Instant,
    },
}

struct PendingStep {
    start: Instant,
    end: Instant,
    point: ClickPoint,
}

/// Convert raw timestamped mouse/keyboard events into an ordered list of `ClickPoint` steps.
pub fn compile_recorded_events(
    events: &[RawRecordEvent],
    relative_hwnd: Option<HWND>,
) -> Vec<ClickPoint> {
    let mut active_mouse: Vec<(MouseButton, i32, i32, Instant)> = Vec::new();
    let mut active_keys: Vec<(u32, u8, Instant)> = Vec::new();
    let mut steps: Vec<PendingStep> = Vec::new();

    let map_coords = |x: i32, y: i32| -> (i32, i32) {
        if let Some(hwnd) = relative_hwnd {
            screen_to_window_client(hwnd, x, y).unwrap_or((x, y))
        } else {
            (x, y)
        }
    };

    for ev in events {
        match *ev {
            RawRecordEvent::MouseDown { x, y, button, time } => {
                if !active_mouse.iter().any(|(b, _, _, _)| *b == button) {
                    active_mouse.push((button, x, y, time));
                }
            }
            RawRecordEvent::MouseUp { x, y, button, time } => {
                if let Some(pos) = active_mouse.iter().position(|(b, _, _, _)| *b == button) {
                    let (_, sx, sy, start) = active_mouse.remove(pos);
                    let dur_ms = time.duration_since(start).as_millis() as u64;
                    let (cx1, cy1) = map_coords(sx, sy);
                    let (cx2, cy2) = map_coords(x, y);
                    let dist = (x - sx).abs().max((y - sy).abs());

                    if dist > 8 {
                        steps.push(PendingStep {
                            start,
                            end: time,
                            point: ClickPoint {
                                x: cx1,
                                y: cy1,
                                x2: cx2,
                                y2: cy2,
                                action: PointAction::Drag,
                                button,
                                hold_ms: dur_ms.clamp(50, 10_000),
                                ..ClickPoint::default()
                            },
                        });
                    } else if dur_ms >= 180 {
                        steps.push(PendingStep {
                            start,
                            end: time,
                            point: ClickPoint {
                                x: cx1,
                                y: cy1,
                                action: PointAction::Hold,
                                button,
                                hold_ms: dur_ms.clamp(50, 30_000),
                                ..ClickPoint::default()
                            },
                        });
                    } else {
                        // Merge rapid double-click on same button and near-same spot
                        let merged_double = steps.last_mut().is_some_and(|prev| {
                            prev.point.action == PointAction::Single
                                && prev.point.button == button
                                && (prev.point.x - cx1).abs() <= 4
                                && (prev.point.y - cy1).abs() <= 4
                                && start.duration_since(prev.end).as_millis() <= 350
                        });
                        if merged_double {
                            if let Some(prev) = steps.last_mut() {
                                prev.point.action = PointAction::Double;
                                prev.end = time;
                            }
                        } else {
                            steps.push(PendingStep {
                                start,
                                end: time,
                                point: ClickPoint {
                                    x: cx1,
                                    y: cy1,
                                    action: PointAction::Single,
                                    button,
                                    ..ClickPoint::default()
                                },
                            });
                        }
                    }
                }
            }
            RawRecordEvent::Wheel { x, y, delta, time } => {
                if delta == 0 {
                    continue;
                }
                let action = if delta > 0 {
                    PointAction::ScrollUp
                } else {
                    PointAction::ScrollDown
                };
                let notches = (delta.unsigned_abs() as u32 / 120).max(1);
                let (cx, cy) = map_coords(x, y);
                let merged = steps.last_mut().is_some_and(|prev| {
                    prev.point.action == action
                        && start_within(prev.end, time, 180)
                        && (prev.point.x - cx).abs() <= 8
                        && (prev.point.y - cy).abs() <= 8
                });
                if merged {
                    if let Some(prev) = steps.last_mut() {
                        prev.point.clicks = prev.point.clicks.saturating_add(notches);
                        prev.end = time;
                    }
                } else {
                    steps.push(PendingStep {
                        start: time,
                        end: time,
                        point: ClickPoint {
                            x: cx,
                            y: cy,
                            action,
                            clicks: notches,
                            ..ClickPoint::default()
                        },
                    });
                }
            }
            RawRecordEvent::KeyDown { vk, mods, time } => {
                if !active_keys.iter().any(|(k, _, _)| *k == vk) {
                    active_keys.push((vk, mods, time));
                }
            }
            RawRecordEvent::KeyUp { vk, time } => {
                if let Some(pos) = active_keys.iter().position(|(k, _, _)| *k == vk) {
                    let (_, mods, start) = active_keys.remove(pos);
                    let dur_ms = time.duration_since(start).as_millis() as u64;
                    steps.push(PendingStep {
                        start,
                        end: time,
                        point: ClickPoint {
                            action: PointAction::KeyPress,
                            key_vk: vk,
                            key_mods: mods & 0x07,
                            hold_ms: dur_ms.clamp(25, 10_000),
                            ..ClickPoint::default()
                        },
                    });
                }
            }
        }
    }

    steps.sort_by_key(|s| s.start);

    let mut out = Vec::with_capacity(steps.len());
    for i in 0..steps.len() {
        let mut pt = steps[i].point.clone();
        pt.delay_ms = if i + 1 < steps.len() {
            let gap = steps[i + 1]
                .start
                .saturating_duration_since(steps[i].end)
                .as_millis() as u64;
            gap.max(1)
        } else {
            100
        };
        out.push(pt);
    }
    out
}

fn start_within(prev: Instant, cur: Instant, ms: u128) -> bool {
    cur.saturating_duration_since(prev).as_millis() <= ms
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::time::Duration;

    #[test]
    fn compiles_clicks_drag_hold_and_scroll() {
        let t0 = Instant::now();
        let events = vec![
            RawRecordEvent::MouseDown {
                x: 100,
                y: 200,
                button: MouseButton::Left,
                time: t0,
            },
            RawRecordEvent::MouseUp {
                x: 100,
                y: 200,
                button: MouseButton::Left,
                time: t0 + Duration::from_millis(40),
            },
            RawRecordEvent::MouseDown {
                x: 100,
                y: 200,
                button: MouseButton::Left,
                time: t0 + Duration::from_millis(120),
            },
            RawRecordEvent::MouseUp {
                x: 100,
                y: 200,
                button: MouseButton::Left,
                time: t0 + Duration::from_millis(160),
            },
            RawRecordEvent::MouseDown {
                x: 300,
                y: 400,
                button: MouseButton::Right,
                time: t0 + Duration::from_millis(500),
            },
            RawRecordEvent::MouseUp {
                x: 450,
                y: 480,
                button: MouseButton::Right,
                time: t0 + Duration::from_millis(750),
            },
            RawRecordEvent::Wheel {
                x: 450,
                y: 480,
                delta: 120,
                time: t0 + Duration::from_millis(900),
            },
        ];

        let points = compile_recorded_events(&events, None);
        assert_eq!(points.len(), 3);
        assert_eq!(points[0].action, PointAction::Double);
        assert_eq!(points[0].delay_ms, 340);
        assert_eq!(points[1].action, PointAction::Drag);
        assert_eq!((points[1].x, points[1].y, points[1].x2, points[1].y2), (300, 400, 450, 480));
        assert_eq!(points[1].delay_ms, 150);
        assert_eq!(points[2].action, PointAction::ScrollUp);
        assert_eq!(points[2].clicks, 1);
    }

    #[test]
    fn compiles_key_combo_with_modifiers() {
        let t0 = Instant::now();
        let events = vec![
            RawRecordEvent::KeyDown {
                vk: 0x43,
                mods: crate::config::KEY_MOD_CTRL,
                time: t0,
            },
            RawRecordEvent::KeyUp {
                vk: 0x43,
                time: t0 + Duration::from_millis(60),
            },
        ];
        let points = compile_recorded_events(&events, None);
        assert_eq!(points.len(), 1);
        assert_eq!(points[0].action, PointAction::KeyPress);
        assert_eq!(points[0].key_vk, 0x43);
        assert_eq!(points[0].key_mods, crate::config::KEY_MOD_CTRL);
        assert_eq!(points[0].hold_ms, 60);
    }
}
