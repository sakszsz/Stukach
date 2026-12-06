use windows_sys::Win32::Foundation::{HWND, POINT};
use windows_sys::Win32::UI::Shell::{
    NIF_ICON, NIF_MESSAGE, NIF_TIP, NIM_ADD, NIM_DELETE, NIM_MODIFY, NOTIFYICONDATAW,
    Shell_NotifyIconW,
};
use windows_sys::Win32::UI::WindowsAndMessaging::{
    AppendMenuW, CreatePopupMenu, DestroyMenu, GetCursorPos, HICON, MF_SEPARATOR, MF_STRING,
    SetForegroundWindow, TPM_NONOTIFY, TPM_RETURNCMD, TrackPopupMenu, WM_APP,
};

use crate::win_util::to_wide;

pub const WM_APP_TRAY: u32 = WM_APP + 10;

pub const TRAY_CMD_SHOW: usize = 1;
pub const TRAY_CMD_TOGGLE: usize = 2;
pub const TRAY_CMD_EXIT: usize = 3;

pub struct TrayManager {
    added: bool,
}

impl TrayManager {
    pub fn new() -> Self {
        Self { added: false }
    }

    pub fn show_icon(&mut self, hwnd: HWND, icon: HICON, tip: &str) {
        let mut nid = unsafe { std::mem::zeroed::<NOTIFYICONDATAW>() };
        nid.cbSize = std::mem::size_of::<NOTIFYICONDATAW>() as u32;
        nid.hWnd = hwnd;
        nid.uID = 1;
        nid.uFlags = NIF_MESSAGE | NIF_TIP | if !icon.is_null() { NIF_ICON } else { 0 };
        nid.uCallbackMessage = WM_APP_TRAY;
        nid.hIcon = icon;

        let wide = to_wide(tip);
        let len = wide.len().min(nid.szTip.len() - 1);
        nid.szTip[..len].copy_from_slice(&wide[..len]);

        let msg = if self.added { NIM_MODIFY } else { NIM_ADD };
        let ok = unsafe { Shell_NotifyIconW(msg, &nid) };
        if ok != 0 {
            self.added = true;
        }
    }

    pub fn update_tip(&self, hwnd: HWND, tip: &str) {
        if !self.added {
            return;
        }
        let mut nid = unsafe { std::mem::zeroed::<NOTIFYICONDATAW>() };
        nid.cbSize = std::mem::size_of::<NOTIFYICONDATAW>() as u32;
        nid.hWnd = hwnd;
        nid.uID = 1;
        nid.uFlags = NIF_TIP;

        let wide = to_wide(tip);
        let len = wide.len().min(nid.szTip.len() - 1);
        nid.szTip[..len].copy_from_slice(&wide[..len]);

        unsafe {
            Shell_NotifyIconW(NIM_MODIFY, &nid);
        }
    }

    pub fn remove(&mut self, hwnd: HWND) {
        if !self.added {
            return;
        }
        let mut nid = unsafe { std::mem::zeroed::<NOTIFYICONDATAW>() };
        nid.cbSize = std::mem::size_of::<NOTIFYICONDATAW>() as u32;
        nid.hWnd = hwnd;
        nid.uID = 1;
        unsafe {
            Shell_NotifyIconW(NIM_DELETE, &nid);
        }
        self.added = false;
    }

    pub fn show_context_menu(hwnd: HWND, is_running: bool) -> usize {
        unsafe {
            let menu = CreatePopupMenu();
            if menu.is_null() {
                return 0;
            }
            let lbl_show = to_wide("Show Window");
            let lbl_toggle = to_wide(if is_running {
                "Stop Clicking"
            } else {
                "Start Clicking"
            });
            let lbl_exit = to_wide("Exit");

            AppendMenuW(menu, MF_STRING, TRAY_CMD_SHOW, lbl_show.as_ptr());
            AppendMenuW(menu, MF_STRING, TRAY_CMD_TOGGLE, lbl_toggle.as_ptr());
            AppendMenuW(menu, MF_SEPARATOR, 0, std::ptr::null());
            AppendMenuW(menu, MF_STRING, TRAY_CMD_EXIT, lbl_exit.as_ptr());

            let mut pt = POINT { x: 0, y: 0 };
            GetCursorPos(&mut pt);
            SetForegroundWindow(hwnd);
            let cmd = TrackPopupMenu(
                menu,
                TPM_RETURNCMD | TPM_NONOTIFY,
                pt.x,
                pt.y,
                0,
                hwnd,
                std::ptr::null(),
            );
            DestroyMenu(menu);
            cmd as usize
        }
    }
}
