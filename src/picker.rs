use std::sync::OnceLock;
use windows_sys::Win32::Foundation::{HINSTANCE, HWND, LPARAM, POINT, RECT, WPARAM};
use windows_sys::Win32::Graphics::Gdi::{
    BeginPaint, BitBlt, COLOR_INFOBK, COLOR_INFOTEXT, CreateCompatibleBitmap, CreateCompatibleDC,
    CreateSolidBrush, DKGRAY_BRUSH, DT_LEFT, DT_VCENTER, DeleteDC, DeleteObject, DrawTextW,
    EndPaint, FillRect, FrameRect, GetStockObject, GetSysColor, HFONT, InvalidateRect, PAINTSTRUCT,
    SRCCOPY, SelectObject, SetBkMode, SetTextColor, TRANSPARENT,
};
use windows_sys::Win32::System::LibraryLoader::GetModuleHandleW;
use windows_sys::Win32::UI::HiDpi::GetDpiForWindow;
use windows_sys::Win32::UI::WindowsAndMessaging::{
    CreateWindowExW, DefWindowProcW, DestroyWindow, GetCursorPos, GetSystemMetrics,
    GetWindowLongPtrW, GWLP_USERDATA, HWND_TOPMOST, KillTimer, LWA_ALPHA, RegisterClassExW,
    SM_CXVIRTUALSCREEN, SM_CYVIRTUALSCREEN, SM_XVIRTUALSCREEN, SM_YVIRTUALSCREEN, SW_SHOWNOACTIVATE,
    SWP_NOACTIVATE, SWP_NOSIZE, SetLayeredWindowAttributes, SetTimer, SetWindowLongPtrW,
    SetWindowPos, ShowWindow, WM_DESTROY, WM_ERASEBKGND, WM_PAINT, WM_TIMER, WNDCLASSEXW,
    WS_EX_LAYERED, WS_EX_NOACTIVATE, WS_EX_TOOLWINDOW, WS_EX_TOPMOST, WS_EX_TRANSPARENT, WS_POPUP,
};

use crate::win_probe::{describe_window, read_screen_pixel, root_window_at};
use crate::win_util::{create_ui_font, format_rgb_hex, scale_px, to_wide};

const PICKER_TIMER_ID: usize = 1;
static PICKER_CLASS_REG: OnceLock<()> = OnceLock::new();

#[derive(Clone, Copy, PartialEq, Eq)]
pub enum HudMode {
    LocationAndColor,
    WindowSelect,
    RecordingBanner,
}

struct HudState {
    font: HFONT,
    mode: HudMode,
    main_hwnd: HWND,
    dpi: u32,
    record_label: String,
    last_x: i32,
    last_y: i32,
    last_rgb: u32,
    last_win_label: String,
}

pub struct LocationPicker {
    overlay_hwnd: HWND,
}

impl LocationPicker {
    pub fn new() -> Self {
        Self {
            overlay_hwnd: std::ptr::null_mut(),
        }
    }

    pub fn is_active(&self) -> bool {
        !self.overlay_hwnd.is_null()
    }

    pub fn start(&mut self, main_hwnd: HWND, mode: HudMode, banner_text: &str) {
        self.stop();

        let hinst = unsafe { GetModuleHandleW(std::ptr::null()) as HINSTANCE };
        let class_name = to_wide("StukachPickerHud");
        PICKER_CLASS_REG.get_or_init(|| unsafe {
            let wc = WNDCLASSEXW {
                cbSize: std::mem::size_of::<WNDCLASSEXW>() as u32,
                style: 0,
                lpfnWndProc: Some(picker_wnd_proc),
                cbClsExtra: 0,
                cbWndExtra: std::mem::size_of::<isize>() as i32,
                hInstance: hinst,
                hIcon: std::ptr::null_mut(),
                hCursor: std::ptr::null_mut(),
                hbrBackground: std::ptr::null_mut(),
                lpszMenuName: std::ptr::null(),
                lpszClassName: class_name.as_ptr(),
                hIconSm: std::ptr::null_mut(),
            };
            RegisterClassExW(&wc);
        });

        let dpi = unsafe { GetDpiForWindow(main_hwnd) }.max(96);
        let (w, h, x, y) = match mode {
            HudMode::LocationAndColor => {
                let w = scale_px(210, dpi);
                let h = scale_px(48, dpi);
                let (x, y) = calc_hud_pos(w, h);
                (w, h, x, y)
            }
            HudMode::WindowSelect => {
                let w = scale_px(250, dpi);
                let h = scale_px(46, dpi);
                let (x, y) = calc_hud_pos(w, h);
                (w, h, x, y)
            }
            HudMode::RecordingBanner => {
                let w = scale_px(340, dpi);
                let h = scale_px(34, dpi);
                let vx = unsafe { GetSystemMetrics(SM_XVIRTUALSCREEN) };
                let vy = unsafe { GetSystemMetrics(SM_YVIRTUALSCREEN) };
                let vw = unsafe { GetSystemMetrics(SM_CXVIRTUALSCREEN) };
                (w, h, vx + (vw - w) / 2, vy + scale_px(14, dpi))
            }
        };

        let hwnd = unsafe {
            CreateWindowExW(
                WS_EX_TOPMOST
                    | WS_EX_TOOLWINDOW
                    | WS_EX_TRANSPARENT
                    | WS_EX_LAYERED
                    | WS_EX_NOACTIVATE,
                class_name.as_ptr(),
                std::ptr::null(),
                WS_POPUP,
                x,
                y,
                w,
                h,
                std::ptr::null_mut(),
                std::ptr::null_mut(),
                hinst,
                std::ptr::null(),
            )
        };
        if hwnd.is_null() {
            return;
        }

        let mut pt = POINT { x: 0, y: 0 };
        unsafe {
            GetCursorPos(&mut pt);
        }
        let init_rgb = if mode == HudMode::LocationAndColor {
            read_screen_pixel(pt.x, pt.y).unwrap_or(0)
        } else {
            0
        };
        let init_win_label = if mode == HudMode::WindowSelect {
            root_window_at(pt.x, pt.y, main_hwnd)
                .map(|win| describe_window(win).display_label())
                .unwrap_or_else(|| "(no window)".to_string())
        } else {
            String::new()
        };

        let hud = Box::new(HudState {
            font: create_ui_font(dpi),
            mode,
            main_hwnd,
            dpi,
            record_label: banner_text.to_string(),
            last_x: pt.x,
            last_y: pt.y,
            last_rgb: init_rgb,
            last_win_label: init_win_label,
        });

        unsafe {
            SetWindowLongPtrW(hwnd, GWLP_USERDATA, Box::into_raw(hud) as isize);
            SetLayeredWindowAttributes(hwnd, 0, 238, LWA_ALPHA);
            ShowWindow(hwnd, SW_SHOWNOACTIVATE);
            if mode != HudMode::RecordingBanner {
                SetTimer(hwnd, PICKER_TIMER_ID, 25, None);
            }
        }

        self.overlay_hwnd = hwnd;
    }

    pub fn update_banner(&self, text: &str) {
        if self.overlay_hwnd.is_null() {
            return;
        }
        unsafe {
            let ptr = GetWindowLongPtrW(self.overlay_hwnd, GWLP_USERDATA) as *mut HudState;
            if !ptr.is_null() {
                (*ptr).record_label = text.to_string();
                InvalidateRect(self.overlay_hwnd, std::ptr::null(), 0);
            }
        }
    }

    pub fn stop(&mut self) {
        if !self.overlay_hwnd.is_null() {
            unsafe {
                KillTimer(self.overlay_hwnd, PICKER_TIMER_ID);
                DestroyWindow(self.overlay_hwnd);
            }
            self.overlay_hwnd = std::ptr::null_mut();
        }
    }
}

impl Drop for LocationPicker {
    fn drop(&mut self) {
        self.stop();
    }
}

fn calc_hud_pos(w: i32, h: i32) -> (i32, i32) {
    let mut pt = POINT { x: 0, y: 0 };
    unsafe {
        GetCursorPos(&mut pt);
        let vx = GetSystemMetrics(SM_XVIRTUALSCREEN);
        let vy = GetSystemMetrics(SM_YVIRTUALSCREEN);
        let vw = GetSystemMetrics(SM_CXVIRTUALSCREEN);
        let vh = GetSystemMetrics(SM_CYVIRTUALSCREEN);
        let max_x = vx + vw - w - 4;
        let max_y = vy + vh - h - 4;
        let x = if pt.x + 18 + w > vx + vw {
            (pt.x - w - 14).max(vx)
        } else {
            (pt.x + 18).min(max_x)
        };
        let y = if pt.y + 18 + h > vy + vh {
            (pt.y - h - 14).max(vy)
        } else {
            (pt.y + 18).min(max_y)
        };
        (x, y)
    }
}

unsafe extern "system" fn picker_wnd_proc(
    hwnd: HWND,
    msg: u32,
    wparam: WPARAM,
    lparam: LPARAM,
) -> isize {
    match msg {
        WM_TIMER => {
            let mut rc = unsafe { std::mem::zeroed::<RECT>() };
            let mut pt = POINT { x: 0, y: 0 };
            unsafe {
                windows_sys::Win32::UI::WindowsAndMessaging::GetWindowRect(hwnd, &mut rc);
                GetCursorPos(&mut pt);
                let (nx, ny) = calc_hud_pos(rc.right - rc.left, rc.bottom - rc.top);
                if nx != rc.left || ny != rc.top {
                    SetWindowPos(
                        hwnd,
                        HWND_TOPMOST,
                        nx,
                        ny,
                        0,
                        0,
                        SWP_NOSIZE | SWP_NOACTIVATE,
                    );
                }

                let ptr = GetWindowLongPtrW(hwnd, GWLP_USERDATA) as *mut HudState;
                if !ptr.is_null() {
                    let st = &mut *ptr;
                    let needs_repaint = match st.mode {
                        HudMode::LocationAndColor => {
                            let rgb = read_screen_pixel(pt.x, pt.y).unwrap_or(0);
                            if pt.x != st.last_x || pt.y != st.last_y || rgb != st.last_rgb {
                                st.last_x = pt.x;
                                st.last_y = pt.y;
                                st.last_rgb = rgb;
                                true
                            } else {
                                false
                            }
                        }
                        HudMode::WindowSelect => {
                            let info = root_window_at(pt.x, pt.y, st.main_hwnd)
                                .map(|w| describe_window(w).display_label())
                                .unwrap_or_else(|| "(no window)".to_string());
                            if info != st.last_win_label {
                                st.last_win_label = info;
                                true
                            } else {
                                false
                            }
                        }
                        HudMode::RecordingBanner => false,
                    };
                    if needs_repaint {
                        InvalidateRect(hwnd, std::ptr::null(), 0);
                    }
                }
            }
            0
        }
        WM_ERASEBKGND => 1,
        WM_PAINT => {
            let mut ps = unsafe { std::mem::zeroed::<PAINTSTRUCT>() };
            let screen_hdc = unsafe { BeginPaint(hwnd, &mut ps) };
            let mut rc = unsafe { std::mem::zeroed::<RECT>() };
            unsafe {
                windows_sys::Win32::UI::WindowsAndMessaging::GetClientRect(hwnd, &mut rc);
                let w = (rc.right - rc.left).max(1);
                let h = (rc.bottom - rc.top).max(1);

                // Double-buffer into an offscreen DC so background + text + swatch blit atomically.
                let mem_dc = CreateCompatibleDC(screen_hdc);
                let mem_bmp = if !mem_dc.is_null() {
                    CreateCompatibleBitmap(screen_hdc, w, h)
                } else {
                    std::ptr::null_mut()
                };
                let old_bmp = if !mem_dc.is_null() && !mem_bmp.is_null() {
                    SelectObject(mem_dc, mem_bmp as _)
                } else {
                    std::ptr::null_mut()
                };
                let hdc = if !old_bmp.is_null() { mem_dc } else { screen_hdc };

                let bg_brush = CreateSolidBrush(GetSysColor(COLOR_INFOBK));
                FillRect(hdc, &rc, bg_brush);
                DeleteObject(bg_brush as _);

                let border_brush = GetStockObject(DKGRAY_BRUSH);
                FrameRect(hdc, &rc, border_brush as _);

                let ptr = GetWindowLongPtrW(hwnd, GWLP_USERDATA) as *const HudState;
                if !ptr.is_null() {
                    let st = &*ptr;
                    let old_font = if !st.font.is_null() {
                        SelectObject(hdc, st.font as _)
                    } else {
                        std::ptr::null_mut()
                    };
                    SetBkMode(hdc, TRANSPARENT as i32);
                    SetTextColor(hdc, GetSysColor(COLOR_INFOTEXT));

                    let pad = scale_px(8, st.dpi);
                    let mut text_rc = RECT {
                        left: rc.left + pad,
                        top: rc.top + scale_px(4, st.dpi),
                        right: rc.right - pad,
                        bottom: rc.bottom - scale_px(4, st.dpi),
                    };

                    let label = match st.mode {
                        HudMode::LocationAndColor => {
                            let rgb = st.last_rgb;
                            let sw = scale_px(18, st.dpi);
                            let swatch_rc = RECT {
                                left: rc.right - pad - sw,
                                top: rc.bottom - scale_px(24, st.dpi),
                                right: rc.right - pad,
                                bottom: rc.bottom - scale_px(24, st.dpi) + sw,
                            };
                            let bgr =
                                ((rgb & 0xFF) << 16) | (rgb & 0xFF00) | ((rgb >> 16) & 0xFF);
                            let swatch_brush = CreateSolidBrush(bgr);
                            FillRect(hdc, &swatch_rc, swatch_brush);
                            DeleteObject(swatch_brush as _);
                            FrameRect(hdc, &swatch_rc, border_brush as _);
                            format!(
                                "Click or Esc to pick\nX: {}  Y: {}  {}",
                                st.last_x,
                                st.last_y,
                                format_rgb_hex(rgb)
                            )
                        }
                        HudMode::WindowSelect => {
                            let short: String = st.last_win_label.chars().take(34).collect();
                            format!("Click window or Esc:\n{short}")
                        }
                        HudMode::RecordingBanner => st.record_label.clone(),
                    };

                    let mut wide = to_wide(&label);
                    DrawTextW(
                        hdc,
                        wide.as_mut_ptr(),
                        (wide.len() - 1) as i32,
                        &mut text_rc,
                        DT_LEFT | DT_VCENTER,
                    );

                    if !old_font.is_null() {
                        SelectObject(hdc, old_font);
                    }
                }

                if !old_bmp.is_null() {
                    BitBlt(screen_hdc, 0, 0, w, h, mem_dc, 0, 0, SRCCOPY);
                    SelectObject(mem_dc, old_bmp);
                }
                if !mem_bmp.is_null() {
                    DeleteObject(mem_bmp as _);
                }
                if !mem_dc.is_null() {
                    DeleteDC(mem_dc);
                }

                EndPaint(hwnd, &ps);
            }
            0
        }
        WM_DESTROY => {
            let ptr = unsafe { GetWindowLongPtrW(hwnd, GWLP_USERDATA) as *mut HudState };
            if !ptr.is_null() {
                unsafe {
                    SetWindowLongPtrW(hwnd, GWLP_USERDATA, 0);
                    let st = Box::from_raw(ptr);
                    if !st.font.is_null() {
                        DeleteObject(st.font as _);
                    }
                }
            }
            0
        }
        _ => unsafe { DefWindowProcW(hwnd, msg, wparam, lparam) },
    }
}
