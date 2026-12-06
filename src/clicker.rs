use std::mem::size_of;
use std::sync::atomic::{AtomicBool, AtomicU8, AtomicU64, Ordering};
use std::sync::{Arc, Condvar, Mutex};
use std::thread::{self, JoinHandle};
use std::time::{Duration, Instant, SystemTime, UNIX_EPOCH};
use windows_sys::Win32::Foundation::{HWND, POINT};
use windows_sys::Win32::Media::{timeBeginPeriod, timeEndPeriod};
use windows_sys::Win32::UI::Input::KeyboardAndMouse::{
    INPUT, INPUT_0, INPUT_KEYBOARD, INPUT_MOUSE, KEYBDINPUT, KEYEVENTF_EXTENDEDKEY,
    KEYEVENTF_KEYUP, MOUSEEVENTF_LEFTDOWN, MOUSEEVENTF_LEFTUP, MOUSEEVENTF_MIDDLEDOWN,
    MOUSEEVENTF_MIDDLEUP, MOUSEEVENTF_MOVE, MOUSEEVENTF_RIGHTDOWN, MOUSEEVENTF_RIGHTUP,
    MOUSEEVENTF_WHEEL, MOUSEINPUT, MapVirtualKeyW, SendInput, VK_CONTROL, VK_MENU, VK_SHIFT,
};
use windows_sys::Win32::UI::WindowsAndMessaging::{GetCursorPos, PostMessageW, SetCursorPos, WM_APP};

use crate::config::{
    ClickPoint, ClickType, ColorCondition, ColorTrigger, IntervalMode, KEY_MOD_ALT, KEY_MOD_CTRL,
    KEY_MOD_SHIFT, MouseButton, PointAction, StartDelayConfig, StartDelayMode, TimeLimitConfig,
    TimeLimitMode, WindowBinding,
};
use crate::win_probe::{
    color_matches, read_screen_pixel, resolve_window, window_client_to_screen,
};
use crate::win_util::current_local_time_hms;

pub const WM_APP_CLICKER_STOPPED: u32 = WM_APP + 1;
const DOUBLE_CLICK_GAP_MS: u64 = 50;

#[repr(u8)]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ClickerPhase {
    Idle = 0,
    Countdown = 1,
    WaitingSchedule = 2,
    Running = 3,
    PausedWorkCycle = 4,
    WaitingColor = 5,
    WindowNotFound = 6,
}

impl ClickerPhase {
    pub fn from_u8(v: u8) -> Self {
        match v {
            1 => Self::Countdown,
            2 => Self::WaitingSchedule,
            3 => Self::Running,
            4 => Self::PausedWorkCycle,
            5 => Self::WaitingColor,
            6 => Self::WindowNotFound,
            _ => Self::Idle,
        }
    }
}

pub struct ClickerTelemetry {
    pub clicks_done: AtomicU64,
    pub cycles_done: AtomicU64,
    pub phase: AtomicU8,
    pub detail_secs: AtomicU64,
}

impl ClickerTelemetry {
    pub fn new() -> Self {
        Self {
            clicks_done: AtomicU64::new(0),
            cycles_done: AtomicU64::new(0),
            phase: AtomicU8::new(ClickerPhase::Idle as u8),
            detail_secs: AtomicU64::new(0),
        }
    }

    pub fn reset(&self) {
        self.clicks_done.store(0, Ordering::Release);
        self.cycles_done.store(0, Ordering::Release);
        self.phase.store(ClickerPhase::Idle as u8, Ordering::Release);
        self.detail_secs.store(0, Ordering::Release);
    }

    pub fn set_phase(&self, phase: ClickerPhase, detail_secs: u64) {
        self.phase.store(phase as u8, Ordering::Release);
        self.detail_secs.store(detail_secs, Ordering::Release);
    }
}

#[derive(Clone, Debug)]
pub struct SingleClickJob {
    pub interval_mode: IntervalMode,
    pub fixed_ms: u64,
    pub rand_min_ms: u64,
    pub rand_max_ms: u64,
    pub button: MouseButton,
    pub click_type: ClickType,
    pub repeat_times: Option<u64>,
    pub coords: Option<(i32, i32)>,
    pub offset_px: u32,
    pub color: ColorTrigger,
    pub start_delay: StartDelayConfig,
    pub time_limit: TimeLimitConfig,
    pub skip_start_delay: bool,
}

#[derive(Clone, Debug)]
pub struct MultiClickJob {
    pub points: Vec<ClickPoint>,
    pub repeat_cycles: Option<u64>,
    pub window_binding: WindowBinding,
    pub start_delay: StartDelayConfig,
    pub time_limit: TimeLimitConfig,
}

#[derive(Clone, Debug)]
pub enum ClickJob {
    Single(SingleClickJob),
    Multi(MultiClickJob),
}

pub struct ClickerController {
    running: Arc<AtomicBool>,
    stop_signal: Arc<(Mutex<bool>, Condvar)>,
    telemetry: Arc<ClickerTelemetry>,
    next_job_id: usize,
    active_job_id: usize,
    worker: Option<JoinHandle<()>>,
}

impl ClickerController {
    pub fn new() -> Self {
        Self {
            running: Arc::new(AtomicBool::new(false)),
            stop_signal: Arc::new((Mutex::new(false), Condvar::new())),
            telemetry: Arc::new(ClickerTelemetry::new()),
            next_job_id: 0,
            active_job_id: 0,
            worker: None,
        }
    }

    pub fn is_running(&self) -> bool {
        self.running.load(Ordering::Acquire)
    }

    pub fn active_job_id(&self) -> usize {
        self.active_job_id
    }

    pub fn telemetry(&self) -> &ClickerTelemetry {
        &self.telemetry
    }

    pub fn start(&mut self, notify_hwnd: HWND, job: ClickJob) {
        self.stop();

        let job_id = self.next_job_id.wrapping_add(1).max(1);
        self.next_job_id = job_id;
        self.active_job_id = job_id;

        if let Ok(mut stop_flag) = self.stop_signal.0.lock() {
            *stop_flag = false;
        }
        self.telemetry.reset();
        self.running.store(true, Ordering::Release);

        let running = Arc::clone(&self.running);
        let stop_signal = Arc::clone(&self.stop_signal);
        let telemetry = Arc::clone(&self.telemetry);
        let hwnd_raw = notify_hwnd as isize;

        let handle = thread::spawn(move || {
            let _timer_guard = TimerPeriodGuard::new(1);
            let mut rng = SplitMix64::from_entropy();

            match job {
                ClickJob::Single(single) => {
                    run_single_loop(&running, &stop_signal, &telemetry, &mut rng, &single);
                }
                ClickJob::Multi(multi) => {
                    run_multi_loop(&running, &stop_signal, &telemetry, &mut rng, &multi);
                }
            }

            telemetry.set_phase(ClickerPhase::Idle, 0);
            let finished_naturally = running.swap(false, Ordering::AcqRel);
            if finished_naturally {
                unsafe {
                    PostMessageW(hwnd_raw as HWND, WM_APP_CLICKER_STOPPED, job_id, 0);
                }
            }
        });

        self.worker = Some(handle);
    }

    pub fn stop(&mut self) {
        self.running.store(false, Ordering::Release);
        if let Ok(mut stop_flag) = self.stop_signal.0.lock() {
            *stop_flag = true;
            self.stop_signal.1.notify_all();
        }
        if let Some(handle) = self.worker.take() {
            let _ = handle.join();
        }
        self.active_job_id = 0;
        self.telemetry.set_phase(ClickerPhase::Idle, 0);
    }
}

impl Drop for ClickerController {
    fn drop(&mut self) {
        self.stop();
    }
}

struct TimeControlState {
    deadline: Option<Instant>,
    schedule: Option<(u16, u16)>,
    work_pause: Option<(u64, u64)>,
    work_started: Instant,
}

impl TimeControlState {
    fn new(cfg: &TimeLimitConfig, rng: &mut SplitMix64) -> Self {
        let now = Instant::now();
        let deadline = match cfg.mode {
            TimeLimitMode::FixedDuration => {
                let ms = (cfg.dur_min.max(1) as u64).saturating_mul(cfg.dur_unit.factor_ms());
                Some(now + Duration::from_millis(ms))
            }
            TimeLimitMode::RandomDuration => {
                let unit = cfg.dur_unit.factor_ms();
                let lo = (cfg.dur_min.max(1) as u64).saturating_mul(unit);
                let hi = (cfg.dur_max.max(1) as u64).saturating_mul(unit);
                let chosen = rng.range_inclusive(lo, hi);
                Some(now + Duration::from_millis(chosen))
            }
            _ => None,
        };
        let schedule = if cfg.mode == TimeLimitMode::Schedule {
            Some((cfg.sched_start_mins, cfg.sched_end_mins))
        } else {
            None
        };
        let work_pause = if cfg.mode == TimeLimitMode::WorkPause {
            Some((cfg.work_secs.max(1) as u64, cfg.pause_secs.max(1) as u64))
        } else {
            None
        };
        Self {
            deadline,
            schedule,
            work_pause,
            work_started: now,
        }
    }

    /// Wait if before schedule start or in work/pause break; return `false` if finished or stopped.
    fn check_and_wait(
        &mut self,
        running: &AtomicBool,
        stop_signal: &(Mutex<bool>, Condvar),
        telemetry: &ClickerTelemetry,
    ) -> bool {
        if !running.load(Ordering::Acquire) {
            return false;
        }
        if let Some(dl) = self.deadline {
            let now = Instant::now();
            if now >= dl {
                return false;
            }
            let rem = dl.saturating_duration_since(now).as_secs();
            telemetry.set_phase(ClickerPhase::Running, rem);
        }

        if let Some((start_m, end_m)) = self.schedule {
            let (h, m, _) = current_local_time_hms();
            let now_m = h * 60 + m;
            if !is_in_schedule_window(now_m, start_m, end_m) {
                telemetry.set_phase(ClickerPhase::WaitingSchedule, 0);
                while running.load(Ordering::Acquire) {
                    let (ch, cm, _) = current_local_time_hms();
                    if is_in_schedule_window(ch * 60 + cm, start_m, end_m) {
                        break;
                    }
                    if !interruptible_sleep(running, stop_signal, 500) {
                        return false;
                    }
                }
                if !running.load(Ordering::Acquire) {
                    return false;
                }
                self.work_started = Instant::now();
            }
        }

        if let Some((work_s, pause_s)) = self.work_pause
            && self.work_started.elapsed().as_secs() >= work_s
        {
            for rem in (1..=pause_s).rev() {
                if !running.load(Ordering::Acquire) {
                    return false;
                }
                if let Some((start_m, end_m)) = self.schedule {
                    let (ch, cm, _) = current_local_time_hms();
                    if !is_in_schedule_window(ch * 60 + cm, start_m, end_m) {
                        return false;
                    }
                }
                if let Some(dl) = self.deadline
                    && Instant::now() >= dl
                {
                    return false;
                }
                telemetry.set_phase(ClickerPhase::PausedWorkCycle, rem);
                if !interruptible_sleep(running, stop_signal, 1_000) {
                    return false;
                }
            }
            self.work_started = Instant::now();
        }

        if let Some(dl) = self.deadline {
            let rem = dl.saturating_duration_since(Instant::now()).as_secs();
            telemetry.set_phase(ClickerPhase::Running, rem);
        } else {
            telemetry.set_phase(ClickerPhase::Running, 0);
        }
        true
    }

    /// Quick check during wait loops (e.g. color trigger) to honor duration deadlines and schedules.
    fn remaining_if_active(&self) -> Option<u64> {
        if let Some((start_m, end_m)) = self.schedule {
            let (h, m, _) = current_local_time_hms();
            if !is_in_schedule_window(h * 60 + m, start_m, end_m) {
                return None;
            }
        }
        if let Some(dl) = self.deadline {
            let now = Instant::now();
            if now >= dl {
                return None;
            }
            return Some(dl.saturating_duration_since(now).as_secs());
        }
        Some(0)
    }
}

fn wait_start_delay(
    running: &AtomicBool,
    stop_signal: &(Mutex<bool>, Condvar),
    telemetry: &ClickerTelemetry,
    rng: &mut SplitMix64,
    cfg: &StartDelayConfig,
) -> bool {
    let secs = match cfg.mode {
        StartDelayMode::None => return true,
        StartDelayMode::Fixed => cfg.secs_min as u64,
        StartDelayMode::Random => rng.range_inclusive(cfg.secs_min as u64, cfg.secs_max as u64),
    };
    if secs == 0 {
        return true;
    }
    let total_ms = secs * 1_000;
    let deadline = Instant::now() + Duration::from_millis(total_ms);
    while running.load(Ordering::Acquire) {
        let now = Instant::now();
        if now >= deadline {
            return true;
        }
        let rem_ms = deadline.duration_since(now).as_millis() as u64;
        telemetry.set_phase(ClickerPhase::Countdown, rem_ms.div_ceil(1000));
        let step = rem_ms.min(250);
        if !interruptible_sleep(running, stop_signal, step) {
            return false;
        }
    }
    false
}

fn check_color_trigger(
    running: &AtomicBool,
    stop_signal: &(Mutex<bool>, Condvar),
    telemetry: &ClickerTelemetry,
    time_ctrl: &TimeControlState,
    trigger: &ColorTrigger,
    screen_coords: (i32, i32),
) -> ColorEval {
    match trigger.condition {
        ColorCondition::Off => ColorEval::Proceed,
        ColorCondition::OnlyIfMatch => {
            let ok = read_screen_pixel(screen_coords.0, screen_coords.1)
                .is_some_and(|px| color_matches(px, trigger.rgb, trigger.tolerance));
            if ok {
                ColorEval::Proceed
            } else {
                telemetry.set_phase(ClickerPhase::WaitingColor, 0);
                ColorEval::Skip
            }
        }
        ColorCondition::OnlyIfDifferent => {
            let ok = read_screen_pixel(screen_coords.0, screen_coords.1)
                .is_some_and(|px| !color_matches(px, trigger.rgb, trigger.tolerance));
            if ok {
                ColorEval::Proceed
            } else {
                telemetry.set_phase(ClickerPhase::WaitingColor, 0);
                ColorEval::Skip
            }
        }
        ColorCondition::WaitUntilMatch => {
            let deadline = if trigger.timeout_ms > 0 {
                Some(Instant::now() + Duration::from_millis(trigger.timeout_ms))
            } else {
                None
            };
            while running.load(Ordering::Acquire) {
                let Some(rem) = time_ctrl.remaining_if_active() else {
                    return ColorEval::Stopped;
                };
                if let Some(px) = read_screen_pixel(screen_coords.0, screen_coords.1)
                    && color_matches(px, trigger.rgb, trigger.tolerance)
                {
                    telemetry.set_phase(ClickerPhase::Running, rem);
                    return ColorEval::Proceed;
                }
                if let Some(dl) = deadline
                    && Instant::now() >= dl
                {
                    telemetry.set_phase(ClickerPhase::Running, rem);
                    return ColorEval::Skip;
                }
                telemetry.set_phase(ClickerPhase::WaitingColor, 0);
                if !interruptible_sleep(running, stop_signal, 15) {
                    return ColorEval::Stopped;
                }
            }
            ColorEval::Stopped
        }
    }
}

enum ColorEval {
    Proceed,
    Skip,
    Stopped,
}

fn run_single_loop(
    running: &AtomicBool,
    stop_signal: &(Mutex<bool>, Condvar),
    telemetry: &ClickerTelemetry,
    rng: &mut SplitMix64,
    job: &SingleClickJob,
) {
    if !job.skip_start_delay
        && !wait_start_delay(running, stop_signal, telemetry, rng, &job.start_delay)
    {
        return;
    }

    let mut time_ctrl = TimeControlState::new(&job.time_limit, rng);

    // Fix initial cursor position when random offset is active in "Current location" mode so cursor doesn't walk.
    let base_coords: Option<(i32, i32)> = match (job.coords, job.offset_px > 0) {
        (Some(xy), _) => Some(xy),
        (None, true) => {
            let mut pt = POINT { x: 0, y: 0 };
            unsafe {
                GetCursorPos(&mut pt);
            }
            Some((pt.x, pt.y))
        }
        (None, false) => None,
    };

    let mut count: u64 = 0;

    while running.load(Ordering::Acquire) {
        if let Some(limit) = job.repeat_times
            && count >= limit
        {
            break;
        }
        if !time_ctrl.check_and_wait(running, stop_signal, telemetry) {
            break;
        }

        let eval = check_color_trigger(
            running,
            stop_signal,
            telemetry,
            &time_ctrl,
            &job.color,
            (job.color.x, job.color.y),
        );
        match eval {
            ColorEval::Stopped => break,
            ColorEval::Skip => {
                if !interruptible_sleep(running, stop_signal, 25) {
                    break;
                }
                continue;
            }
            ColorEval::Proceed => {}
        }

        let target_coords = base_coords.map(|(bx, by)| {
            if job.offset_px > 0 {
                let r = job.offset_px as i64;
                let dx = rng.range_signed(-r, r) as i32;
                let dy = rng.range_signed(-r, r) as i32;
                (bx + dx, by + dy)
            } else {
                (bx, by)
            }
        });

        send_mouse_click(job.button, target_coords);
        if job.click_type == ClickType::Double {
            if !interruptible_sleep(running, stop_signal, DOUBLE_CLICK_GAP_MS) {
                break;
            }
            send_mouse_click(job.button, target_coords);
        }

        count += 1;
        telemetry.clicks_done.store(count, Ordering::Release);

        if let Some(limit) = job.repeat_times
            && count >= limit
        {
            break;
        }

        let delay_ms = match job.interval_mode {
            IntervalMode::Fixed => job.fixed_ms.max(1),
            IntervalMode::Random => rng.range_inclusive(job.rand_min_ms, job.rand_max_ms),
        };

        if !interruptible_sleep(running, stop_signal, delay_ms) {
            break;
        }
    }
}

fn run_multi_loop(
    running: &AtomicBool,
    stop_signal: &(Mutex<bool>, Condvar),
    telemetry: &ClickerTelemetry,
    rng: &mut SplitMix64,
    job: &MultiClickJob,
) {
    let active_points: Vec<&ClickPoint> = job.points.iter().filter(|p| p.enabled).collect();
    if active_points.is_empty() {
        return;
    }

    if !wait_start_delay(running, stop_signal, telemetry, rng, &job.start_delay) {
        return;
    }

    let mut time_ctrl = TimeControlState::new(&job.time_limit, rng);
    let mut cached_binding = job.window_binding.clone();
    let mut cycle: u64 = 0;
    let mut clicks_total: u64 = 0;
    let total_points = active_points.len();

    while running.load(Ordering::Acquire) {
        if let Some(limit) = job.repeat_cycles
            && cycle >= limit
        {
            break;
        }

        let is_last_cycle = job.repeat_cycles.is_some_and(|limit| cycle + 1 >= limit);
        let mut did_step_or_timeout = false;
        let mut aborted_by_missing_window = false;

        for (pt_idx, pt) in active_points.iter().enumerate() {
            if !time_ctrl.check_and_wait(running, stop_signal, telemetry) {
                return;
            }

            let bound_hwnd = if cached_binding.enabled {
                match resolve_window(&cached_binding) {
                    Some(h) => {
                        cached_binding.hwnd_raw = h as isize;
                        Some(h)
                    }
                    None => {
                        cached_binding.hwnd_raw = 0;
                        telemetry.set_phase(ClickerPhase::WindowNotFound, 0);
                        if !interruptible_sleep(running, stop_signal, 250) {
                            return;
                        }
                        aborted_by_missing_window = true;
                        break;
                    }
                }
            } else {
                None
            };

            let map_pt = |px: i32, py: i32| -> Option<(i32, i32)> {
                match bound_hwnd {
                    Some(h) => window_client_to_screen(h, px, py),
                    None => Some((px, py)),
                }
            };

            let Some(color_xy) = map_pt(pt.color.x, pt.color.y) else {
                telemetry.set_phase(ClickerPhase::WindowNotFound, 0);
                if !interruptible_sleep(running, stop_signal, 250) {
                    return;
                }
                aborted_by_missing_window = true;
                break;
            };

            match check_color_trigger(running, stop_signal, telemetry, &time_ctrl, &pt.color, color_xy) {
                ColorEval::Stopped => return,
                ColorEval::Skip => {
                    if pt.color.condition == ColorCondition::WaitUntilMatch {
                        did_step_or_timeout = true;
                    }
                    continue;
                }
                ColorEval::Proceed => {
                    did_step_or_timeout = true;
                }
            }

            let clicks = pt.clicks.max(1);
            let is_last_point = pt_idx + 1 >= total_points;

            if matches!(pt.action, PointAction::ScrollUp | PointAction::ScrollDown) {
                let Some(pos) = map_pt(pt.x, pt.y) else {
                    telemetry.set_phase(ClickerPhase::WindowNotFound, 0);
                    if !interruptible_sleep(running, stop_signal, 250) {
                        return;
                    }
                    aborted_by_missing_window = true;
                    break;
                };
                let delta = calc_wheel_delta(pt.action == PointAction::ScrollUp, clicks);
                send_mouse_wheel(pos, delta);
                clicks_total += 1;
                telemetry.clicks_done.store(clicks_total, Ordering::Release);

                let is_very_last = is_last_cycle && is_last_point;
                if is_very_last {
                    return;
                }
                let delay_ms = point_delay(pt, rng);
                if !interruptible_sleep(running, stop_signal, delay_ms) {
                    return;
                }
                continue;
            }

            for c in 0..clicks {
                if !time_ctrl.check_and_wait(running, stop_signal, telemetry) {
                    return;
                }

                let ok = match pt.action {
                    PointAction::Single => {
                        let Some(pos) = map_pt(pt.x, pt.y) else {
                            aborted_by_missing_window = true;
                            break;
                        };
                        send_mouse_click(pt.button, Some(pos));
                        true
                    }
                    PointAction::Double => {
                        let Some(pos) = map_pt(pt.x, pt.y) else {
                            aborted_by_missing_window = true;
                            break;
                        };
                        send_mouse_click(pt.button, Some(pos));
                        if !interruptible_sleep(running, stop_signal, DOUBLE_CLICK_GAP_MS) {
                            return;
                        }
                        send_mouse_click(pt.button, Some(pos));
                        true
                    }
                    PointAction::Hold => {
                        let Some(pos) = map_pt(pt.x, pt.y) else {
                            aborted_by_missing_window = true;
                            break;
                        };
                        let mut guard = ActiveInputGuard::default();
                        guard.mouse_down(pt.button, Some(pos));
                        let kept = interruptible_sleep(running, stop_signal, pt.hold_ms.max(1));
                        guard.release_all();
                        kept
                    }
                    PointAction::Drag => {
                        let (Some(p1), Some(p2)) = (map_pt(pt.x, pt.y), map_pt(pt.x2, pt.y2))
                        else {
                            aborted_by_missing_window = true;
                            break;
                        };
                        execute_drag(running, stop_signal, pt.button, p1, p2, pt.hold_ms.max(30))
                    }
                    PointAction::KeyPress => {
                        let mut guard = ActiveInputGuard::default();
                        guard.key_combo_down(pt.key_mods, pt.key_vk);
                        let kept = interruptible_sleep(running, stop_signal, pt.hold_ms.max(20));
                        guard.release_all();
                        kept
                    }
                    PointAction::ScrollUp | PointAction::ScrollDown => true,
                };

                if !ok {
                    return;
                }

                clicks_total += 1;
                telemetry.clicks_done.store(clicks_total, Ordering::Release);

                let is_very_last = is_last_cycle && is_last_point && (c + 1 >= clicks);
                if is_very_last {
                    return;
                }

                let delay_ms = point_delay(pt, rng);
                if !interruptible_sleep(running, stop_signal, delay_ms) {
                    return;
                }
            }

            if aborted_by_missing_window {
                telemetry.set_phase(ClickerPhase::WindowNotFound, 0);
                if !interruptible_sleep(running, stop_signal, 250) {
                    return;
                }
                break;
            }
        }

        if aborted_by_missing_window {
            continue;
        }

        if !did_step_or_timeout {
            if !interruptible_sleep(running, stop_signal, 25) {
                return;
            }
            continue;
        }

        cycle += 1;
        telemetry.cycles_done.store(cycle, Ordering::Release);
    }
}

fn point_delay(pt: &ClickPoint, rng: &mut SplitMix64) -> u64 {
    if pt.random_delay {
        rng.range_inclusive(pt.delay_ms, pt.delay_max_ms)
    } else {
        pt.delay_ms.max(1)
    }
}

fn execute_drag(
    running: &AtomicBool,
    stop_signal: &(Mutex<bool>, Condvar),
    button: MouseButton,
    p1: (i32, i32),
    p2: (i32, i32),
    dur_ms: u64,
) -> bool {
    let mut guard = ActiveInputGuard::default();
    guard.mouse_down(button, Some(p1));
    let steps = (dur_ms / 12).clamp(4, 150);
    let step_ms = (dur_ms / steps).max(1);
    for i in 1..=steps {
        if !interruptible_sleep(running, stop_signal, step_ms) {
            return false;
        }
        let nx = p1.0 + ((p2.0 - p1.0) as i64 * i as i64 / steps as i64) as i32;
        let ny = p1.1 + ((p2.1 - p1.1) as i64 * i as i64 / steps as i64) as i32;
        unsafe {
            SetCursorPos(nx, ny);
        }
        send_mouse_flag(MOUSEEVENTF_MOVE, None, 0);
    }
    if !interruptible_sleep(running, stop_signal, 10) {
        return false;
    }
    guard.release_all();
    true
}

#[derive(Default)]
struct ActiveInputGuard {
    held_mouse: Option<MouseButton>,
    held_mods: u8,
    held_key: Option<u32>,
}

impl ActiveInputGuard {
    fn mouse_down(&mut self, button: MouseButton, coords: Option<(i32, i32)>) {
        send_mouse_flag(mouse_down_flag(button), coords, 0);
        self.held_mouse = Some(button);
    }

    fn key_combo_down(&mut self, mods: u8, vk: u32) {
        let mask = mods & 0x07;
        for (bit, mod_vk) in [
            (KEY_MOD_CTRL, VK_CONTROL as u32),
            (KEY_MOD_SHIFT, VK_SHIFT as u32),
            (KEY_MOD_ALT, VK_MENU as u32),
        ] {
            if (mask & bit) != 0 {
                send_key_event(mod_vk, false);
                self.held_mods |= bit;
            }
        }
        send_key_event(vk, false);
        self.held_key = Some(vk);
    }

    fn release_all(&mut self) {
        if let Some(btn) = self.held_mouse.take() {
            send_mouse_flag(mouse_up_flag(btn), None, 0);
        }
        if let Some(vk) = self.held_key.take() {
            send_key_event(vk, true);
        }
        if self.held_mods != 0 {
            let mask = self.held_mods;
            self.held_mods = 0;
            for (bit, mod_vk) in [
                (KEY_MOD_ALT, VK_MENU as u32),
                (KEY_MOD_SHIFT, VK_SHIFT as u32),
                (KEY_MOD_CTRL, VK_CONTROL as u32),
            ] {
                if (mask & bit) != 0 {
                    send_key_event(mod_vk, true);
                }
            }
        }
    }
}

impl Drop for ActiveInputGuard {
    fn drop(&mut self) {
        self.release_all();
    }
}

struct TimerPeriodGuard(u32);

impl TimerPeriodGuard {
    fn new(period_ms: u32) -> Self {
        unsafe {
            timeBeginPeriod(period_ms);
        }
        Self(period_ms)
    }
}

impl Drop for TimerPeriodGuard {
    fn drop(&mut self) {
        unsafe {
            timeEndPeriod(self.0);
        }
    }
}

fn interruptible_sleep(
    running: &AtomicBool,
    stop_signal: &(Mutex<bool>, Condvar),
    total_ms: u64,
) -> bool {
    let deadline = Instant::now() + Duration::from_millis(total_ms);
    let Ok(mut guard) = stop_signal.0.lock() else {
        return false;
    };
    while running.load(Ordering::Acquire) && !*guard {
        let now = Instant::now();
        if now >= deadline {
            return true;
        }
        let remaining = deadline - now;
        let (next_guard, _) = match stop_signal.1.wait_timeout(guard, remaining) {
            Ok(res) => res,
            Err(_) => return false,
        };
        guard = next_guard;
    }
    false
}

fn mouse_down_flag(button: MouseButton) -> u32 {
    match button {
        MouseButton::Left => MOUSEEVENTF_LEFTDOWN,
        MouseButton::Right => MOUSEEVENTF_RIGHTDOWN,
        MouseButton::Middle => MOUSEEVENTF_MIDDLEDOWN,
    }
}

fn mouse_up_flag(button: MouseButton) -> u32 {
    match button {
        MouseButton::Left => MOUSEEVENTF_LEFTUP,
        MouseButton::Right => MOUSEEVENTF_RIGHTUP,
        MouseButton::Middle => MOUSEEVENTF_MIDDLEUP,
    }
}

fn send_mouse_flag(flags: u32, coords: Option<(i32, i32)>, mouse_data: u32) {
    let input = INPUT {
        r#type: INPUT_MOUSE,
        Anonymous: INPUT_0 {
            mi: MOUSEINPUT {
                dx: 0,
                dy: 0,
                mouseData: mouse_data,
                dwFlags: flags,
                time: 0,
                dwExtraInfo: 0,
            },
        },
    };
    unsafe {
        if let Some((x, y)) = coords {
            SetCursorPos(x, y);
        }
        SendInput(1, &input, size_of::<INPUT>() as i32);
    }
}

fn send_mouse_click(button: MouseButton, coords: Option<(i32, i32)>) {
    let make_input = |flags: u32| INPUT {
        r#type: INPUT_MOUSE,
        Anonymous: INPUT_0 {
            mi: MOUSEINPUT {
                dx: 0,
                dy: 0,
                mouseData: 0,
                dwFlags: flags,
                time: 0,
                dwExtraInfo: 0,
            },
        },
    };
    unsafe {
        if let Some((x, y)) = coords {
            SetCursorPos(x, y);
        }
        let inputs = [
            make_input(mouse_down_flag(button)),
            make_input(mouse_up_flag(button)),
        ];
        SendInput(2, inputs.as_ptr(), size_of::<INPUT>() as i32);
    }
}

/// Compute safe signed wheel delta (`±120 * notches`) without overflowing `i32`.
pub fn calc_wheel_delta(scroll_up: bool, clicks: u32) -> i32 {
    let max_notches = (i32::MAX as u32) / 120;
    let safe_notches = clicks.clamp(1, max_notches) as i32;
    if scroll_up {
        120 * safe_notches
    } else {
        -120 * safe_notches
    }
}

fn send_mouse_wheel(coords: (i32, i32), delta: i32) {
    send_mouse_flag(MOUSEEVENTF_WHEEL, Some(coords), delta as u32);
}

fn is_extended_vk(vk: u32) -> bool {
    matches!(
        vk,
        0x21..=0x28 | 0x2C..=0x2E | 0x6F | 0x90 | 0xA3 | 0xA5
    )
}

fn send_key_event(vk: u32, key_up: bool) {
    let mut flags = if key_up { KEYEVENTF_KEYUP } else { 0 };
    if is_extended_vk(vk) {
        flags |= KEYEVENTF_EXTENDEDKEY;
    }
    let scan = unsafe { MapVirtualKeyW(vk, 0) as u16 };
    let input = INPUT {
        r#type: INPUT_KEYBOARD,
        Anonymous: INPUT_0 {
            ki: KEYBDINPUT {
                wVk: vk as u16,
                wScan: scan,
                dwFlags: flags,
                time: 0,
                dwExtraInfo: 0,
            },
        },
    };
    unsafe {
        SendInput(1, &input, size_of::<INPUT>() as i32);
    }
}

/// Determine whether local time `now_mins` falls inside `[start_mins, end_mins)` (supports overnight).
pub fn is_in_schedule_window(now_mins: u16, start_mins: u16, end_mins: u16) -> bool {
    if start_mins == end_mins {
        return true;
    }
    if start_mins < end_mins {
        now_mins >= start_mins && now_mins < end_mins
    } else {
        now_mins >= start_mins || now_mins < end_mins
    }
}

struct SplitMix64(u64);

impl SplitMix64 {
    fn from_entropy() -> Self {
        let nanos = SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .map_or(0x9E37_79B9_7F4A_7C15, |d| d.as_nanos() as u64);
        let stack_addr = &nanos as *const u64 as u64;
        Self(nanos ^ stack_addr.rotate_left(17))
    }

    fn next_u64(&mut self) -> u64 {
        self.0 = self.0.wrapping_add(0x9E37_79B9_7F4A_7C15);
        let mut z = self.0;
        z = (z ^ (z >> 30)).wrapping_mul(0xBF58_476D_1CE4_E5B9);
        z = (z ^ (z >> 27)).wrapping_mul(0x94D0_49BB_1331_11EB);
        z ^ (z >> 31)
    }

    fn range_inclusive(&mut self, min: u64, max: u64) -> u64 {
        let (lo, hi) = if min <= max { (min, max) } else { (max, min) };
        let lo = lo.max(1);
        let hi = hi.max(lo);
        let span = hi - lo + 1;
        lo + (self.next_u64() % span)
    }

    fn range_signed(&mut self, min: i64, max: i64) -> i64 {
        let (lo, hi) = if min <= max { (min, max) } else { (max, min) };
        let span = (hi - lo) as u64 + 1;
        lo + (self.next_u64() % span) as i64
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn schedule_window_handles_daytime_and_overnight() {
        assert!(is_in_schedule_window(10 * 60, 9 * 60, 18 * 60));
        assert!(!is_in_schedule_window(18 * 60, 9 * 60, 18 * 60));
        assert!(!is_in_schedule_window(8 * 60, 9 * 60, 18 * 60));

        // Overnight: 23:00 -> 02:00
        assert!(is_in_schedule_window(23 * 60 + 30, 23 * 60, 2 * 60));
        assert!(is_in_schedule_window(60, 23 * 60, 2 * 60));
        assert!(!is_in_schedule_window(12 * 60, 23 * 60, 2 * 60));
    }

    #[test]
    fn controller_job_id_starts_at_zero_and_resets_on_stop() {
        let mut ctrl = ClickerController::new();
        assert_eq!(ctrl.active_job_id(), 0);
        assert!(!ctrl.is_running());
        ctrl.stop();
        assert_eq!(ctrl.active_job_id(), 0);
    }

    #[test]
    fn wheel_delta_clamps_without_overflow() {
        assert_eq!(calc_wheel_delta(true, 1), 120);
        assert_eq!(calc_wheel_delta(false, 5), -600);
        assert_eq!(calc_wheel_delta(true, 0), 120);
        assert!(calc_wheel_delta(true, u32::MAX) > 0);
        assert!(calc_wheel_delta(false, u32::MAX) < 0);
    }
}
