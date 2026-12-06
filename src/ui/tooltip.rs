use std::cell::RefCell;
use std::mem::size_of;
use windows_sys::Win32::Foundation::{HINSTANCE, HWND, LPARAM, WPARAM};
use windows_sys::Win32::UI::Controls::{
    TOOLTIPS_CLASSW, TTDT_AUTOPOP, TTDT_INITIAL, TTF_IDISHWND, TTF_SUBCLASS, TTM_ADDTOOLW,
    TTM_SETDELAYTIME, TTM_SETMAXTIPWIDTH, TTM_UPDATETIPTEXTW, TTS_ALWAYSTIP, TTS_NOPREFIX,
    TTTOOLINFOW,
};
use windows_sys::Win32::UI::WindowsAndMessaging::{
    CW_USEDEFAULT, CreateWindowExW, DestroyWindow, GetParent, IsWindow, SendMessageW,
    WS_EX_TOPMOST, WS_POPUP,
};

use crate::win_util::{scale_px, to_wide};

pub struct TooltipManager {
    hwnd: HWND,
    registered: RefCell<Vec<usize>>,
}

impl TooltipManager {
    pub fn new(owner: HWND, hinst: HINSTANCE, dpi: u32) -> Self {
        let hwnd = unsafe {
            let tt = CreateWindowExW(
                WS_EX_TOPMOST,
                TOOLTIPS_CLASSW,
                std::ptr::null(),
                WS_POPUP | TTS_NOPREFIX | TTS_ALWAYSTIP,
                CW_USEDEFAULT,
                CW_USEDEFAULT,
                CW_USEDEFAULT,
                CW_USEDEFAULT,
                owner,
                std::ptr::null_mut(),
                hinst,
                std::ptr::null(),
            );
            if !tt.is_null() {
                SendMessageW(tt, TTM_SETMAXTIPWIDTH, 0, scale_px(300, dpi) as LPARAM);
                SendMessageW(tt, TTM_SETDELAYTIME, TTDT_INITIAL as WPARAM, 450);
                SendMessageW(tt, TTM_SETDELAYTIME, TTDT_AUTOPOP as WPARAM, 14_000);
            }
            tt
        };
        Self {
            hwnd,
            registered: RefCell::new(Vec::new()),
        }
    }

    pub fn set(&self, ctrl: HWND, text: &str) {
        if self.hwnd.is_null() || ctrl.is_null() {
            return;
        }
        let mut wide = to_wide(text);
        let parent = unsafe {
            let p = GetParent(ctrl);
            if p.is_null() { ctrl } else { p }
        };
        let mut ti = unsafe { std::mem::zeroed::<TTTOOLINFOW>() };
        ti.cbSize = size_of::<TTTOOLINFOW>() as u32;
        ti.uFlags = TTF_IDISHWND | TTF_SUBCLASS;
        ti.hwnd = parent;
        ti.uId = ctrl as usize;
        ti.lpszText = wide.as_mut_ptr();

        let id = ctrl as usize;
        let mut reg = self.registered.borrow_mut();
        if reg.contains(&id) {
            unsafe {
                SendMessageW(self.hwnd, TTM_UPDATETIPTEXTW, 0, &ti as *const _ as LPARAM);
            }
        } else {
            let ok = unsafe { SendMessageW(self.hwnd, TTM_ADDTOOLW, 0, &ti as *const _ as LPARAM) };
            if ok != 0 {
                reg.push(id);
            }
        }
    }

    pub fn set_max_width(&self, dpi: u32) {
        if !self.hwnd.is_null() {
            unsafe {
                SendMessageW(
                    self.hwnd,
                    TTM_SETMAXTIPWIDTH,
                    0,
                    scale_px(300, dpi) as LPARAM,
                );
            }
        }
    }
}

impl Drop for TooltipManager {
    fn drop(&mut self) {
        if !self.hwnd.is_null() && unsafe { IsWindow(self.hwnd) } != 0 {
            unsafe {
                DestroyWindow(self.hwnd);
            }
        }
        self.hwnd = std::ptr::null_mut();
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use windows_sys::Win32::System::LibraryLoader::GetModuleHandleW;
    use windows_sys::Win32::UI::Controls::{
        ICC_BAR_CLASSES, ICC_STANDARD_CLASSES, INITCOMMONCONTROLSEX, InitCommonControlsEx,
        TTM_GETTOOLCOUNT,
    };
    use windows_sys::Win32::UI::WindowsAndMessaging::{WS_CHILD, WS_OVERLAPPEDWINDOW, WS_VISIBLE};

    #[test]
    fn tooltip_registers_and_updates_multiple_tools() {
        unsafe {
            let icc = INITCOMMONCONTROLSEX {
                dwSize: size_of::<INITCOMMONCONTROLSEX>() as u32,
                dwICC: ICC_STANDARD_CLASSES | ICC_BAR_CLASSES,
            };
            InitCommonControlsEx(&icc);
            let hinst = GetModuleHandleW(std::ptr::null()) as HINSTANCE;
            let static_cls = to_wide("STATIC");
            let parent = CreateWindowExW(
                0,
                static_cls.as_ptr(),
                std::ptr::null(),
                WS_OVERLAPPEDWINDOW,
                0,
                0,
                200,
                200,
                std::ptr::null_mut(),
                std::ptr::null_mut(),
                hinst,
                std::ptr::null(),
            );
            assert!(!parent.is_null());

            let btn_cls = to_wide("BUTTON");
            let c1 = CreateWindowExW(
                0,
                btn_cls.as_ptr(),
                std::ptr::null(),
                WS_CHILD | WS_VISIBLE,
                10,
                10,
                60,
                20,
                parent,
                101isize as _,
                hinst,
                std::ptr::null(),
            );
            let c2 = CreateWindowExW(
                0,
                btn_cls.as_ptr(),
                std::ptr::null(),
                WS_CHILD | WS_VISIBLE,
                10,
                40,
                60,
                20,
                parent,
                102isize as _,
                hinst,
                std::ptr::null(),
            );

            let tt = TooltipManager::new(parent, hinst, 96);
            assert!(!tt.hwnd.is_null(), "Tooltip HWND null");
            tt.set(c1, "Подсказка 1");
            tt.set(c2, "Подсказка 2");
            tt.set(c1, "Подсказка 1 (обновлено)");
            let cnt = SendMessageW(tt.hwnd, TTM_GETTOOLCOUNT, 0, 0);
            assert_eq!(cnt, 2, "Expected 2 tooltip tools registered");

            drop(tt);
            DestroyWindow(parent);
        }
    }
}
