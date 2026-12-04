use std::fs;
use std::path::{Path, PathBuf};
use windows_sys::Win32::UI::Input::KeyboardAndMouse::{
    VK_CONTROL, VK_F6, VK_MENU, VK_SHIFT,
};

use crate::win_util::{format_hhmm, format_rgb_hex, parse_hhmm, parse_rgb_hex};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ActiveMode {
    Single,
    Multi,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum IntervalMode {
    Fixed,
    Random,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum MouseButton {
    Left,
    Right,
    Middle,
}

impl MouseButton {
    pub fn label(self) -> &'static str {
        match self {
            MouseButton::Left => "Left",
            MouseButton::Right => "Right",
            MouseButton::Middle => "Middle",
        }
    }

    pub fn as_str(self) -> &'static str {
        match self {
            MouseButton::Left => "left",
            MouseButton::Right => "right",
            MouseButton::Middle => "middle",
        }
    }

    pub fn parse(s: &str) -> Self {
        match s.trim().to_ascii_lowercase().as_str() {
            "right" => MouseButton::Right,
            "middle" => MouseButton::Middle,
            _ => MouseButton::Left,
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ClickType {
    Single,
    Double,
}

impl ClickType {
    pub fn as_str(self) -> &'static str {
        match self {
            ClickType::Single => "single",
            ClickType::Double => "double",
        }
    }

    pub fn parse(s: &str) -> Self {
        match s.trim().to_ascii_lowercase().as_str() {
            "double" => ClickType::Double,
            _ => ClickType::Single,
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum PointAction {
    Single,
    Double,
    Hold,
    Drag,
    ScrollUp,
    ScrollDown,
    KeyPress,
}

impl PointAction {
    pub fn label(self) -> &'static str {
        match self {
            PointAction::Single => "Single",
            PointAction::Double => "Double",
            PointAction::Hold => "Hold",
            PointAction::Drag => "Drag",
            PointAction::ScrollUp => "Scroll Up",
            PointAction::ScrollDown => "Scroll Dn",
            PointAction::KeyPress => "Key",
        }
    }

    pub fn as_str(self) -> &'static str {
        match self {
            PointAction::Single => "single",
            PointAction::Double => "double",
            PointAction::Hold => "hold",
            PointAction::Drag => "drag",
            PointAction::ScrollUp => "scroll_up",
            PointAction::ScrollDown => "scroll_down",
            PointAction::KeyPress => "key",
        }
    }

    pub fn parse(s: &str) -> Self {
        match s.trim().to_ascii_lowercase().as_str() {
            "double" => PointAction::Double,
            "hold" => PointAction::Hold,
            "drag" => PointAction::Drag,
            "scroll_up" => PointAction::ScrollUp,
            "scroll_down" => PointAction::ScrollDown,
            "key" => PointAction::KeyPress,
            _ => PointAction::Single,
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum RepeatMode {
    Times,
    UntilStopped,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum CursorMode {
    Current,
    Picked,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Modifier {
    Shift,
    Ctrl,
    Alt,
}

impl Modifier {
    pub fn vk(self) -> i32 {
        match self {
            Modifier::Shift => VK_SHIFT as i32,
            Modifier::Ctrl => VK_CONTROL as i32,
            Modifier::Alt => VK_MENU as i32,
        }
    }

    pub fn label(self) -> &'static str {
        match self {
            Modifier::Shift => "Shift",
            Modifier::Ctrl => "Ctrl",
            Modifier::Alt => "Alt",
        }
    }

    fn as_str(self) -> &'static str {
        match self {
            Modifier::Shift => "shift",
            Modifier::Ctrl => "ctrl",
            Modifier::Alt => "alt",
        }
    }

    fn parse(s: &str) -> Option<Self> {
        match s.trim().to_ascii_lowercase().as_str() {
            "shift" => Some(Modifier::Shift),
            "ctrl" | "control" => Some(Modifier::Ctrl),
            "alt" => Some(Modifier::Alt),
            _ => None,
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Hotkey {
    pub modifier: Option<Modifier>,
    pub vk: u32,
}

impl Default for Hotkey {
    fn default() -> Self {
        Self {
            modifier: None,
            vk: VK_F6 as u32,
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ColorCondition {
    Off,
    WaitUntilMatch,
    OnlyIfMatch,
    OnlyIfDifferent,
}

impl ColorCondition {
    pub fn as_str(self) -> &'static str {
        match self {
            ColorCondition::Off => "off",
            ColorCondition::WaitUntilMatch => "wait",
            ColorCondition::OnlyIfMatch => "match",
            ColorCondition::OnlyIfDifferent => "diff",
        }
    }

    pub fn parse(s: &str) -> Self {
        match s.trim().to_ascii_lowercase().as_str() {
            "wait" => ColorCondition::WaitUntilMatch,
            "match" => ColorCondition::OnlyIfMatch,
            "diff" => ColorCondition::OnlyIfDifferent,
            _ => ColorCondition::Off,
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct ColorTrigger {
    pub condition: ColorCondition,
    pub x: i32,
    pub y: i32,
    pub rgb: u32,
    pub tolerance: u8,
    pub timeout_ms: u64,
}

impl Default for ColorTrigger {
    fn default() -> Self {
        Self {
            condition: ColorCondition::Off,
            x: 0,
            y: 0,
            rgb: 0x00FF_FFFF,
            tolerance: 10,
            timeout_ms: 0,
        }
    }
}

impl ColorTrigger {
    fn format_ini(&self) -> String {
        format!(
            "{}:{}:{}:{}:{}:{}",
            self.condition.as_str(),
            self.x,
            self.y,
            format_rgb_hex(self.rgb),
            self.tolerance,
            self.timeout_ms
        )
    }

    fn parse_ini(raw: &str) -> Option<Self> {
        let parts: Vec<&str> = raw.split(':').collect();
        if parts.len() < 5 {
            return None;
        }
        let condition = ColorCondition::parse(parts[0]);
        let x = parts[1].trim().parse().ok()?;
        let y = parts[2].trim().parse().ok()?;
        let rgb = parse_rgb_hex(parts[3]).unwrap_or(0x00FF_FFFF);
        let tolerance = parts[4].trim().parse().unwrap_or(10);
        let timeout_ms = parts.get(5).and_then(|s| s.trim().parse().ok()).unwrap_or(0);
        Some(Self {
            condition,
            x,
            y,
            rgb,
            tolerance,
            timeout_ms,
        })
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum StartDelayMode {
    None,
    Fixed,
    Random,
}

impl StartDelayMode {
    fn as_str(self) -> &'static str {
        match self {
            StartDelayMode::None => "none",
            StartDelayMode::Fixed => "fixed",
            StartDelayMode::Random => "random",
        }
    }

    fn parse(s: &str) -> Self {
        match s.trim().to_ascii_lowercase().as_str() {
            "fixed" => StartDelayMode::Fixed,
            "random" => StartDelayMode::Random,
            _ => StartDelayMode::None,
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct StartDelayConfig {
    pub mode: StartDelayMode,
    pub secs_min: u32,
    pub secs_max: u32,
}

impl Default for StartDelayConfig {
    fn default() -> Self {
        Self {
            mode: StartDelayMode::None,
            secs_min: 3,
            secs_max: 5,
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum TimeLimitMode {
    None,
    FixedDuration,
    RandomDuration,
    Schedule,
    WorkPause,
}

impl TimeLimitMode {
    fn as_str(self) -> &'static str {
        match self {
            TimeLimitMode::None => "none",
            TimeLimitMode::FixedDuration => "fixed_dur",
            TimeLimitMode::RandomDuration => "rand_dur",
            TimeLimitMode::Schedule => "schedule",
            TimeLimitMode::WorkPause => "work_pause",
        }
    }

    fn parse(s: &str) -> Self {
        match s.trim().to_ascii_lowercase().as_str() {
            "fixed_dur" => TimeLimitMode::FixedDuration,
            "rand_dur" => TimeLimitMode::RandomDuration,
            "schedule" => TimeLimitMode::Schedule,
            "work_pause" => TimeLimitMode::WorkPause,
            _ => TimeLimitMode::None,
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum DurationUnit {
    Seconds,
    Minutes,
}

impl DurationUnit {
    pub fn factor_ms(self) -> u64 {
        match self {
            DurationUnit::Seconds => 1_000,
            DurationUnit::Minutes => 60_000,
        }
    }

    fn as_str(self) -> &'static str {
        match self {
            DurationUnit::Seconds => "s",
            DurationUnit::Minutes => "m",
        }
    }

    fn parse(s: &str) -> Self {
        match s.trim().to_ascii_lowercase().as_str() {
            "m" | "min" | "mins" => DurationUnit::Minutes,
            _ => DurationUnit::Seconds,
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct TimeLimitConfig {
    pub mode: TimeLimitMode,
    pub dur_min: u32,
    pub dur_max: u32,
    pub dur_unit: DurationUnit,
    pub sched_start_mins: u16,
    pub sched_end_mins: u16,
    pub work_secs: u32,
    pub pause_secs: u32,
}

impl Default for TimeLimitConfig {
    fn default() -> Self {
        Self {
            mode: TimeLimitMode::None,
            dur_min: 60,
            dur_max: 120,
            dur_unit: DurationUnit::Seconds,
            sched_start_mins: 9 * 60,
            sched_end_mins: 18 * 60,
            work_secs: 60,
            pause_secs: 15,
        }
    }
}

impl TimeLimitConfig {
    fn format_ini(&self) -> String {
        format!(
            "{},{},{},{},{},{},{},{}",
            self.mode.as_str(),
            self.dur_min,
            self.dur_max,
            self.dur_unit.as_str(),
            format_hhmm(self.sched_start_mins),
            format_hhmm(self.sched_end_mins),
            self.work_secs,
            self.pause_secs,
        )
    }

    fn parse_ini(raw: &str) -> Option<Self> {
        let p: Vec<&str> = raw.split(',').collect();
        if p.len() < 8 {
            return None;
        }
        Some(Self {
            mode: TimeLimitMode::parse(p[0]),
            dur_min: p[1].trim().parse().unwrap_or(60),
            dur_max: p[2].trim().parse().unwrap_or(120),
            dur_unit: DurationUnit::parse(p[3]),
            sched_start_mins: parse_hhmm(p[4]).unwrap_or(9 * 60),
            sched_end_mins: parse_hhmm(p[5]).unwrap_or(18 * 60),
            work_secs: p[6].trim().parse().unwrap_or(60),
            pause_secs: p[7].trim().parse().unwrap_or(15),
        })
    }
}

#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct WindowBinding {
    pub enabled: bool,
    pub title: String,
    pub class_name: String,
    pub exe_name: String,
    pub hwnd_raw: isize,
}

impl WindowBinding {
    pub fn display_label(&self) -> String {
        if self.exe_name.is_empty() && self.title.is_empty() && self.class_name.is_empty() {
            return "(no window bound)".to_string();
        }
        if !self.exe_name.is_empty() && !self.title.is_empty() {
            format!("{} [{}]", self.title, self.exe_name)
        } else if !self.title.is_empty() {
            self.title.clone()
        } else if !self.exe_name.is_empty() {
            self.exe_name.clone()
        } else {
            self.class_name.clone()
        }
    }

    fn format_ini(&self) -> String {
        let clean = |s: &str| s.replace(['|', '\r', '\n'], " ");
        format!(
            "{}|{}|{}|{}",
            self.enabled,
            clean(&self.exe_name),
            clean(&self.class_name),
            clean(&self.title),
        )
    }

    fn parse_ini(raw: &str) -> Option<Self> {
        let p: Vec<&str> = raw.splitn(4, '|').collect();
        if p.len() < 4 {
            return None;
        }
        let enabled = parse_bool(p[0]);
        Some(Self {
            enabled,
            exe_name: p[1].trim().to_string(),
            class_name: p[2].trim().to_string(),
            title: p[3].trim().to_string(),
            hwnd_raw: 0,
        })
    }
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ClickPoint {
    pub enabled: bool,
    pub x: i32,
    pub y: i32,
    pub x2: i32,
    pub y2: i32,
    pub action: PointAction,
    pub button: MouseButton,
    pub key_vk: u32,
    pub hold_ms: u64,
    pub clicks: u32,
    pub delay_ms: u64,
    pub random_delay: bool,
    pub delay_max_ms: u64,
    pub color: ColorTrigger,
}

impl Default for ClickPoint {
    fn default() -> Self {
        Self {
            enabled: true,
            x: 0,
            y: 0,
            x2: 0,
            y2: 0,
            action: PointAction::Single,
            button: MouseButton::Left,
            key_vk: 0x20, // VK_SPACE
            hold_ms: 250,
            clicks: 1,
            delay_ms: 100,
            random_delay: false,
            delay_max_ms: 200,
            color: ColorTrigger::default(),
        }
    }
}

impl ClickPoint {
    fn format_ini_value(&self) -> String {
        format!(
            "{},{},{},{},{},{},{},{},{},{},{},{},{},{},{}",
            self.x,
            self.y,
            self.button.as_str(),
            self.action.as_str(),
            self.clicks.max(1),
            self.delay_ms.max(1),
            self.random_delay,
            self.delay_max_ms.max(1),
            self.enabled,
            self.x2,
            self.y2,
            self.hold_ms.max(1),
            self.key_vk,
            self.color.format_ini(),
            "",
        )
        .trim_end_matches(',')
        .to_string()
    }

    fn parse_ini_value(raw: &str) -> Option<Self> {
        let parts: Vec<&str> = raw.split(',').collect();
        if parts.len() < 6 {
            return None;
        }
        let x = parts[0].trim().parse::<i32>().ok()?;
        let y = parts[1].trim().parse::<i32>().ok()?;
        let button = MouseButton::parse(parts[2]);
        let action = PointAction::parse(parts[3]);
        let clicks = parts[4].trim().parse::<u32>().ok()?.max(1);
        let delay_ms = parts[5].trim().parse::<u64>().ok()?.max(1);
        let random_delay = parts.get(6).is_some_and(|s| parse_bool(s));
        let delay_max_ms = parts
            .get(7)
            .and_then(|s| s.trim().parse::<u64>().ok())
            .unwrap_or(delay_ms)
            .max(1);
        let enabled = parts.get(8).map_or(true, |s| parse_bool(s));
        let x2 = parts.get(9).and_then(|s| s.trim().parse().ok()).unwrap_or(0);
        let y2 = parts.get(10).and_then(|s| s.trim().parse().ok()).unwrap_or(0);
        let hold_ms = parts
            .get(11)
            .and_then(|s| s.trim().parse::<u64>().ok())
            .unwrap_or(250)
            .max(1);
        let key_vk = parts
            .get(12)
            .and_then(|s| s.trim().parse::<u32>().ok())
            .unwrap_or(0x20);
        let color = parts
            .get(13)
            .and_then(|s| ColorTrigger::parse_ini(s))
            .unwrap_or_default();

        Some(Self {
            enabled,
            x,
            y,
            x2,
            y2,
            action,
            button,
            key_vk,
            hold_ms,
            clicks,
            delay_ms,
            random_delay,
            delay_max_ms,
            color,
        })
    }
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct SingleAdvancedConfig {
    pub expanded: bool,
    pub hold_to_click: bool,
    pub offset_enabled: bool,
    pub offset_px: u32,
    pub color: ColorTrigger,
    pub start_delay: StartDelayConfig,
    pub time_limit: TimeLimitConfig,
}

impl Default for SingleAdvancedConfig {
    fn default() -> Self {
        Self {
            expanded: false,
            hold_to_click: false,
            offset_enabled: false,
            offset_px: 5,
            color: ColorTrigger::default(),
            start_delay: StartDelayConfig::default(),
            time_limit: TimeLimitConfig::default(),
        }
    }
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct MultiAdvancedConfig {
    pub expanded: bool,
    pub window_binding: WindowBinding,
    pub start_delay: StartDelayConfig,
    pub time_limit: TimeLimitConfig,
}

impl Default for MultiAdvancedConfig {
    fn default() -> Self {
        Self {
            expanded: false,
            window_binding: WindowBinding::default(),
            start_delay: StartDelayConfig::default(),
            time_limit: TimeLimitConfig::default(),
        }
    }
}

#[derive(Clone, Debug)]
pub struct AppConfig {
    pub active_mode: ActiveMode,
    pub interval_mode: IntervalMode,
    pub hours: u32,
    pub mins: u32,
    pub secs: u32,
    pub millis: u32,
    pub rand_min_ms: u32,
    pub rand_max_ms: u32,
    pub mouse_button: MouseButton,
    pub click_type: ClickType,
    pub repeat_mode: RepeatMode,
    pub repeat_times: u32,
    pub cursor_mode: CursorMode,
    pub x: i32,
    pub y: i32,
    pub single_adv: SingleAdvancedConfig,
    pub multi_repeat_mode: RepeatMode,
    pub multi_repeat_times: u32,
    pub points: Vec<ClickPoint>,
    pub multi_adv: MultiAdvancedConfig,
    pub minimize_to_tray: bool,
    pub hotkey: Hotkey,
    pub topmost: bool,
}

impl Default for AppConfig {
    fn default() -> Self {
        Self {
            active_mode: ActiveMode::Single,
            interval_mode: IntervalMode::Fixed,
            hours: 0,
            mins: 0,
            secs: 0,
            millis: 100,
            rand_min_ms: 100,
            rand_max_ms: 200,
            mouse_button: MouseButton::Left,
            click_type: ClickType::Single,
            repeat_mode: RepeatMode::UntilStopped,
            repeat_times: 1,
            cursor_mode: CursorMode::Current,
            x: 0,
            y: 0,
            single_adv: SingleAdvancedConfig::default(),
            multi_repeat_mode: RepeatMode::UntilStopped,
            multi_repeat_times: 1,
            points: Vec::new(),
            multi_adv: MultiAdvancedConfig::default(),
            minimize_to_tray: false,
            hotkey: Hotkey::default(),
            topmost: true,
        }
    }
}

fn parse_bool(s: &str) -> bool {
    matches!(
        s.trim().to_ascii_lowercase().as_str(),
        "1" | "true" | "yes" | "on"
    )
}

fn format_start_delay(sd: &StartDelayConfig) -> String {
    format!("{},{},{}", sd.mode.as_str(), sd.secs_min, sd.secs_max)
}

fn parse_start_delay(raw: &str) -> Option<StartDelayConfig> {
    let p: Vec<&str> = raw.split(',').collect();
    if p.len() < 3 {
        return None;
    }
    Some(StartDelayConfig {
        mode: StartDelayMode::parse(p[0]),
        secs_min: p[1].trim().parse().unwrap_or(3),
        secs_max: p[2].trim().parse().unwrap_or(5),
    })
}

impl AppConfig {
    /// Locate `config.ini` next to the executable without ever creating it automatically.
    pub fn config_path() -> Option<PathBuf> {
        std::env::current_exe()
            .ok()
            .and_then(|p| p.parent().map(|dir| dir.join("config.ini")))
    }

    /// Load settings from `config.ini` only if the user already created that file.
    pub fn load_if_exists() -> Self {
        match Self::config_path() {
            Some(path) => Self::load_from_path(&path),
            None => Self::default(),
        }
    }

    pub fn load_from_path(path: &Path) -> Self {
        let mut cfg = Self::default();
        if !path.is_file() {
            return cfg;
        }
        let Ok(raw) = fs::read_to_string(path) else {
            return cfg;
        };
        cfg.apply_ini(&raw);
        cfg
    }

    fn apply_ini(&mut self, raw: &str) {
        let mut indexed_points: Vec<(usize, ClickPoint)> = Vec::new();
        for line in raw.lines() {
            let trimmed = line.trim();
            if trimmed.is_empty()
                || trimmed.starts_with('#')
                || trimmed.starts_with(';')
                || trimmed.starts_with('[')
            {
                continue;
            }
            let Some((k, v)) = trimmed.split_once('=') else {
                continue;
            };
            let key = k.trim().to_ascii_lowercase();
            let val = v.trim();
            if let Some(idx_str) = key.strip_prefix("point_") {
                if let (Ok(idx), Some(pt)) =
                    (idx_str.parse::<usize>(), ClickPoint::parse_ini_value(val))
                {
                    indexed_points.push((idx, pt));
                }
                continue;
            }
            match key.as_str() {
                "active_mode" => {
                    self.active_mode = match val.to_ascii_lowercase().as_str() {
                        "multi" => ActiveMode::Multi,
                        _ => ActiveMode::Single,
                    };
                }
                "interval_mode" => {
                    self.interval_mode = match val.to_ascii_lowercase().as_str() {
                        "random" => IntervalMode::Random,
                        _ => IntervalMode::Fixed,
                    };
                }
                "hours" => {
                    if let Ok(n) = val.parse() {
                        self.hours = n;
                    }
                }
                "mins" => {
                    if let Ok(n) = val.parse() {
                        self.mins = n;
                    }
                }
                "secs" => {
                    if let Ok(n) = val.parse() {
                        self.secs = n;
                    }
                }
                "millis" => {
                    if let Ok(n) = val.parse() {
                        self.millis = n;
                    }
                }
                "rand_min_ms" => {
                    if let Ok(n) = val.parse::<u32>() {
                        self.rand_min_ms = n.max(1);
                    }
                }
                "rand_max_ms" => {
                    if let Ok(n) = val.parse::<u32>() {
                        self.rand_max_ms = n.max(1);
                    }
                }
                "mouse_button" => self.mouse_button = MouseButton::parse(val),
                "click_type" => self.click_type = ClickType::parse(val),
                "repeat_mode" => {
                    self.repeat_mode = match val.to_ascii_lowercase().as_str() {
                        "times" => RepeatMode::Times,
                        _ => RepeatMode::UntilStopped,
                    };
                }
                "repeat_times" => {
                    if let Ok(n) = val.parse::<u32>() {
                        self.repeat_times = n.max(1);
                    }
                }
                "cursor_mode" => {
                    self.cursor_mode = match val.to_ascii_lowercase().as_str() {
                        "picked" => CursorMode::Picked,
                        _ => CursorMode::Current,
                    };
                }
                "x" => {
                    if let Ok(n) = val.parse() {
                        self.x = n;
                    }
                }
                "y" => {
                    if let Ok(n) = val.parse() {
                        self.y = n;
                    }
                }
                "single_adv_expanded" => self.single_adv.expanded = parse_bool(val),
                "single_hold_to_click" => self.single_adv.hold_to_click = parse_bool(val),
                "single_offset_enabled" => self.single_adv.offset_enabled = parse_bool(val),
                "single_offset_px" => {
                    if let Ok(n) = val.parse() {
                        self.single_adv.offset_px = n;
                    }
                }
                "single_color" => {
                    if let Some(c) = ColorTrigger::parse_ini(val) {
                        self.single_adv.color = c;
                    }
                }
                "single_start_delay" => {
                    if let Some(sd) = parse_start_delay(val) {
                        self.single_adv.start_delay = sd;
                    }
                }
                "single_time_limit" => {
                    if let Some(tl) = TimeLimitConfig::parse_ini(val) {
                        self.single_adv.time_limit = tl;
                    }
                }
                "multi_repeat_mode" => {
                    self.multi_repeat_mode = match val.to_ascii_lowercase().as_str() {
                        "times" => RepeatMode::Times,
                        _ => RepeatMode::UntilStopped,
                    };
                }
                "multi_repeat_times" => {
                    if let Ok(n) = val.parse::<u32>() {
                        self.multi_repeat_times = n.max(1);
                    }
                }
                "multi_adv_expanded" => self.multi_adv.expanded = parse_bool(val),
                "multi_window" => {
                    if let Some(wb) = WindowBinding::parse_ini(val) {
                        self.multi_adv.window_binding = wb;
                    }
                }
                "multi_start_delay" => {
                    if let Some(sd) = parse_start_delay(val) {
                        self.multi_adv.start_delay = sd;
                    }
                }
                "multi_time_limit" => {
                    if let Some(tl) = TimeLimitConfig::parse_ini(val) {
                        self.multi_adv.time_limit = tl;
                    }
                }
                "minimize_to_tray" => self.minimize_to_tray = parse_bool(val),
                "hotkey_mod" => self.hotkey.modifier = Modifier::parse(val),
                "hotkey_vk" => {
                    if let Ok(vk) = val.parse::<u32>() {
                        if vk > 0 && vk <= 0xFE {
                            self.hotkey.vk = vk;
                        }
                    }
                }
                "topmost" => self.topmost = parse_bool(val),
                _ => {}
            }
        }
        if !indexed_points.is_empty() {
            indexed_points.sort_by_key(|(idx, _)| *idx);
            self.points = indexed_points.into_iter().map(|(_, pt)| pt).collect();
        }
    }

    /// Persist settings only if the user already created `config.ini` next to the `.exe`.
    pub fn save_if_exists(&self) {
        if let Some(path) = Self::config_path() {
            self.save_to_path_if_exists(&path);
        }
    }

    pub fn save_to_path_if_exists(&self, path: &Path) {
        if !path.is_file() {
            return;
        }
        let active_mode = match self.active_mode {
            ActiveMode::Single => "single",
            ActiveMode::Multi => "multi",
        };
        let interval_mode = match self.interval_mode {
            IntervalMode::Fixed => "fixed",
            IntervalMode::Random => "random",
        };
        let repeat_mode = match self.repeat_mode {
            RepeatMode::Times => "times",
            RepeatMode::UntilStopped => "until_stopped",
        };
        let cursor_mode = match self.cursor_mode {
            CursorMode::Current => "current",
            CursorMode::Picked => "picked",
        };
        let multi_repeat_mode = match self.multi_repeat_mode {
            RepeatMode::Times => "times",
            RepeatMode::UntilStopped => "until_stopped",
        };
        let hotkey_mod = self.hotkey.modifier.map_or("none", |m| m.as_str());

        let mut content = format!(
            "# Stukach configuration (auto-saved because this file exists)\n\
             active_mode={active_mode}\n\
             interval_mode={interval_mode}\n\
             hours={}\n\
             mins={}\n\
             secs={}\n\
             millis={}\n\
             rand_min_ms={}\n\
             rand_max_ms={}\n\
             mouse_button={}\n\
             click_type={}\n\
             repeat_mode={repeat_mode}\n\
             repeat_times={}\n\
             cursor_mode={cursor_mode}\n\
             x={}\n\
             y={}\n\
             single_adv_expanded={}\n\
             single_hold_to_click={}\n\
             single_offset_enabled={}\n\
             single_offset_px={}\n\
             single_color={}\n\
             single_start_delay={}\n\
             single_time_limit={}\n\
             multi_repeat_mode={multi_repeat_mode}\n\
             multi_repeat_times={}\n\
             multi_adv_expanded={}\n\
             multi_window={}\n\
             multi_start_delay={}\n\
             multi_time_limit={}\n\
             minimize_to_tray={}\n\
             hotkey_mod={hotkey_mod}\n\
             hotkey_vk={}\n\
             topmost={}\n",
            self.hours,
            self.mins,
            self.secs,
            self.millis,
            self.rand_min_ms,
            self.rand_max_ms,
            self.mouse_button.as_str(),
            self.click_type.as_str(),
            self.repeat_times,
            self.x,
            self.y,
            self.single_adv.expanded,
            self.single_adv.hold_to_click,
            self.single_adv.offset_enabled,
            self.single_adv.offset_px,
            self.single_adv.color.format_ini(),
            format_start_delay(&self.single_adv.start_delay),
            self.single_adv.time_limit.format_ini(),
            self.multi_repeat_times,
            self.multi_adv.expanded,
            self.multi_adv.window_binding.format_ini(),
            format_start_delay(&self.multi_adv.start_delay),
            self.multi_adv.time_limit.format_ini(),
            self.minimize_to_tray,
            self.hotkey.vk,
            self.topmost,
        );
        for (i, pt) in self.points.iter().enumerate() {
            content.push_str(&format!("point_{i}={}\n", pt.format_ini_value()));
        }
        let _ = fs::write(path, content);
    }

    /// Save the Multi-Point sequence, cycle repeat, window binding, and multi timing to a file.
    pub fn save_multipoint_profile(&self, path: &Path) -> Result<(), String> {
        let multi_repeat_mode = match self.multi_repeat_mode {
            RepeatMode::Times => "times",
            RepeatMode::UntilStopped => "until_stopped",
        };
        let mut content = format!(
            "# Stukach Multi-Point profile\n\
             multi_repeat_mode={multi_repeat_mode}\n\
             multi_repeat_times={}\n\
             multi_window={}\n\
             multi_start_delay={}\n\
             multi_time_limit={}\n",
            self.multi_repeat_times.max(1),
            self.multi_adv.window_binding.format_ini(),
            format_start_delay(&self.multi_adv.start_delay),
            self.multi_adv.time_limit.format_ini(),
        );
        for (i, pt) in self.points.iter().enumerate() {
            content.push_str(&format!("point_{i}={}\n", pt.format_ini_value()));
        }
        fs::write(path, content).map_err(|e| format!("Failed to save profile: {e}"))
    }

    /// Load a Multi-Point sequence without touching Single Point or global hotkey/topmost settings.
    pub fn load_multipoint_profile(&mut self, path: &Path) -> Result<(), String> {
        let raw = fs::read_to_string(path).map_err(|e| format!("Failed to read profile: {e}"))?;
        let mut temp = Self::default();
        temp.multi_repeat_mode = self.multi_repeat_mode;
        temp.multi_repeat_times = self.multi_repeat_times;
        temp.multi_adv = self.multi_adv.clone();
        temp.apply_ini(&raw);

        if temp.points.is_empty() {
            return Err("No valid points found in the selected profile file.".to_string());
        }

        self.multi_repeat_mode = temp.multi_repeat_mode;
        self.multi_repeat_times = temp.multi_repeat_times;
        self.multi_adv.window_binding = temp.multi_adv.window_binding;
        self.multi_adv.start_delay = temp.multi_adv.start_delay;
        self.multi_adv.time_limit = temp.multi_adv.time_limit;
        self.points = temp.points;
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn does_not_create_config_if_missing() {
        let path = std::env::temp_dir().join("stukach_nonexistent_config.ini");
        let _ = fs::remove_file(&path);

        let cfg = AppConfig::load_from_path(&path);
        assert_eq!(cfg.millis, 100);
        assert_eq!(cfg.rand_min_ms, 100);
        assert_eq!(cfg.rand_max_ms, 200);
        assert!(cfg.topmost);

        cfg.save_to_path_if_exists(&path);
        assert!(!path.exists(), "config.ini must not be auto-created");
    }

    #[test]
    fn round_trips_single_and_multi_advanced_when_config_exists() {
        let path = std::env::temp_dir().join("stukach_existing_config.ini");
        fs::write(&path, "").expect("create empty opt-in config");

        let mut cfg = AppConfig::default();
        cfg.active_mode = ActiveMode::Multi;
        cfg.interval_mode = IntervalMode::Random;
        cfg.rand_min_ms = 75;
        cfg.rand_max_ms = 250;
        cfg.mouse_button = MouseButton::Right;
        cfg.click_type = ClickType::Double;
        cfg.repeat_mode = RepeatMode::Times;
        cfg.repeat_times = 12;
        cfg.cursor_mode = CursorMode::Picked;
        cfg.x = -320;
        cfg.y = 450;
        cfg.single_adv = SingleAdvancedConfig {
            expanded: true,
            hold_to_click: true,
            offset_enabled: true,
            offset_px: 8,
            color: ColorTrigger {
                condition: ColorCondition::WaitUntilMatch,
                x: 100,
                y: 200,
                rgb: 0x0012_AB34,
                tolerance: 15,
                timeout_ms: 5000,
            },
            start_delay: StartDelayConfig {
                mode: StartDelayMode::Random,
                secs_min: 2,
                secs_max: 6,
            },
            time_limit: TimeLimitConfig {
                mode: TimeLimitMode::Schedule,
                dur_min: 10,
                dur_max: 20,
                dur_unit: DurationUnit::Minutes,
                sched_start_mins: 14 * 60 + 15,
                sched_end_mins: 16 * 60 + 45,
                work_secs: 90,
                pause_secs: 30,
            },
        };
        cfg.multi_repeat_mode = RepeatMode::Times;
        cfg.multi_repeat_times = 5;
        cfg.multi_adv = MultiAdvancedConfig {
            expanded: true,
            window_binding: WindowBinding {
                enabled: true,
                title: "My Game".to_string(),
                class_name: "GameWnd".to_string(),
                exe_name: "game.exe".to_string(),
                hwnd_raw: 0,
            },
            start_delay: StartDelayConfig {
                mode: StartDelayMode::Fixed,
                secs_min: 3,
                secs_max: 3,
            },
            time_limit: TimeLimitConfig {
                mode: TimeLimitMode::WorkPause,
                dur_min: 5,
                dur_max: 10,
                dur_unit: DurationUnit::Minutes,
                sched_start_mins: 540,
                sched_end_mins: 1080,
                work_secs: 120,
                pause_secs: 45,
            },
        };
        cfg.points = vec![
            ClickPoint {
                enabled: false,
                x: 120,
                y: 240,
                x2: 300,
                y2: 400,
                action: PointAction::Drag,
                button: MouseButton::Left,
                key_vk: 0x20,
                hold_ms: 450,
                clicks: 1,
                delay_ms: 150,
                random_delay: true,
                delay_max_ms: 300,
                color: ColorTrigger {
                    condition: ColorCondition::OnlyIfMatch,
                    x: 120,
                    y: 240,
                    rgb: 0x00FF_0088,
                    tolerance: 12,
                    timeout_ms: 2000,
                },
            },
            ClickPoint {
                enabled: true,
                x: -40,
                y: 800,
                x2: 0,
                y2: 0,
                action: PointAction::KeyPress,
                button: MouseButton::Middle,
                key_vk: 0x45,
                hold_ms: 50,
                clicks: 2,
                delay_ms: 500,
                random_delay: false,
                delay_max_ms: 500,
                color: ColorTrigger::default(),
            },
        ];
        cfg.minimize_to_tray = true;
        cfg.hotkey = Hotkey {
            modifier: Some(Modifier::Ctrl),
            vk: 0x47,
        };
        cfg.topmost = false;

        cfg.save_to_path_if_exists(&path);
        let loaded = AppConfig::load_from_path(&path);
        let _ = fs::remove_file(&path);

        assert_eq!(loaded.active_mode, ActiveMode::Multi);
        assert_eq!(loaded.rand_min_ms, 75);
        assert_eq!(loaded.rand_max_ms, 250);
        assert_eq!(loaded.single_adv, cfg.single_adv);
        assert_eq!(loaded.multi_adv, cfg.multi_adv);
        assert_eq!(loaded.points, cfg.points);
        assert!(loaded.minimize_to_tray);
        assert!(!loaded.topmost);
    }

    #[test]
    fn multipoint_profile_save_and_load_preserves_other_settings() {
        let path = std::env::temp_dir().join("stukach_profile_test.ini");
        let _ = fs::remove_file(&path);

        let mut src = AppConfig::default();
        src.multi_repeat_mode = RepeatMode::Times;
        src.multi_repeat_times = 7;
        src.points = vec![ClickPoint {
            enabled: true,
            x: 640,
            y: 360,
            action: PointAction::Hold,
            button: MouseButton::Right,
            hold_ms: 350,
            clicks: 3,
            delay_ms: 80,
            random_delay: true,
            delay_max_ms: 160,
            ..ClickPoint::default()
        }];
        src.save_multipoint_profile(&path).expect("save profile");

        let mut dst = AppConfig::default();
        dst.hotkey = Hotkey {
            modifier: Some(Modifier::Alt),
            vk: 0x77,
        };
        dst.topmost = false;
        dst.load_multipoint_profile(&path).expect("load profile");
        let _ = fs::remove_file(&path);

        assert_eq!(dst.points, src.points);
        assert_eq!(dst.multi_repeat_mode, RepeatMode::Times);
        assert_eq!(dst.multi_repeat_times, 7);
        assert_eq!(dst.hotkey.vk, 0x77);
        assert!(!dst.topmost);
    }
}
