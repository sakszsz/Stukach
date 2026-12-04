#![windows_subsystem = "windows"]

mod clicker;
mod config;
mod hotkey;
mod picker;
mod recorder;
mod ui;
mod win_probe;
mod win_util;

use crate::config::AppConfig;

fn main() {
    let config = AppConfig::load_if_exists();
    ui::run_app(config);
}
