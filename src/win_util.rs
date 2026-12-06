use std::ffi::OsStr;
use std::os::windows::ffi::OsStrExt;
use std::time::{SystemTime, UNIX_EPOCH};
use windows_sys::Win32::Foundation::{CloseHandle, HINSTANCE, HWND, SYSTEMTIME};
use windows_sys::Win32::Graphics::Gdi::{
    CLEARTYPE_QUALITY, CLIP_DEFAULT_PRECIS, CreateFontW, DEFAULT_CHARSET, DEFAULT_PITCH,
    FF_DONTCARE, HFONT, OUT_DEFAULT_PRECIS,
};
use windows_sys::Win32::System::SystemInformation::GetLocalTime;
use windows_sys::Win32::System::Threading::{
    OpenProcess, PROCESS_QUERY_LIMITED_INFORMATION, QueryFullProcessImageNameW,
};
use windows_sys::Win32::UI::WindowsAndMessaging::{
    GetClassNameW, GetSystemMetrics, GetWindowTextLengthW, GetWindowTextW,
    GetWindowThreadProcessId, HICON, IMAGE_ICON, LR_DEFAULTCOLOR, LoadImageW, MB_ICONERROR, MB_OK,
    MessageBoxW, SM_CXICON, SM_CXSMICON, SM_CYICON, SM_CYSMICON, SetWindowTextW,
};

/// Convert a Rust string slice into a null-terminated UTF-16 buffer for Win32 APIs.
pub fn to_wide(s: &str) -> Vec<u16> {
    OsStr::new(s)
        .encode_wide()
        .chain(std::iter::once(0))
        .collect()
}

/// Read the UTF-8 text of a Win32 window or control.
pub fn get_window_text(hwnd: HWND) -> String {
    unsafe {
        let len = GetWindowTextLengthW(hwnd);
        if len <= 0 {
            return String::new();
        }
        let mut buf = vec![0u16; (len as usize) + 1];
        let copied = GetWindowTextW(hwnd, buf.as_mut_ptr(), buf.len() as i32);
        if copied <= 0 {
            return String::new();
        }
        String::from_utf16_lossy(&buf[..copied as usize])
    }
}

/// Read the Win32 class name of a window.
pub fn get_window_class(hwnd: HWND) -> String {
    let mut buf = [0u16; 256];
    let len = unsafe { GetClassNameW(hwnd, buf.as_mut_ptr(), buf.len() as i32) };
    if len <= 0 {
        String::new()
    } else {
        String::from_utf16_lossy(&buf[..len as usize])
    }
}

/// Read the executable filename (e.g. `"notepad.exe"`) of the process owning `hwnd`.
pub fn get_window_exe_name(hwnd: HWND) -> String {
    let mut pid: u32 = 0;
    unsafe {
        GetWindowThreadProcessId(hwnd, &mut pid);
    }
    if pid == 0 {
        return String::new();
    }
    let proc_handle = unsafe { OpenProcess(PROCESS_QUERY_LIMITED_INFORMATION, 0, pid) };
    if proc_handle.is_null() {
        return String::new();
    }
    let mut buf = [0u16; 512];
    let mut len = buf.len() as u32;
    let ok = unsafe { QueryFullProcessImageNameW(proc_handle, 0, buf.as_mut_ptr(), &mut len) };
    unsafe {
        CloseHandle(proc_handle);
    }
    if ok == 0 || len == 0 {
        return String::new();
    }
    let full = String::from_utf16_lossy(&buf[..len as usize]);
    std::path::Path::new(&full)
        .file_name()
        .map(|n| n.to_string_lossy().into_owned())
        .unwrap_or_default()
}

/// Set the text of a Win32 window or control.
pub fn set_window_text(hwnd: HWND, text: &str) {
    let wide = to_wide(text);
    unsafe {
        SetWindowTextW(hwnd, wide.as_ptr());
    }
}

/// Scale a 96-DPI logical pixel value to the target window DPI.
pub fn scale_px(px: i32, dpi: u32) -> i32 {
    (px * dpi as i32 + 48) / 96
}

/// Create the standard 9pt Segoe UI interface font scaled to `dpi`.
pub fn create_ui_font(dpi: u32) -> HFONT {
    let height = -((9 * dpi as i32 + 36) / 72);
    let face = to_wide("Segoe UI");
    unsafe {
        CreateFontW(
            height,
            0,
            0,
            0,
            400,
            0,
            0,
            0,
            DEFAULT_CHARSET as u32,
            OUT_DEFAULT_PRECIS as u32,
            CLIP_DEFAULT_PRECIS as u32,
            CLEARTYPE_QUALITY as u32,
            (DEFAULT_PITCH | FF_DONTCARE) as u32,
            face.as_ptr(),
        )
    }
}

/// Display a native Win32 error dialog.
pub fn show_error(parent: HWND, title: &str, msg: &str) {
    let title_w = to_wide(title);
    let msg_w = to_wide(msg);
    unsafe {
        MessageBoxW(
            parent,
            msg_w.as_ptr(),
            title_w.as_ptr(),
            MB_OK | MB_ICONERROR,
        );
    }
}

/// Format packed `0x00RRGGBB` color as `#RRGGBB`.
pub fn format_rgb_hex(rgb: u32) -> String {
    format!("#{:06X}", rgb & 0x00FF_FFFF)
}

/// Parse `#RRGGBB` or `RRGGBB` into packed `0x00RRGGBB`.
pub fn parse_rgb_hex(s: &str) -> Option<u32> {
    let trimmed = s.trim().trim_start_matches('#');
    if trimmed.len() != 6 {
        return None;
    }
    u32::from_str_radix(trimmed, 16)
        .ok()
        .map(|v| v & 0x00FF_FFFF)
}

/// Return current local time in minutes since midnight (`0..1440`) and seconds within minute.
pub fn current_local_time_hms() -> (u16, u16, u16) {
    let mut st = unsafe { std::mem::zeroed::<SYSTEMTIME>() };
    unsafe {
        GetLocalTime(&mut st);
    }
    (st.wHour, st.wMinute, st.wSecond)
}

/// Parse `"HH:MM"` into minutes since midnight (`0..=1439`).
pub fn parse_hhmm(s: &str) -> Option<u16> {
    let (h_str, m_str) = s.trim().split_once(':')?;
    let h: u16 = h_str.trim().parse().ok()?;
    let m: u16 = m_str.trim().parse().ok()?;
    if h < 24 && m < 60 {
        Some(h * 60 + m)
    } else {
        None
    }
}

/// Format minutes since midnight (`0..=1439`) as `"HH:MM"`.
pub fn format_hhmm(mins: u16) -> String {
    let clamped = mins % 1440;
    format!("{:02}:{:02}", clamped / 60, clamped % 60)
}

/// Load large and small application icons from embedded PE resource ID 1.
pub fn load_res_icons(hinst: HINSTANCE) -> (HICON, HICON) {
    let res_id = std::ptr::without_provenance::<u16>(1);
    unsafe {
        let big = LoadImageW(
            hinst,
            res_id,
            IMAGE_ICON,
            GetSystemMetrics(SM_CXICON),
            GetSystemMetrics(SM_CYICON),
            LR_DEFAULTCOLOR,
        ) as HICON;
        let small = LoadImageW(
            hinst,
            res_id,
            IMAGE_ICON,
            GetSystemMetrics(SM_CXSMICON),
            GetSystemMetrics(SM_CYSMICON),
            LR_DEFAULTCOLOR,
        ) as HICON;
        (big, small)
    }
}

/// Choose a pseudo-random index in `0..len` using timestamp entropy.
pub fn pick_random_index(len: usize) -> usize {
    if len <= 1 {
        return 0;
    }
    let nanos = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map_or(0x9E37_79B9_7F4A_7C15, |d| d.as_nanos() as u64);
    let mixed = (nanos ^ (nanos >> 30)).wrapping_mul(0xBF58_476D_1CE4_E5B9);
    ((mixed ^ (mixed >> 27)) as usize) % len
}

#[cfg(test)]
mod tests {
    use super::*;
    use windows_sys::Win32::System::LibraryLoader::GetModuleHandleW;
    use windows_sys::Win32::UI::WindowsAndMessaging::DestroyIcon;

    #[test]
    fn loads_embedded_icons_from_resource_id_1() {
        let hinst = unsafe { GetModuleHandleW(std::ptr::null()) as HINSTANCE };
        let (big, small) = load_res_icons(hinst);
        assert!(!big.is_null(), "expected big icon from PE resource ID 1");
        assert!(!small.is_null(), "expected small icon from PE resource ID 1");
        unsafe {
            DestroyIcon(big);
            DestroyIcon(small);
        }
    }
}
