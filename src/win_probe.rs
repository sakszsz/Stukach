use std::sync::OnceLock;
use windows_sys::Win32::Foundation::{HWND, LPARAM, POINT, RECT, WPARAM};
use windows_sys::Win32::Graphics::Gdi::{
    ClientToScreen, CreatePen, CreateSolidBrush, DeleteObject, Ellipse, FillRect, GetDC, GetPixel,
    GetStockObject, LineTo, MoveToEx, NULL_BRUSH, PAINTSTRUCT, PS_SOLID, ReleaseDC, ScreenToClient,
    SelectObject, BeginPaint, EndPaint,
};
use windows_sys::Win32::System::LibraryLoader::GetModuleHandleW;
use windows_sys::Win32::UI::WindowsAndMessaging::{
    CreateWindowExW, DefWindowProcW, DestroyWindow, EnumWindows, GA_ROOT, GetAncestor,
    GetWindowLongPtrW, GWLP_USERDATA, IsIconic, IsWindow, IsWindowVisible,
    KillTimer, LWA_COLORKEY, RegisterClassExW, SW_SHOWNOACTIVATE, SetLayeredWindowAttributes,
    SetTimer, SetWindowLongPtrW, ShowWindow, WM_DESTROY, WM_ERASEBKGND, WM_PAINT, WM_TIMER,
    WNDCLASSEXW, WS_EX_LAYERED, WS_EX_NOACTIVATE, WS_EX_TOOLWINDOW, WS_EX_TOPMOST,
    WS_EX_TRANSPARENT, WS_POPUP, WindowFromPoint,
};

use crate::config::WindowBinding;
use crate::win_util::{get_window_class, get_window_exe_name, get_window_text, to_wide};

const CLR_INVALID: u32 = 0xFFFF_FFFF;
const HIGHLIGHT_TIMER_ID: usize = 7;
static HIGHLIGHT_CLASS_REG: OnceLock<()> = OnceLock::new();

/// Read pixel at screen coordinates `(x, y)` and return `0x00RRGGBB`.
pub fn read_screen_pixel(x: i32, y: i32) -> Option<u32> {
    unsafe {
        let hdc = GetDC(std::ptr::null_mut());
        if hdc.is_null() {
            return None;
        }
        let colorref = GetPixel(hdc, x, y);
        ReleaseDC(std::ptr::null_mut(), hdc);
        if colorref == CLR_INVALID {
            return None;
        }
        let r = colorref & 0xFF;
        let g = (colorref >> 8) & 0xFF;
        let b = (colorref >> 16) & 0xFF;
        Some((r << 16) | (g << 8) | b)
    }
}

/// Compare two `0x00RRGGBB` colors with per-channel tolerance `0..=255`.
pub fn color_matches(actual: u32, target: u32, tolerance: u8) -> bool {
    let tol = tolerance as i32;
    let ar = ((actual >> 16) & 0xFF) as i32;
    let ag = ((actual >> 8) & 0xFF) as i32;
    let ab = (actual & 0xFF) as i32;

    let tr = ((target >> 16) & 0xFF) as i32;
    let tg = ((target >> 8) & 0xFF) as i32;
    let tb = (target & 0xFF) as i32;

    (ar - tr).abs() <= tol && (ag - tg).abs() <= tol && (ab - tb).abs() <= tol
}

pub fn root_window_at(x: i32, y: i32, ignore_hwnd: HWND) -> Option<HWND> {
    unsafe {
        let pt = POINT { x, y };
        let child = WindowFromPoint(pt);
        if child.is_null() {
            return None;
        }
        let root = GetAncestor(child, GA_ROOT);
        let target = if root.is_null() { child } else { root };
        if target.is_null() || target == ignore_hwnd {
            return None;
        }
        Some(target)
    }
}

pub fn describe_window(hwnd: HWND) -> WindowBinding {
    WindowBinding {
        enabled: true,
        title: get_window_text(hwnd),
        class_name: get_window_class(hwnd),
        exe_name: get_window_exe_name(hwnd),
        hwnd_raw: hwnd as isize,
    }
}

pub fn resolve_window(binding: &WindowBinding) -> Option<HWND> {
    if binding.hwnd_raw != 0 {
        let cand = binding.hwnd_raw as HWND;
        if unsafe { IsWindow(cand) } != 0 && unsafe { IsWindowVisible(cand) } != 0 {
            let exe_ok = binding.exe_name.is_empty()
                || get_window_exe_name(cand).eq_ignore_ascii_case(&binding.exe_name);
            let cls_ok =
                binding.class_name.is_empty() || get_window_class(cand) == binding.class_name;
            if exe_ok && cls_ok {
                return Some(cand);
            }
        }
    }

    if binding.exe_name.is_empty() && binding.class_name.is_empty() && binding.title.is_empty() {
        return None;
    }

    struct Search<'a> {
        binding: &'a WindowBinding,
        best_exact: Option<HWND>,
        best_fallback: Option<HWND>,
    }

    unsafe extern "system" fn enum_proc(hwnd: HWND, lparam: LPARAM) -> i32 {
        let search = unsafe { &mut *(lparam as *mut Search<'_>) };
        if unsafe { IsWindowVisible(hwnd) } == 0 {
            return 1;
        }
        if !search.binding.exe_name.is_empty()
            && !get_window_exe_name(hwnd).eq_ignore_ascii_case(&search.binding.exe_name)
        {
            return 1;
        }
        if !search.binding.class_name.is_empty()
            && get_window_class(hwnd) != search.binding.class_name
        {
            return 1;
        }
        let title = get_window_text(hwnd);
        if !search.binding.title.is_empty() && title == search.binding.title {
            search.best_exact = Some(hwnd);
            return 0;
        }
        if search.best_fallback.is_none() {
            search.best_fallback = Some(hwnd);
        }
        1
    }

    let mut search = Search {
        binding,
        best_exact: None,
        best_fallback: None,
    };
    unsafe {
        EnumWindows(Some(enum_proc), &mut search as *mut _ as LPARAM);
    }
    search.best_exact.or(search.best_fallback)
}

pub fn window_client_to_screen(hwnd: HWND, x: i32, y: i32) -> Option<(i32, i32)> {
    unsafe {
        if IsWindow(hwnd) == 0 || IsIconic(hwnd) != 0 {
            return None;
        }
        let mut pt = POINT { x, y };
        if ClientToScreen(hwnd, &mut pt) == 0 {
            return None;
        }
        Some((pt.x, pt.y))
    }
}

pub fn screen_to_window_client(hwnd: HWND, x: i32, y: i32) -> Option<(i32, i32)> {
    unsafe {
        if IsWindow(hwnd) == 0 || IsIconic(hwnd) != 0 {
            return None;
        }
        let mut pt = POINT { x, y };
        if ScreenToClient(hwnd, &mut pt) == 0 {
            return None;
        }
        Some((pt.x, pt.y))
    }
}

// --- Click-through Highlight Overlay ---

struct HighlightData {
    p1: (i32, i32),
    p2: Option<(i32, i32)>,
}

pub struct HighlightOverlay {
    hwnd: HWND,
}

impl HighlightOverlay {
    pub fn new() -> Self {
        Self {
            hwnd: std::ptr::null_mut(),
        }
    }

    pub fn show(&mut self, p1: (i32, i32), p2: Option<(i32, i32)>) {
        self.hide();

        let hinst = unsafe { GetModuleHandleW(std::ptr::null()) as _ };
        let class_name = to_wide("StukachHighlight");
        HIGHLIGHT_CLASS_REG.get_or_init(|| unsafe {
            let wc = WNDCLASSEXW {
                cbSize: std::mem::size_of::<WNDCLASSEXW>() as u32,
                style: 0,
                lpfnWndProc: Some(highlight_wnd_proc),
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

        let pad = 26;
        let (min_x, max_x, min_y, max_y) = match p2 {
            Some((x2, y2)) => (
                p1.0.min(x2) - pad,
                p1.0.max(x2) + pad,
                p1.1.min(y2) - pad,
                p1.1.max(y2) + pad,
            ),
            None => (p1.0 - pad, p1.0 + pad, p1.1 - pad, p1.1 + pad),
        };
        let w = (max_x - min_x).max(52);
        let h = (max_y - min_y).max(52);

        let data = Box::new(HighlightData {
            p1: (p1.0 - min_x, p1.1 - min_y),
            p2: p2.map(|(x2, y2)| (x2 - min_x, y2 - min_y)),
        });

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
                min_x,
                min_y,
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
        unsafe {
            SetWindowLongPtrW(hwnd, GWLP_USERDATA, Box::into_raw(data) as isize);
            // Black (0x000000) is fully transparent via LWA_COLORKEY
            SetLayeredWindowAttributes(hwnd, 0x0000_0000, 0, LWA_COLORKEY);
            ShowWindow(hwnd, SW_SHOWNOACTIVATE);
            SetTimer(hwnd, HIGHLIGHT_TIMER_ID, 1200, None);
        }
        self.hwnd = hwnd;
    }

    pub fn hide(&mut self) {
        if !self.hwnd.is_null() && unsafe { IsWindow(self.hwnd) } != 0 {
            unsafe {
                KillTimer(self.hwnd, HIGHLIGHT_TIMER_ID);
                DestroyWindow(self.hwnd);
            }
        }
        self.hwnd = std::ptr::null_mut();
    }
}

impl Drop for HighlightOverlay {
    fn drop(&mut self) {
        self.hide();
    }
}

unsafe extern "system" fn highlight_wnd_proc(
    hwnd: HWND,
    msg: u32,
    wparam: WPARAM,
    lparam: LPARAM,
) -> isize {
    match msg {
        WM_TIMER => {
            unsafe {
                KillTimer(hwnd, HIGHLIGHT_TIMER_ID);
                DestroyWindow(hwnd);
            }
            0
        }
        WM_ERASEBKGND => 1,
        WM_PAINT => {
            let mut ps = unsafe { std::mem::zeroed::<PAINTSTRUCT>() };
            let hdc = unsafe { BeginPaint(hwnd, &mut ps) };
            let mut rc = unsafe { std::mem::zeroed::<RECT>() };
            unsafe {
                windows_sys::Win32::UI::WindowsAndMessaging::GetClientRect(hwnd, &mut rc);
                let black = CreateSolidBrush(0x0000_0000);
                FillRect(hdc, &rc, black);
                DeleteObject(black as _);

                let ptr = GetWindowLongPtrW(hwnd, GWLP_USERDATA) as *const HighlightData;
                if !ptr.is_null() {
                    let d = &*ptr;
                    let old_brush = SelectObject(hdc, GetStockObject(NULL_BRUSH));
                    let red_pen = CreatePen(PS_SOLID, 3, 0x0028_28FF); // COLORREF BGR -> red
                    let old_pen = SelectObject(hdc, red_pen as _);

                    if let Some((x2, y2)) = d.p2 {
                        MoveToEx(hdc, d.p1.0, d.p1.1, std::ptr::null_mut());
                        LineTo(hdc, x2, y2);
                    }
                    draw_target_reticle(hdc, d.p1.0, d.p1.1);

                    if let Some((x2, y2)) = d.p2 {
                        let green_pen = CreatePen(PS_SOLID, 3, 0x0030_D020);
                        SelectObject(hdc, green_pen as _);
                        draw_target_reticle(hdc, x2, y2);
                        SelectObject(hdc, old_pen);
                        DeleteObject(green_pen as _);
                    } else {
                        SelectObject(hdc, old_pen);
                    }

                    DeleteObject(red_pen as _);
                    SelectObject(hdc, old_brush);
                }
                EndPaint(hwnd, &ps);
            }
            0
        }
        WM_DESTROY => {
            let ptr = unsafe { GetWindowLongPtrW(hwnd, GWLP_USERDATA) as *mut HighlightData };
            if !ptr.is_null() {
                unsafe {
                    SetWindowLongPtrW(hwnd, GWLP_USERDATA, 0);
                    drop(Box::from_raw(ptr));
                }
            }
            0
        }
        _ => unsafe { DefWindowProcW(hwnd, msg, wparam, lparam) },
    }
}

unsafe fn draw_target_reticle(hdc: windows_sys::Win32::Graphics::Gdi::HDC, x: i32, y: i32) {
    unsafe {
        Ellipse(hdc, x - 16, y - 16, x + 16, y + 16);
        MoveToEx(hdc, x - 22, y, std::ptr::null_mut());
        LineTo(hdc, x + 22, y);
        MoveToEx(hdc, x, y - 22, std::ptr::null_mut());
        LineTo(hdc, x, y + 22);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn color_tolerance_checks_per_channel() {
        assert!(color_matches(0x0010_2030, 0x0015_2535, 5));
        assert!(!color_matches(0x0010_2030, 0x0016_2030, 5));
        assert!(color_matches(0x00FF_00AA, 0x00FF_00AA, 0));
    }
}
