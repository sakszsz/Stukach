use std::fs;
use std::path::{Path, PathBuf};
use windows_sys::Win32::UI::Input::KeyboardAndMouse::{
    VK_CONTROL, VK_F6, VK_F7, VK_MENU, VK_SHIFT,
};

use crate::clicker::{ClickJob, MultiClickJob, SingleClickJob};
use crate::win_util::{format_hhmm, format_rgb_hex, parse_hhmm, parse_rgb_hex};

pub const KEY_MOD_CTRL: u8 = 0x01;
pub const KEY_MOD_SHIFT: u8 = 0x02;
pub const KEY_MOD_ALT: u8 = 0x04;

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

pub fn format_hotkey_ini(hk: Option<Hotkey>) -> String {
    match hk {
        None => "none".to_string(),
        Some(h) => format!("{}:{}", h.modifier.map_or("none", |m| m.as_str()), h.vk),
    }
}

pub fn parse_hotkey_ini(raw: &str) -> Option<Option<Hotkey>> {
    let t = raw.trim();
    if t.eq_ignore_ascii_case("none") || t.is_empty() {
        return Some(None);
    }
    let (m_str, vk_str) = t.split_once(':')?;
    let vk = vk_str.trim().parse::<u32>().ok()?;
    if vk == 0 || vk > 0xFE {
        return None;
    }
    Some(Some(Hotkey {
        modifier: Modifier::parse(m_str),
        vk,
    }))
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum SwitchBindMode {
    DirectSwitch,
    RequireStopFirst,
}

impl SwitchBindMode {
    pub fn as_str(self) -> &'static str {
        match self {
            SwitchBindMode::DirectSwitch => "direct",
            SwitchBindMode::RequireStopFirst => "stop_first",
        }
    }

    pub fn parse(s: &str) -> Self {
        match s.trim().to_ascii_lowercase().as_str() {
            "stop_first" | "stopfirst" => SwitchBindMode::RequireStopFirst,
            _ => SwitchBindMode::DirectSwitch,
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
    pub key_mods: u8,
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
            key_mods: 0,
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
            self.key_mods & 0x07,
        )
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
        let enabled = parts.get(8).is_none_or(|s| parse_bool(s));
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
        let key_mods = parts
            .get(14)
            .and_then(|s| s.trim().parse::<u8>().ok())
            .unwrap_or(0)
            & 0x07;

        Some(Self {
            enabled,
            x,
            y,
            x2,
            y2,
            action,
            button,
            key_vk,
            key_mods,
            hold_ms,
            clicks,
            delay_ms,
            random_delay,
            delay_max_ms,
            color,
        })
    }
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct ProfileBlocks {
    // Single Point
    pub interval: bool,
    pub options: bool,
    pub repeat: bool,
    pub cursor: bool,
    pub behavior: bool,
    pub single_color: bool,
    // Multi-Point
    pub points: bool,
    pub point_color: bool,
    pub window_binding: bool,
    pub cycles: bool,
    // Universal
    pub start_delay: bool,
    pub time_limit: bool,
    pub tray: bool,
}

impl ProfileBlocks {
    pub fn single_default() -> Self {
        Self {
            interval: true,
            options: true,
            repeat: true,
            cursor: true,
            behavior: true,
            single_color: true,
            points: false,
            point_color: false,
            window_binding: false,
            cycles: false,
            start_delay: true,
            time_limit: true,
            tray: true,
        }
    }

    pub fn multi_default() -> Self {
        Self {
            interval: false,
            options: false,
            repeat: false,
            cursor: false,
            behavior: false,
            single_color: false,
            points: true,
            point_color: true,
            window_binding: true,
            cycles: true,
            start_delay: true,
            time_limit: true,
            tray: true,
        }
    }

    pub fn none() -> Self {
        Self::default()
    }

    pub fn has_any_single(&self) -> bool {
        self.interval
            || self.options
            || self.repeat
            || self.cursor
            || self.behavior
            || self.single_color
    }

    pub fn has_any_multi(&self) -> bool {
        self.points || self.point_color || self.window_binding || self.cycles
    }

    pub fn clear_single(&mut self) {
        self.interval = false;
        self.options = false;
        self.repeat = false;
        self.cursor = false;
        self.behavior = false;
        self.single_color = false;
    }

    pub fn clear_multi(&mut self) {
        self.points = false;
        self.point_color = false;
        self.window_binding = false;
        self.cycles = false;
    }

    /// Keep Single Point and Multi-Point block groups mutually exclusive.
    pub fn normalize(&mut self) {
        if self.has_any_multi() {
            self.clear_single();
        }
    }

    pub fn format_ini(&self) -> String {
        let pairs = [
            (self.interval, "interval"),
            (self.options, "options"),
            (self.repeat, "repeat"),
            (self.cursor, "cursor"),
            (self.behavior, "behavior"),
            (self.single_color, "single_color"),
            (self.points, "points"),
            (self.point_color, "point_color"),
            (self.window_binding, "window_binding"),
            (self.cycles, "cycles"),
            (self.start_delay, "start_delay"),
            (self.time_limit, "time_limit"),
            (self.tray, "tray"),
        ];
        pairs
            .into_iter()
            .filter_map(|(on, key)| if on { Some(key) } else { None })
            .collect::<Vec<_>>()
            .join(",")
    }

    pub fn parse_ini(raw: &str) -> Self {
        let mut out = Self::none();
        for tok in raw.split(',') {
            match tok.trim().to_ascii_lowercase().as_str() {
                "interval" => out.interval = true,
                "options" => out.options = true,
                "repeat" => out.repeat = true,
                "cursor" => out.cursor = true,
                "behavior" => out.behavior = true,
                "single_color" => out.single_color = true,
                "points" => out.points = true,
                "point_color" => out.point_color = true,
                "window_binding" => out.window_binding = true,
                "cycles" => out.cycles = true,
                "start_delay" => out.start_delay = true,
                "time_limit" => out.time_limit = true,
                "tray" => out.tray = true,
                _ => {}
            }
        }
        out.normalize();
        out
    }
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ProfileConfig {
    pub name: String,
    pub hotkey: Option<Hotkey>,
    pub has_advanced_toggle: bool,
    pub adv_expanded: bool,
    pub blocks: ProfileBlocks,

    // Single Point settings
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
    pub hold_to_click: bool,
    pub offset_enabled: bool,
    pub offset_px: u32,
    pub single_color: ColorTrigger,

    // Multi-Point settings
    pub multi_repeat_mode: RepeatMode,
    pub multi_repeat_times: u32,
    pub points: Vec<ClickPoint>,
    pub window_binding: WindowBinding,

    // Universal settings
    pub start_delay: StartDelayConfig,
    pub time_limit: TimeLimitConfig,
    pub minimize_to_tray: bool,
}

impl Default for ProfileConfig {
    fn default() -> Self {
        Self {
            name: "Profile".to_string(),
            hotkey: None,
            has_advanced_toggle: false,
            adv_expanded: false,
            blocks: ProfileBlocks::single_default(),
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
            hold_to_click: false,
            offset_enabled: false,
            offset_px: 5,
            single_color: ColorTrigger::default(),
            multi_repeat_mode: RepeatMode::UntilStopped,
            multi_repeat_times: 1,
            points: Vec::new(),
            window_binding: WindowBinding::default(),
            start_delay: StartDelayConfig::default(),
            time_limit: TimeLimitConfig::default(),
            minimize_to_tray: false,
        }
    }
}

impl ProfileConfig {
    pub fn default_single() -> Self {
        Self {
            name: "Single Point".to_string(),
            hotkey: Some(Hotkey::default()),
            has_advanced_toggle: true,
            adv_expanded: false,
            blocks: ProfileBlocks::single_default(),
            ..Self::default()
        }
    }

    pub fn default_multi() -> Self {
        Self {
            name: "Multi-Point".to_string(),
            hotkey: None,
            has_advanced_toggle: true,
            adv_expanded: false,
            blocks: ProfileBlocks::multi_default(),
            ..Self::default()
        }
    }

    pub fn new_custom(name: String) -> Self {
        Self {
            name,
            hotkey: None,
            has_advanced_toggle: false,
            adv_expanded: true,
            blocks: ProfileBlocks::none(),
            ..Self::default()
        }
    }

    pub fn show_advanced(&self) -> bool {
        !self.has_advanced_toggle || self.adv_expanded
    }

    pub fn is_hold_mode_active(&self) -> bool {
        self.blocks.behavior && self.show_advanced() && self.hold_to_click && !self.blocks.points
    }

    /// Check whether any mandatory block for this profile's mode is missing.
    pub fn missing_required_blocks(&self) -> Option<String> {
        let has_multi = self.blocks.has_any_multi();
        if has_multi && !self.blocks.points {
            return Some("points list & actions".to_string());
        }
        if !has_multi {
            let mut missing = Vec::new();
            if !self.blocks.interval {
                missing.push("click interval");
            }
            if !self.blocks.options {
                missing.push("click options");
            }
            if !missing.is_empty() {
                return Some(missing.join(", "));
            }
        }
        None
    }

    /// Build a `ClickJob` purely from stored profile fields (used when a profile is triggered from another tab).
    pub fn build_job_headless(&self, skip_start_delay: bool) -> Result<ClickJob, String> {
        if let Some(missing) = self.missing_required_blocks() {
            return Err(format!("Missing required block(s): {missing}"));
        }
        let adv = self.show_advanced();
        let start_delay = if self.blocks.start_delay && adv {
            self.start_delay
        } else {
            StartDelayConfig::default()
        };
        let time_limit = if self.blocks.time_limit && adv {
            self.time_limit
        } else {
            TimeLimitConfig::default()
        };

        if self.blocks.has_any_multi() {
            if self.points.is_empty() {
                return Err("Add at least one point before starting Multi-Point mode.".to_string());
            }
            if adv && !self.points.iter().any(|p| p.enabled) {
                return Err("Enable at least one point checkbox before starting.".to_string());
            }
            let repeat_cycles =
                if self.blocks.cycles && self.multi_repeat_mode == RepeatMode::Times {
                    Some(self.multi_repeat_times.max(1) as u64)
                } else {
                    None
                };
            let mut binding = self.window_binding.clone();
            binding.enabled = self.blocks.window_binding && adv && binding.enabled;
            if binding.enabled
                && binding.exe_name.is_empty()
                && binding.class_name.is_empty()
                && binding.title.is_empty()
            {
                return Err("Pick a target window or uncheck 'Relative to window'.".to_string());
            }
            let use_point_color = self.blocks.point_color && adv;
            let points: Vec<ClickPoint> = self
                .points
                .iter()
                .map(|p| {
                    let mut c = p.clone();
                    if !adv {
                        c.enabled = true;
                    }
                    if !use_point_color {
                        c.color.condition = ColorCondition::Off;
                    }
                    c
                })
                .collect();
            Ok(ClickJob::Multi(MultiClickJob {
                points,
                repeat_cycles,
                window_binding: binding,
                start_delay,
                time_limit,
            }))
        } else {
            let fixed_ms = (self.hours as u64)
                .saturating_mul(3_600_000)
                .saturating_add((self.mins as u64).saturating_mul(60_000))
                .saturating_add((self.secs as u64).saturating_mul(1_000))
                .saturating_add(self.millis as u64)
                .max(1);
            let repeat_times = if self.blocks.repeat && self.repeat_mode == RepeatMode::Times {
                Some(self.repeat_times.max(1) as u64)
            } else {
                None
            };
            let coords = if self.blocks.cursor && self.cursor_mode == CursorMode::Picked {
                Some((self.x, self.y))
            } else {
                None
            };
            let offset_px = if self.blocks.behavior && adv && self.offset_enabled {
                self.offset_px
            } else {
                0
            };
            let color = if self.blocks.single_color && adv {
                self.single_color
            } else {
                ColorTrigger::default()
            };
            Ok(ClickJob::Single(SingleClickJob {
                interval_mode: self.interval_mode,
                fixed_ms,
                rand_min_ms: self.rand_min_ms.max(1) as u64,
                rand_max_ms: self.rand_max_ms.max(1) as u64,
                button: self.mouse_button,
                click_type: self.click_type,
                repeat_times,
                coords,
                offset_px,
                color,
                start_delay,
                time_limit,
                skip_start_delay,
            }))
        }
    }

    fn apply_kv(&mut self, key: &str, val: &str, indexed_points: &mut Vec<(usize, ClickPoint)>) {
        if let Some(idx_str) = key.strip_prefix("point_") {
            if let (Ok(idx), Some(pt)) =
                (idx_str.parse::<usize>(), ClickPoint::parse_ini_value(val))
            {
                indexed_points.push((idx, pt));
            }
            return;
        }
        match key {
            "name" | "profile_name" => {
                if !val.is_empty() {
                    self.name = val.to_string();
                }
            }
            "hotkey" => {
                if let Some(hk) = parse_hotkey_ini(val) {
                    self.hotkey = hk;
                }
            }
            "has_advanced_toggle" => self.has_advanced_toggle = parse_bool(val),
            "adv_expanded" => self.adv_expanded = parse_bool(val),
            "blocks" => self.blocks = ProfileBlocks::parse_ini(val),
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
            "hold_to_click" | "single_hold_to_click" => self.hold_to_click = parse_bool(val),
            "offset_enabled" | "single_offset_enabled" => self.offset_enabled = parse_bool(val),
            "offset_px" | "single_offset_px" => {
                if let Ok(n) = val.parse() {
                    self.offset_px = n;
                }
            }
            "single_color" => {
                if let Some(c) = ColorTrigger::parse_ini(val) {
                    self.single_color = c;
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
            "multi_window" => {
                if let Some(wb) = WindowBinding::parse_ini(val) {
                    self.window_binding = wb;
                }
            }
            "start_delay" | "single_start_delay" | "multi_start_delay" => {
                if let Some(sd) = parse_start_delay(val) {
                    self.start_delay = sd;
                }
            }
            "time_limit" | "single_time_limit" | "multi_time_limit" => {
                if let Some(tl) = TimeLimitConfig::parse_ini(val) {
                    self.time_limit = tl;
                }
            }
            "minimize_to_tray" => self.minimize_to_tray = parse_bool(val),
            _ => {}
        }
    }

    fn format_ini_body(&self) -> String {
        let clean_name = self.name.replace(['\r', '\n'], " ");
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
        let mut out = format!(
            "name={clean_name}\n\
             hotkey={}\n\
             has_advanced_toggle={}\n\
             adv_expanded={}\n\
             blocks={}\n\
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
             hold_to_click={}\n\
             offset_enabled={}\n\
             offset_px={}\n\
             single_color={}\n\
             multi_repeat_mode={multi_repeat_mode}\n\
             multi_repeat_times={}\n\
             multi_window={}\n\
             start_delay={}\n\
             time_limit={}\n\
             minimize_to_tray={}\n",
            format_hotkey_ini(self.hotkey),
            self.has_advanced_toggle,
            self.adv_expanded,
            self.blocks.format_ini(),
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
            self.hold_to_click,
            self.offset_enabled,
            self.offset_px,
            self.single_color.format_ini(),
            self.multi_repeat_times.max(1),
            self.window_binding.format_ini(),
            format_start_delay(&self.start_delay),
            self.time_limit.format_ini(),
            self.minimize_to_tray,
        );
        for (i, pt) in self.points.iter().enumerate() {
            out.push_str(&format!("point_{i}={}\n", pt.format_ini_value()));
        }
        out
    }
}

pub fn default_guide_text() -> String {
    "\
=== ENGLISH GUIDE ===\r\n\
PROFILES & SETTINGS TAB\r\n\
• Tabs = Profiles: Every tab (except Settings) is an independent profile.\r\n\
• Settings tab: Create, rename, delete, or reorder profiles and pick which feature blocks each profile shows across Single Point, Multi-Point, and Universal categories.\r\n\
• Default profiles ('Single Point' and 'Multi-Point') keep an Advanced toggle; user-created profiles show all checked blocks directly.\r\n\
• Per-Profile Hotkeys & Global Stop: Bind each profile to its own key/combo/mouse button in Settings or via 'Hotkey setting', and bind a Global Stop hotkey. Profile hotkeys trigger their profile from any tab!\r\n\
• Switch Modes: Direct switch (pressing another profile bind stops the current one and starts the new one) or Stop first (must stop via Global Stop or the running profile's own bind before starting another).\r\n\
• Save / Load Profile: Saves or imports 1 profile in a single .ini file (without Guide text).\r\n\
• Save All / Load All: Saves or loads all loaded profiles AND this editable Guide (?) text.\r\n\
• IMPORTANT: Any edits you make to this Guide (?) text are saved ONLY when saving in 'Save All...' mode (saving all profiles).\r\n\
\r\n\
SINGLE POINT\r\n\
• Fixed / Random between: Click interval (Random is in milliseconds).\r\n\
• Hold-to-Click: Clicks only while hotkey is held; starts immediately (skips Start delay).\r\n\
• Offset +/- px: Random coordinate jitter +/-N px. With 'Current location', the base position is anchored on start so the cursor never drifts.\r\n\
• Pixel color trigger: Off / Wait until color / Click while match / Click if different. Tol: 0–255 per RGB channel.\r\n\
\r\n\
MULTI-POINT\r\n\
• List checkboxes: Unchecked steps are skipped on start without deleting them.\r\n\
• Record: Captures clicks, holds (>=180 ms), drags (>8 px), wheel scrolls, and key combos (Ctrl/Shift/Alt) with real delays. Stop: Esc or hotkey.\r\n\
• Action: Single, Double, Hold (Hold ms), Drag (X,Y -> X2,Y2 over Dur ms), Scroll Up/Dn (steps), Key (key or combo).\r\n\
• Per-point pixel trigger: Max ms = 0 (wait forever); >0 (skip step on timeout).\r\n\
• Window binding: Pick Win binds X/Y to the target window client area (resolved across restarts via exe/class/title).\r\n\
• Highlight / Jump: Shows screen reticle (1.2 s) or moves cursor to the selected step.\r\n\
\r\n\
UNIVERSAL TIMING, TRAY & CONFIG\r\n\
• Start delay: Pause (None / Fixed / Rand in seconds) before the first click.\r\n\
• Time limit: Fixed/random duration, Schedule (HH:MM, supports overnight ranges), or Work / Pause cycles.\r\n\
• Minimize to tray: Minimizing hides the window to system tray (right-click icon for menu).\r\n\
• Persistence: No Registry writes. Create an empty config.ini next to the .exe to auto-save profiles.\r\n\
\r\n\
=== РУССКОЕ РУКОВОДСТВО ===\r\n\
ПРОФИЛИ И ВКЛАДКА SETTINGS\r\n\
• Вкладки = Профили: каждая вкладка (кроме Settings) — отдельный профиль.\r\n\
• Вкладка Settings: создание, переименование, удаление и сортировка профилей, а также выбор отображаемых блоков по категориям (Single Point, Multi-Point, Universal).\r\n\
• В начальных профилях ('Single Point' и 'Multi-Point') сохраняется галочка Advanced; в профилях пользователя все выбранные блоки видны сразу.\r\n\
• Бинды на каждый профиль и единый Стоп: можно задать свой хоткей каждому профилю (в Settings или через 'Hotkey setting') и общий Global Stop бинд. Хоткеи профилей срабатывают с любой вкладки!\r\n\
• Режимы переключения: Прямое переключение (нажатие бинда другого профиля сразу переключает и запускает его) или Сначала стоп (нужно остановить активный профиль через Global Stop или его собственный бинд, иначе новый не запустится).\r\n\
• Save / Load Profile: сохраняет или добавляет 1 профиль в один .ini файл (без текста справки).\r\n\
• Save All / Load All: сохраняет или загружает все профили сразу И этот редактируемый текст справки (?).\r\n\
• ВАЖНО: чтобы сохранить отредактированный текст справки (?), нужно выполнить сохранение именно в режиме сохранения всех профилей (кнопка «Save All...» во вкладке Settings).\r\n\
\r\n\
SINGLE POINT\r\n\
• Fixed / Random between: интервал кликов (Random — в миллисекундах).\r\n\
• Hold-to-Click: кликает только пока зажата горячая клавиша; старт сразу (без Start delay).\r\n\
• Offset +/- px: разброс координат ±N px. В режиме 'Current location' базовая точка фиксируется при старте, чтобы курсор не уползал.\r\n\
• Pixel color trigger: Off (выкл.) / Wait until color (ждать) / Click while match (пока совпадает) / Click if different (если отличается). Tol: допуск 0–255.\r\n\
\r\n\
MULTI-POINT\r\n\
• Чекбоксы в списке: снятые шаги пропускаются при запуске без удаления.\r\n\
• Record: записывает клики, удержания (>=180 мс), перетаскивания (>8 px), скролл и комбинации клавиш (Ctrl/Shift/Alt) с паузами. Стоп: Esc или хоткей.\r\n\
• Action: Single, Double, Hold (Hold мс), Drag (X,Y -> X2,Y2 за Dur мс), Scroll Up/Dn (шаги), Key (клавиша или комбинация).\r\n\
• Per-point pixel trigger: Max ms = 0 (ждать бесконечно); >0 (пропуск шага по таймауту).\r\n\
• Window binding: Pick Win привязывает X/Y к клиентской области окна (находится по exe/class/заголовку после перезапуска).\r\n\
• Highlight / Jump: прицел на экране (1.2 с) или перенос курсора к выбранному шагу.\r\n\
\r\n\
УНИВЕРСАЛЬНЫЕ ТАЙМИНГИ, ТРЕЙ И НАСТРОЙКИ\r\n\
• Start delay: пауза (None / Fixed / Rand в секундах) перед первым кликом.\r\n\
• Time limit: фикс./случ. длительность, Расписание (HH:MM, вкл. переход через полночь) или циклы Работа / Пауза.\r\n\
• Minimize to tray: сворачивание прячет окно в трей (ПКМ по иконке — меню).\r\n\
• Сохранение: без реестра. Создайте пустой config.ini рядом с .exe для автосохранения профилей."
        .to_string()
}

#[derive(Clone, Debug)]
pub struct AppConfig {
    pub profiles: Vec<ProfileConfig>,
    pub active_tab: usize,
    pub stop_hotkey: Option<Hotkey>,
    pub switch_mode: SwitchBindMode,
    pub topmost: bool,
    pub guide_text: String,
}

impl Default for AppConfig {
    fn default() -> Self {
        Self {
            profiles: vec![ProfileConfig::default_single(), ProfileConfig::default_multi()],
            active_tab: 0,
            stop_hotkey: Some(Hotkey {
                modifier: None,
                vk: VK_F7 as u32,
            }),
            switch_mode: SwitchBindMode::DirectSwitch,
            topmost: true,
            guide_text: default_guide_text(),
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

fn escape_ini_text(s: &str) -> String {
    let mut out = String::with_capacity(s.len());
    for ch in s.chars() {
        match ch {
            '\\' => out.push_str("\\\\"),
            '\r' => {}
            '\n' => out.push_str("\\n"),
            _ => out.push(ch),
        }
    }
    out
}

fn unescape_ini_text(s: &str) -> String {
    let mut out = String::with_capacity(s.len());
    let mut chars = s.chars();
    while let Some(ch) = chars.next() {
        if ch == '\\' {
            match chars.next() {
                Some('n') => out.push_str("\r\n"),
                Some('\\') => out.push('\\'),
                Some(other) => {
                    out.push('\\');
                    out.push(other);
                }
                None => out.push('\\'),
            }
        } else if ch == '\n' {
            out.push_str("\r\n");
        } else {
            out.push(ch);
        }
    }
    out
}

struct ParsedBundle {
    profiles: Vec<ProfileConfig>,
    guide: Option<String>,
    stop_hotkey: Option<Option<Hotkey>>,
    legacy_hotkey: Option<Hotkey>,
    switch_mode: Option<SwitchBindMode>,
    topmost: Option<bool>,
    active_tab: Option<usize>,
}

pub struct LoadedProfilesFile {
    pub profiles: Vec<ProfileConfig>,
    pub guide: Option<String>,
    pub stop_hotkey: Option<Option<Hotkey>>,
    pub switch_mode: Option<SwitchBindMode>,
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
        if raw.trim().is_empty() {
            return cfg;
        }
        cfg.apply_ini_auto(&raw, path);
        cfg
    }

    fn apply_ini_auto(&mut self, raw: &str, path_hint: &Path) {
        if raw.lines().any(|l| {
            let t = l.trim();
            t.starts_with("[profile.") || t == "[global]"
        }) {
            if let Ok(b) = Self::parse_bundle_ini(raw) {
                if !b.profiles.is_empty() {
                    self.profiles = b.profiles;
                }
                if let Some(hk) = b.legacy_hotkey
                    && let Some(p0) = self.profiles.first_mut()
                    && p0.hotkey.is_none()
                {
                    p0.hotkey = Some(hk);
                }
                if let Some(g) = b.guide {
                    self.guide_text = g;
                }
                if let Some(stop_hk) = b.stop_hotkey {
                    self.stop_hotkey = stop_hk;
                }
                if let Some(sw) = b.switch_mode {
                    self.switch_mode = sw;
                }
                if let Some(t) = b.topmost {
                    self.topmost = t;
                }
                if let Some(idx) = b.active_tab {
                    self.active_tab = idx.min(self.profiles.len());
                }
            }
        } else {
            self.apply_legacy_v1_config(raw, path_hint);
        }
    }

    fn apply_legacy_v1_config(&mut self, raw: &str, _path_hint: &Path) {
        let mut single = ProfileConfig::default_single();
        let mut multi = ProfileConfig::default_multi();
        let mut indexed_points: Vec<(usize, ClickPoint)> = Vec::new();
        let mut active_mode_multi = false;
        let mut legacy_hk = Hotkey::default();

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
            match key.as_str() {
                "active_mode" => active_mode_multi = val.eq_ignore_ascii_case("multi"),
                "hotkey_mod" => legacy_hk.modifier = Modifier::parse(val),
                "hotkey_vk" => {
                    if let Ok(vk) = val.parse::<u32>()
                        && vk > 0
                        && vk <= 0xFE
                    {
                        legacy_hk.vk = vk;
                    }
                }
                "topmost" => self.topmost = parse_bool(val),
                "single_adv_expanded" => single.adv_expanded = parse_bool(val),
                "multi_adv_expanded" => multi.adv_expanded = parse_bool(val),
                "minimize_to_tray" => {
                    let b = parse_bool(val);
                    single.minimize_to_tray = b;
                    multi.minimize_to_tray = b;
                }
                "multi_repeat_mode" | "multi_repeat_times" | "multi_window"
                | "multi_start_delay" | "multi_time_limit" => {
                    multi.apply_kv(&key, val, &mut indexed_points);
                }
                _ => {
                    if key.starts_with("point_") {
                        multi.apply_kv(&key, val, &mut indexed_points);
                    } else {
                        single.apply_kv(&key, val, &mut Vec::new());
                    }
                }
            }
        }
        single.hotkey = Some(legacy_hk);
        if !indexed_points.is_empty() {
            indexed_points.sort_by_key(|(idx, _)| *idx);
            multi.points = indexed_points.into_iter().map(|(_, pt)| pt).collect();
        }
        self.profiles = vec![single, multi];
        self.active_tab = if active_mode_multi { 1 } else { 0 };
    }

    fn parse_bundle_ini(raw: &str) -> Result<ParsedBundle, String> {
        #[derive(Clone, Copy, PartialEq, Eq)]
        enum Section {
            None,
            Global,
            Guide,
            Profile(usize),
        }

        struct ProfileEntry {
            idx: usize,
            prof: ProfileConfig,
            pts: Vec<(usize, ClickPoint)>,
        }

        let mut sec = Section::None;
        let mut profiles_entries: Vec<ProfileEntry> = Vec::new();
        let mut guide_opt: Option<String> = None;
        let mut legacy_hk = Hotkey::default();
        let mut has_legacy_hk = false;
        let mut stop_hotkey: Option<Option<Hotkey>> = None;
        let mut switch_mode: Option<SwitchBindMode> = None;
        let mut topmost: Option<bool> = None;
        let mut active_tab: Option<usize> = None;

        for line in raw.lines() {
            let trimmed = line.trim();
            if trimmed.is_empty() || trimmed.starts_with('#') || trimmed.starts_with(';') {
                continue;
            }
            if trimmed.starts_with('[') && trimmed.ends_with(']') {
                let inner = &trimmed[1..trimmed.len() - 1].trim().to_ascii_lowercase();
                if inner == "global" {
                    sec = Section::Global;
                } else if inner == "guide" {
                    sec = Section::Guide;
                } else if let Some(idx_str) = inner.strip_prefix("profile.") {
                    if let Ok(idx) = idx_str.parse::<usize>() {
                        if !profiles_entries.iter().any(|e| e.idx == idx) {
                            profiles_entries.push(ProfileEntry {
                                idx,
                                prof: ProfileConfig::default(),
                                pts: Vec::new(),
                            });
                        }
                        sec = Section::Profile(idx);
                    } else {
                        sec = Section::None;
                    }
                } else {
                    sec = Section::None;
                }
                continue;
            }
            let Some((k, v)) = trimmed.split_once('=') else {
                continue;
            };
            let key = k.trim().to_ascii_lowercase();
            let val = v.trim();
            match sec {
                Section::Global => match key.as_str() {
                    "active_tab" => active_tab = val.parse().ok(),
                    "stop_hotkey" => {
                        if let Some(parsed) = parse_hotkey_ini(val) {
                            stop_hotkey = Some(parsed);
                        }
                    }
                    "switch_mode" => switch_mode = Some(SwitchBindMode::parse(val)),
                    "hotkey_mod" => {
                        legacy_hk.modifier = Modifier::parse(val);
                        has_legacy_hk = true;
                    }
                    "hotkey_vk" => {
                        if let Ok(vk) = val.parse::<u32>()
                            && vk > 0
                            && vk <= 0xFE
                        {
                            legacy_hk.vk = vk;
                            has_legacy_hk = true;
                        }
                    }
                    "topmost" => topmost = Some(parse_bool(val)),
                    _ => {}
                },
                Section::Guide => {
                    if key == "guide_text" {
                        guide_opt = Some(unescape_ini_text(val));
                    }
                }
                Section::Profile(target_idx) => {
                    if let Some(entry) =
                        profiles_entries.iter_mut().find(|e| e.idx == target_idx)
                    {
                        entry.prof.apply_kv(&key, val, &mut entry.pts);
                    }
                }
                Section::None => {}
            }
        }

        profiles_entries.sort_by_key(|e| e.idx);
        let profiles: Vec<ProfileConfig> = profiles_entries
            .into_iter()
            .map(|mut e| {
                if !e.pts.is_empty() {
                    e.pts.sort_by_key(|(i, _)| *i);
                    e.prof.points = e.pts.into_iter().map(|(_, p)| p).collect();
                }
                e.prof
            })
            .collect();

        Ok(ParsedBundle {
            profiles,
            guide: guide_opt,
            stop_hotkey,
            legacy_hotkey: if has_legacy_hk { Some(legacy_hk) } else { None },
            switch_mode,
            topmost,
            active_tab,
        })
    }

    fn format_bundle_ini(&self, include_guide: bool) -> String {
        let mut content = format!(
            "# Stukach Profiles Configuration\n\
             [global]\n\
             active_tab={}\n\
             stop_hotkey={}\n\
             switch_mode={}\n\
             topmost={}\n",
            self.active_tab,
            format_hotkey_ini(self.stop_hotkey),
            self.switch_mode.as_str(),
            self.topmost,
        );
        if include_guide {
            content.push_str(&format!(
                "\n[guide]\nguide_text={}\n",
                escape_ini_text(&self.guide_text)
            ));
        }
        for (idx, prof) in self.profiles.iter().enumerate() {
            content.push_str(&format!("\n[profile.{idx}]\n{}", prof.format_ini_body()));
        }
        content
    }

    /// Persist settings only if the user already created `config.ini` next to the `.exe`.
    /// Note: Guide text edits are intentionally NOT saved here — only via `save_all_profiles`.
    pub fn save_if_exists(&self) {
        if let Some(path) = Self::config_path() {
            self.save_to_path_if_exists(&path);
        }
    }

    pub fn save_to_path_if_exists(&self, path: &Path) {
        if !path.is_file() {
            return;
        }
        let _ = fs::write(path, self.format_bundle_ini(false));
    }

    /// Save 1 profile into a single `.ini` file (without Guide text).
    pub fn save_single_profile(&self, profile_idx: usize, path: &Path) -> Result<(), String> {
        let prof = self
            .profiles
            .get(profile_idx)
            .ok_or_else(|| "No profile selected to save.".to_string())?;
        let content = format!(
            "# Stukach Single Profile\n\
             profile_version=2\n\
             {}",
            prof.format_ini_body()
        );
        fs::write(path, content).map_err(|e| format!("Failed to save profile: {e}"))
    }

    /// Save all currently loaded profiles AND the editable Guide (?) text to a single `.ini` file.
    pub fn save_all_profiles(&self, path: &Path) -> Result<(), String> {
        let content = self.format_bundle_ini(true);
        fs::write(path, content).map_err(|e| format!("Failed to save profiles: {e}"))
    }

    /// Load either a single-profile `.ini` (v2 or legacy Single/Multi-Point) or a multi-profile bundle `.ini`.
    pub fn load_profiles_from_file(&self, path: &Path) -> Result<LoadedProfilesFile, String> {
        let raw = fs::read_to_string(path).map_err(|e| format!("Failed to read file: {e}"))?;
        if raw.lines().any(|l| l.trim().starts_with("[profile.")) {
            let b = Self::parse_bundle_ini(&raw)?;
            if b.profiles.is_empty() {
                return Err("No valid profiles found in the selected file.".to_string());
            }
            return Ok(LoadedProfilesFile {
                profiles: b.profiles,
                guide: b.guide,
                stop_hotkey: b.stop_hotkey,
                switch_mode: b.switch_mode,
            });
        }

        // Single profile (v2 or legacy Single/Multi-Point)
        let fallback_name = path
            .file_stem()
            .map(|n| n.to_string_lossy().into_owned())
            .filter(|n| !n.is_empty())
            .unwrap_or_else(|| "Imported".to_string());

        let kvs: Vec<(String, &str)> = raw
            .lines()
            .filter_map(|line| {
                let trimmed = line.trim();
                if trimmed.is_empty()
                    || trimmed.starts_with('#')
                    || trimmed.starts_with(';')
                    || trimmed.starts_with('[')
                {
                    return None;
                }
                let (k, v) = trimmed.split_once('=')?;
                Some((k.trim().to_ascii_lowercase(), v.trim()))
            })
            .collect();

        let is_v2 = kvs
            .iter()
            .any(|(k, _)| k == "profile_version" || k == "blocks");
        let has_multi_keys = kvs
            .iter()
            .any(|(k, _)| k.starts_with("point_") || k.starts_with("multi_"));
        let has_single_keys = kvs.iter().any(|(k, _)| {
            matches!(
                k.as_str(),
                "interval_mode"
                    | "hours"
                    | "mins"
                    | "secs"
                    | "millis"
                    | "rand_min_ms"
                    | "rand_max_ms"
                    | "mouse_button"
                    | "click_type"
                    | "repeat_mode"
                    | "repeat_times"
                    | "cursor_mode"
                    | "x"
                    | "y"
                    | "hold_to_click"
                    | "single_hold_to_click"
                    | "offset_enabled"
                    | "single_offset_enabled"
                    | "offset_px"
                    | "single_offset_px"
                    | "single_color"
                    | "single_start_delay"
                    | "single_time_limit"
            )
        });

        let mut prof = if is_v2 {
            ProfileConfig::new_custom(fallback_name)
        } else if !has_multi_keys && has_single_keys {
            let mut s = ProfileConfig::default_single();
            s.name = fallback_name;
            s.hotkey = None;
            s.has_advanced_toggle = false;
            s.adv_expanded = true;
            s
        } else {
            let mut m = ProfileConfig::default_multi();
            m.name = fallback_name;
            m.has_advanced_toggle = false;
            m.adv_expanded = true;
            m
        };

        let mut indexed_points: Vec<(usize, ClickPoint)> = Vec::new();
        let saw_any_valid_key = has_multi_keys
            || has_single_keys
            || kvs.iter().any(|(k, _)| {
                matches!(
                    k.as_str(),
                    "profile_version" | "name" | "profile_name" | "blocks"
                )
            });
        for (key, val) in kvs {
            prof.apply_kv(&key, val, &mut indexed_points);
        }
        if !indexed_points.is_empty() {
            indexed_points.sort_by_key(|(idx, _)| *idx);
            prof.points = indexed_points.into_iter().map(|(_, pt)| pt).collect();
        }
        if !saw_any_valid_key && prof.points.is_empty() {
            return Err("No valid profile data found in the selected file.".to_string());
        }
        Ok(LoadedProfilesFile {
            profiles: vec![prof],
            guide: None,
            stop_hotkey: None,
            switch_mode: None,
        })
    }
}

/// Clear any imported profile hotkeys that collide with `stop_hotkey`, `existing`, or earlier imported binds.
pub fn sanitize_imported_hotkeys(
    existing: &[ProfileConfig],
    stop_hotkey: Option<Hotkey>,
    imported: &mut [ProfileConfig],
) -> Vec<(String, Hotkey)> {
    let mut used: Vec<Hotkey> = existing.iter().filter_map(|p| p.hotkey).collect();
    if let Some(sh) = stop_hotkey {
        used.push(sh);
    }
    let mut cleared = Vec::new();
    for prof in imported.iter_mut() {
        if let Some(hk) = prof.hotkey {
            if used.contains(&hk) {
                prof.hotkey = None;
                cleared.push((prof.name.clone(), hk));
            } else {
                used.push(hk);
            }
        }
    }
    cleared
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn does_not_create_config_if_missing() {
        let path = std::env::temp_dir().join("stukach_nonexistent_config_v2.ini");
        let _ = fs::remove_file(&path);

        let cfg = AppConfig::load_from_path(&path);
        assert_eq!(cfg.profiles.len(), 2);
        assert_eq!(cfg.profiles[0].name, "Single Point");
        assert_eq!(cfg.profiles[1].name, "Multi-Point");
        assert!(cfg.topmost);

        cfg.save_to_path_if_exists(&path);
        assert!(!path.exists(), "config.ini must not be auto-created");
    }

    #[test]
    fn round_trips_single_profile_without_guide() {
        let path = std::env::temp_dir().join("stukach_single_profile_v2.ini");
        let _ = fs::remove_file(&path);

        let mut custom = ProfileConfig::new_custom("Игра 1".to_string());
        custom.blocks = ProfileBlocks {
            behavior: true,
            start_delay: true,
            ..ProfileBlocks::none()
        };
        custom.hold_to_click = true;
        custom.offset_enabled = true;
        custom.offset_px = 12;
        custom.points.push(ClickPoint {
            x: 100,
            y: 200,
            action: PointAction::KeyPress,
            key_vk: 0x43,
            key_mods: KEY_MOD_CTRL,
            ..ClickPoint::default()
        });

        let mut cfg = AppConfig {
            guide_text: "Edited custom guide".to_string(),
            ..AppConfig::default()
        };
        cfg.profiles.push(custom.clone());
        cfg.save_single_profile(2, &path).expect("save single profile");

        let loaded_file = cfg.load_profiles_from_file(&path).expect("load single profile");
        let _ = fs::remove_file(&path);

        assert!(loaded_file.guide.is_none(), "single profile must not contain guide text");
        assert_eq!(loaded_file.profiles.len(), 1);
        assert_eq!(loaded_file.profiles[0], custom);
    }

    #[test]
    fn round_trips_all_profiles_bundle_with_guide_and_legacy_v1() {
        let path = std::env::temp_dir().join("stukach_bundle_v2.ini");
        let _ = fs::remove_file(&path);

        let mut cfg = AppConfig {
            active_tab: 1,
            stop_hotkey: Some(Hotkey {
                modifier: Some(Modifier::Ctrl),
                vk: 0x47,
            }),
            switch_mode: SwitchBindMode::RequireStopFirst,
            topmost: false,
            guide_text: "Line 1\r\nLine 2 [brackets] = #hash \\ slash\r\nРусский текст"
                .to_string(),
            ..AppConfig::default()
        };
        cfg.profiles[0].millis = 250;
        cfg.profiles[0].hotkey = Some(Hotkey {
            modifier: None,
            vk: 0x70, // F1
        });
        cfg.profiles[1].hotkey = Some(Hotkey {
            modifier: Some(Modifier::Shift),
            vk: 0x71, // Shift+F2
        });
        cfg.profiles[1].points.push(ClickPoint {
            x: -50,
            y: 400,
            action: PointAction::Drag,
            x2: 120,
            y2: 500,
            hold_ms: 350,
            ..ClickPoint::default()
        });
        let mut custom = ProfileConfig::new_custom("Game 2".to_string());
        custom.blocks.interval = true;
        custom.blocks.options = true;
        cfg.profiles.push(custom);

        cfg.save_all_profiles(&path).expect("save all profiles");
        let loaded = cfg.load_profiles_from_file(&path).expect("load bundle");
        let reloaded_cfg = AppConfig::load_from_path(&path);
        let _ = fs::remove_file(&path);

        assert_eq!(loaded.profiles, cfg.profiles);
        assert_eq!(loaded.guide.as_deref(), Some(cfg.guide_text.as_str()));
        assert_eq!(loaded.stop_hotkey, Some(cfg.stop_hotkey));
        assert_eq!(loaded.switch_mode, Some(SwitchBindMode::RequireStopFirst));
        assert_eq!(reloaded_cfg.active_tab, 1);
        assert_eq!(reloaded_cfg.stop_hotkey, cfg.stop_hotkey);
        assert_eq!(reloaded_cfg.switch_mode, SwitchBindMode::RequireStopFirst);
        assert!(!reloaded_cfg.topmost);

        // Legacy v1 Multi-Point profile import
        let legacy_path = std::env::temp_dir().join("legacy_farm.ini");
        fs::write(
            &legacy_path,
            "multi_repeat_mode=times\nmulti_repeat_times=4\npoint_0=10,20,left,single,1,150,false,200,true\n",
        )
        .expect("write legacy");
        let imp = cfg
            .load_profiles_from_file(&legacy_path)
            .expect("load legacy");
        let _ = fs::remove_file(&legacy_path);
        assert!(imp.guide.is_none());
        assert_eq!(imp.profiles.len(), 1);
        assert_eq!(imp.profiles[0].name, "legacy_farm");
        assert!(!imp.profiles[0].has_advanced_toggle);
        assert_eq!(imp.profiles[0].multi_repeat_mode, RepeatMode::Times);
        assert_eq!(imp.profiles[0].multi_repeat_times, 4);
        assert_eq!(imp.profiles[0].points.len(), 1);
    }

    #[test]
    fn builds_headless_job_for_background_profiles_and_detects_missing_blocks() {
        let mut partial = ProfileConfig::new_custom("Only Behavior".to_string());
        partial.blocks.behavior = true;
        assert_eq!(
            partial.missing_required_blocks().as_deref(),
            Some("click interval, click options")
        );
        assert!(partial.build_job_headless(false).is_err());

        let single = ProfileConfig::default_single();
        assert!(single.build_job_headless(false).is_ok());

        let mut multi = ProfileConfig::default_multi();
        multi.points.push(ClickPoint::default());
        assert!(multi.build_job_headless(false).is_ok());
    }

    #[test]
    fn parses_legacy_14_field_point_without_key_mods() {
        let pt = ClickPoint::parse_ini_value(
            "10,20,left,key,1,100,false,200,true,0,0,50,67,off:0:0:#FFFFFF:10:0",
        )
        .expect("legacy 14-field point");
        assert_eq!(pt.action, PointAction::KeyPress);
        assert_eq!(pt.key_vk, 67);
        assert_eq!(pt.key_mods, 0);
    }

    #[test]
    fn config_ini_auto_save_does_not_persist_guide_edits() {
        let path = std::env::temp_dir().join("stukach_config_no_guide.ini");
        fs::write(&path, "").expect("create opt-in config");

        let mut cfg = AppConfig {
            guide_text: "TEMP_UNSAVED_GUIDE_TEXT".to_string(),
            ..AppConfig::default()
        };
        cfg.profiles[0].hours = 2;
        cfg.save_to_path_if_exists(&path);

        let reloaded = AppConfig::load_from_path(&path);
        let _ = fs::remove_file(&path);

        assert_eq!(reloaded.profiles[0].hours, 2);
        assert_ne!(reloaded.guide_text, "TEMP_UNSAVED_GUIDE_TEXT");
    }

    #[test]
    fn empty_bundle_global_only_keeps_default_profiles() {
        let path = std::env::temp_dir().join("stukach_global_only_v2.ini");
        fs::write(&path, "[global]\ntopmost=false\n").expect("write global-only ini");
        let cfg = AppConfig::load_from_path(&path);
        let _ = fs::remove_file(&path);

        assert_eq!(cfg.profiles.len(), 2);
        assert_eq!(cfg.profiles[0].name, "Single Point");
        assert_eq!(cfg.profiles[1].name, "Multi-Point");
        assert!(!cfg.topmost);
    }

    #[test]
    fn imports_legacy_v1_single_point_profile() {
        let path = std::env::temp_dir().join("legacy_single.ini");
        fs::write(
            &path,
            "interval_mode=fixed\nhours=0\nmins=1\nsecs=0\nmillis=50\nmouse_button=right\n",
        )
        .expect("write legacy single");

        let cfg = AppConfig::default();
        let loaded = cfg.load_profiles_from_file(&path).expect("load legacy single");
        let _ = fs::remove_file(&path);

        assert_eq!(loaded.profiles.len(), 1);
        let p = &loaded.profiles[0];
        assert!(p.blocks.interval);
        assert!(!p.blocks.points);
        assert_eq!(p.mins, 1);
        assert_eq!(p.millis, 50);
        assert_eq!(p.mouse_button, MouseButton::Right);
    }

    #[test]
    fn profile_blocks_normalize_enforces_multi_over_single() {
        let parsed = ProfileBlocks::parse_ini("interval,options,points,cycles,start_delay");
        assert!(!parsed.has_any_single());
        assert!(parsed.points);
        assert!(parsed.cycles);
        assert!(parsed.start_delay);
    }

    #[test]
    fn sanitize_imported_hotkeys_clears_duplicates_and_stop_conflicts() {
        let mut existing = vec![ProfileConfig::default_single()];
        existing[0].hotkey = Some(Hotkey {
            modifier: None,
            vk: 0x70, // F1
        });
        let stop = Some(Hotkey {
            modifier: None,
            vk: 0x76, // F7
        });

        let mut p1 = ProfileConfig::new_custom("A".to_string());
        p1.hotkey = Some(Hotkey {
            modifier: None,
            vk: 0x70, // conflicts with existing
        });
        let mut p2 = ProfileConfig::new_custom("B".to_string());
        p2.hotkey = Some(Hotkey {
            modifier: None,
            vk: 0x71, // unique F2
        });
        let mut p3 = ProfileConfig::new_custom("C".to_string());
        p3.hotkey = Some(Hotkey {
            modifier: None,
            vk: 0x71, // duplicates B
        });
        let mut p4 = ProfileConfig::new_custom("D".to_string());
        p4.hotkey = stop; // conflicts with stop

        let mut imported = vec![p1, p2, p3, p4];
        let cleared = sanitize_imported_hotkeys(&existing, stop, &mut imported);
        assert_eq!(cleared.len(), 3);
        assert!(imported[0].hotkey.is_none());
        assert!(imported[1].hotkey.is_some());
        assert!(imported[2].hotkey.is_none());
        assert!(imported[3].hotkey.is_none());
    }
}
