#![allow(non_snake_case, dead_code)]

use std::ffi::c_void;
use std::ptr::null_mut;

pub type HWND = *mut c_void;
pub type HDC = *mut c_void;
pub type HBITMAP = *mut c_void;
pub type HINSTANCE = *mut c_void;
pub type HCURSOR = *mut c_void;
pub type HICON = *mut c_void;
pub type HBRUSH = *mut c_void;
pub type HANDLE = *mut c_void;
pub type BOOL = i32;
pub type UINT = u32;
pub type DWORD = u32;
pub type WPARAM = usize;
pub type LPARAM = isize;
pub type LRESULT = isize;
pub type ATOM = u16;
pub type WNDPROC = Option<unsafe extern "system" fn(HWND, UINT, WPARAM, LPARAM) -> LRESULT>;

pub const WS_POPUP: DWORD = 0x80000000;
pub const WS_EX_TOPMOST: DWORD = 0x00000008;
pub const WS_EX_TRANSPARENT: DWORD = 0x00000020;
pub const WS_EX_TOOLWINDOW: DWORD = 0x00000080;
pub const WS_EX_LAYERED: DWORD = 0x00080000;
pub const WS_EX_NOACTIVATE: DWORD = 0x08000000;

pub const SW_HIDE: i32 = 0;
pub const SW_SHOWNOACTIVATE: i32 = 4;
pub const HWND_TOPMOST: HWND = (-1isize) as HWND;
pub const SWP_NOSIZE: UINT = 0x0001;
pub const SWP_NOACTIVATE: UINT = 0x0010;
pub const ULW_ALPHA: DWORD = 0x00000002;
pub const AC_SRC_OVER: u8 = 0;
pub const AC_SRC_ALPHA: u8 = 1;

pub const SM_XVIRTUALSCREEN: i32 = 76;
pub const SM_YVIRTUALSCREEN: i32 = 77;
pub const SM_CXVIRTUALSCREEN: i32 = 78;
pub const SM_CYVIRTUALSCREEN: i32 = 79;
pub const LOGPIXELSX: i32 = 88;
pub const BI_RGB: DWORD = 0;
pub const DIB_RGB_COLORS: UINT = 0;

pub const WM_DESTROY: UINT = 0x0002;
pub const WM_ERASEBKGND: UINT = 0x0014;
pub const WM_MOUSEACTIVATE: UINT = 0x0021;
pub const WM_DISPLAYCHANGE: UINT = 0x007E;
pub const WM_NCHITTEST: UINT = 0x0084;
pub const WM_TIMER: UINT = 0x0113;
pub const WM_MOUSEMOVE: UINT = 0x0200;
pub const WM_LBUTTONDOWN: UINT = 0x0201;
pub const WM_LBUTTONUP: UINT = 0x0202;
pub const WM_EXITSIZEMOVE: UINT = 0x0232;
pub const WM_MOUSELEAVE: UINT = 0x02A3;
pub const WM_APP: UINT = 0x8000;

pub const MA_NOACTIVATE: LRESULT = 3;
pub const HTTRANSPARENT: LRESULT = -1;
pub const HTCLIENT: LRESULT = 1;
pub const HTCAPTION: LRESULT = 2;
pub const TME_LEAVE: DWORD = 0x00000002;
pub const IDC_ARROW: *const u16 = 32512 as *const u16;
pub const IDC_HAND: *const u16 = 32649 as *const u16;
pub const ERROR_ALREADY_EXISTS: DWORD = 183;

pub const WDA_NONE: DWORD = 0x0;
pub const WDA_EXCLUDEFROMCAPTURE: DWORD = 0x11;
pub const DPI_AWARENESS_CONTEXT_PER_MONITOR_AWARE_V2: *mut c_void = (-4isize) as *mut c_void;

#[repr(C)]
#[derive(Clone, Copy, Default)]
pub struct POINT {
    pub x: i32,
    pub y: i32,
}

#[repr(C)]
#[derive(Clone, Copy, Default)]
pub struct SIZE {
    pub cx: i32,
    pub cy: i32,
}

#[repr(C)]
#[derive(Clone, Copy, Default)]
pub struct RECT {
    pub left: i32,
    pub top: i32,
    pub right: i32,
    pub bottom: i32,
}

#[repr(C)]
pub struct MSG {
    pub hwnd: HWND,
    pub message: UINT,
    pub wParam: WPARAM,
    pub lParam: LPARAM,
    pub time: DWORD,
    pub pt: POINT,
}

#[repr(C)]
pub struct WNDCLASSEXW {
    pub cbSize: UINT,
    pub style: UINT,
    pub lpfnWndProc: WNDPROC,
    pub cbClsExtra: i32,
    pub cbWndExtra: i32,
    pub hInstance: HINSTANCE,
    pub hIcon: HICON,
    pub hCursor: HCURSOR,
    pub hbrBackground: HBRUSH,
    pub lpszMenuName: *const u16,
    pub lpszClassName: *const u16,
    pub hIconSm: HICON,
}

#[repr(C)]
pub struct BLENDFUNCTION {
    pub BlendOp: u8,
    pub BlendFlags: u8,
    pub SourceConstantAlpha: u8,
    pub AlphaFormat: u8,
}

#[repr(C)]
pub struct BITMAPINFOHEADER {
    pub biSize: DWORD,
    pub biWidth: i32,
    pub biHeight: i32,
    pub biPlanes: u16,
    pub biBitCount: u16,
    pub biCompression: DWORD,
    pub biSizeImage: DWORD,
    pub biXPelsPerMeter: i32,
    pub biYPelsPerMeter: i32,
    pub biClrUsed: DWORD,
    pub biClrImportant: DWORD,
}

#[repr(C)]
pub struct BITMAPINFO {
    pub bmiHeader: BITMAPINFOHEADER,
    pub bmiColors: [DWORD; 1],
}

#[repr(C)]
pub struct TRACKMOUSEEVENT {
    pub cbSize: DWORD,
    pub dwFlags: DWORD,
    pub hwndTrack: HWND,
    pub dwHoverTime: DWORD,
}

#[repr(C)]
pub struct GdiplusStartupInput {
    pub GdiplusVersion: u32,
    pub DebugEventCallback: *mut c_void,
    pub SuppressBackgroundThread: BOOL,
    pub SuppressExternalCodecs: BOOL,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RectF {
    pub x: f32,
    pub y: f32,
    pub width: f32,
    pub height: f32,
}

#[link(name = "user32")]
extern "system" {
    pub fn RegisterClassExW(lpwcx: *const WNDCLASSEXW) -> ATOM;
    pub fn CreateWindowExW(
        dwExStyle: DWORD, lpClassName: *const u16, lpWindowName: *const u16, dwStyle: DWORD,
        x: i32, y: i32, nWidth: i32, nHeight: i32, hWndParent: HWND, hMenu: *mut c_void,
        hInstance: HINSTANCE, lpParam: *mut c_void,
    ) -> HWND;
    pub fn DefWindowProcW(hWnd: HWND, Msg: UINT, wParam: WPARAM, lParam: LPARAM) -> LRESULT;
    pub fn GetMessageW(lpMsg: *mut MSG, hWnd: HWND, wMsgFilterMin: UINT, wMsgFilterMax: UINT) -> BOOL;
    pub fn TranslateMessage(lpMsg: *const MSG) -> BOOL;
    pub fn DispatchMessageW(lpMsg: *const MSG) -> LRESULT;
    pub fn PostMessageW(hWnd: HWND, Msg: UINT, wParam: WPARAM, lParam: LPARAM) -> BOOL;
    pub fn PostQuitMessage(nExitCode: i32);
    pub fn ShowWindow(hWnd: HWND, nCmdShow: i32) -> BOOL;
    pub fn SetWindowPos(hWnd: HWND, hWndInsertAfter: HWND, x: i32, y: i32, cx: i32, cy: i32, uFlags: UINT) -> BOOL;
    pub fn GetWindowRect(hWnd: HWND, lpRect: *mut RECT) -> BOOL;
    pub fn GetClientRect(hWnd: HWND, lpRect: *mut RECT) -> BOOL;
    pub fn ScreenToClient(hWnd: HWND, lpPoint: *mut POINT) -> BOOL;
    pub fn GetCursorPos(lpPoint: *mut POINT) -> BOOL;
    pub fn SetCapture(hWnd: HWND) -> HWND;
    pub fn ReleaseCapture() -> BOOL;
    pub fn TrackMouseEvent(lpEventTrack: *mut TRACKMOUSEEVENT) -> BOOL;
    pub fn SetTimer(hWnd: HWND, nIDEvent: usize, uElapse: UINT, lpTimerFunc: *mut c_void) -> usize;
    pub fn LoadCursorW(hInstance: HINSTANCE, lpCursorName: *const u16) -> HCURSOR;
    pub fn GetSystemMetrics(nIndex: i32) -> i32;
    pub fn GetDC(hWnd: HWND) -> HDC;
    pub fn ReleaseDC(hWnd: HWND, hDC: HDC) -> i32;
    pub fn UpdateLayeredWindow(
        hWnd: HWND, hdcDst: HDC, pptDst: *const POINT, psize: *const SIZE, hdcSrc: HDC,
        pptSrc: *const POINT, crKey: DWORD, pblend: *const BLENDFUNCTION, dwFlags: DWORD,
    ) -> BOOL;
    pub fn SetWindowDisplayAffinity(hWnd: HWND, dwAffinity: DWORD) -> BOOL;
    pub fn GetForegroundWindow() -> HWND;
    pub fn GetWindowThreadProcessId(hWnd: HWND, lpdwProcessId: *mut DWORD) -> DWORD;
    pub fn SetProcessDpiAwarenessContext(value: *mut c_void) -> BOOL;
    pub fn MessageBoxW(hWnd: HWND, lpText: *const u16, lpCaption: *const u16, uType: UINT) -> i32;
    fn OpenClipboard(hWndNewOwner: HWND) -> BOOL;
    fn EmptyClipboard() -> BOOL;
    fn SetClipboardData(uFormat: UINT, hMem: HANDLE) -> HANDLE;
    fn CloseClipboard() -> BOOL;
}

#[link(name = "gdi32")]
extern "system" {
    pub fn CreateCompatibleDC(hdc: HDC) -> HDC;
    pub fn DeleteDC(hdc: HDC) -> BOOL;
    pub fn CreateDIBSection(hdc: HDC, pbmi: *const BITMAPINFO, usage: UINT, ppvBits: *mut *mut c_void, hSection: HANDLE, offset: DWORD) -> HBITMAP;
    pub fn SelectObject(hdc: HDC, h: *mut c_void) -> *mut c_void;
    pub fn DeleteObject(ho: *mut c_void) -> BOOL;
    pub fn GetDeviceCaps(hdc: HDC, index: i32) -> i32;
}

#[link(name = "kernel32")]
extern "system" {
    pub fn GetModuleHandleW(lpModuleName: *const u16) -> HINSTANCE;
    pub fn CreateMutexW(lpMutexAttributes: *const c_void, bInitialOwner: BOOL, lpName: *const u16) -> HANDLE;
    pub fn GetLastError() -> DWORD;
    pub fn CloseHandle(hObject: HANDLE) -> BOOL;
    pub fn GetTickCount64() -> u64;
    pub fn OpenProcess(dwDesiredAccess: DWORD, bInheritHandle: BOOL, dwProcessId: DWORD) -> HANDLE;
    pub fn QueryFullProcessImageNameW(hProcess: HANDLE, dwFlags: DWORD, lpExeName: *mut u16, lpdwSize: *mut DWORD) -> BOOL;
    fn GlobalAlloc(uFlags: UINT, dwBytes: usize) -> HANDLE;
    fn GlobalLock(hMem: HANDLE) -> *mut c_void;
    fn GlobalUnlock(hMem: HANDLE) -> BOOL;
}

#[link(name = "advapi32")]
extern "system" {
    fn RegCreateKeyExW(
        hKey: *mut c_void, lpSubKey: *const u16, Reserved: DWORD, lpClass: *mut u16,
        dwOptions: DWORD, samDesired: DWORD, lpSecurityAttributes: *const c_void,
        phkResult: *mut *mut c_void, lpdwDisposition: *mut DWORD,
    ) -> i32;
    fn RegSetValueExW(hKey: *mut c_void, lpValueName: *const u16, Reserved: DWORD, dwType: DWORD, lpData: *const u8, cbData: DWORD) -> i32;
    fn RegCloseKey(hKey: *mut c_void) -> i32;
}

#[link(name = "dwmapi")]
extern "system" {
    pub fn DwmSetWindowAttribute(hwnd: HWND, dwAttribute: DWORD, pvAttribute: *const c_void, cbAttribute: DWORD) -> i32;
}

#[link(name = "gdiplus")]
extern "system" {
    pub fn GdiplusStartup(token: *mut usize, input: *const GdiplusStartupInput, output: *mut c_void) -> i32;
    pub fn GdiplusShutdown(token: usize);
    pub fn GdipCreateFromHDC(hdc: HDC, graphics: *mut *mut c_void) -> i32;
    pub fn GdipDeleteGraphics(graphics: *mut c_void) -> i32;
    pub fn GdipSetSmoothingMode(graphics: *mut c_void, mode: i32) -> i32;
    pub fn GdipSetTextRenderingHint(graphics: *mut c_void, mode: i32) -> i32;
    pub fn GdipGraphicsClear(graphics: *mut c_void, color: u32) -> i32;
    pub fn GdipCreateSolidFill(color: u32, brush: *mut *mut c_void) -> i32;
    pub fn GdipDeleteBrush(brush: *mut c_void) -> i32;
    pub fn GdipCreatePen1(color: u32, width: f32, unit: i32, pen: *mut *mut c_void) -> i32;
    pub fn GdipSetPenStartCap(pen: *mut c_void, cap: i32) -> i32;
    pub fn GdipSetPenEndCap(pen: *mut c_void, cap: i32) -> i32;
    pub fn GdipSetPenLineJoin(pen: *mut c_void, join: i32) -> i32;
    pub fn GdipDeletePen(pen: *mut c_void) -> i32;
    pub fn GdipFillRectangle(graphics: *mut c_void, brush: *mut c_void, x: f32, y: f32, w: f32, h: f32) -> i32;
    pub fn GdipFillEllipse(graphics: *mut c_void, brush: *mut c_void, x: f32, y: f32, w: f32, h: f32) -> i32;
    pub fn GdipDrawEllipse(graphics: *mut c_void, pen: *mut c_void, x: f32, y: f32, w: f32, h: f32) -> i32;
    pub fn GdipDrawLine(graphics: *mut c_void, pen: *mut c_void, x1: f32, y1: f32, x2: f32, y2: f32) -> i32;
    pub fn GdipCreatePath(brushMode: i32, path: *mut *mut c_void) -> i32;
    pub fn GdipDeletePath(path: *mut c_void) -> i32;
    pub fn GdipAddPathArc(path: *mut c_void, x: f32, y: f32, w: f32, h: f32, startAngle: f32, sweepAngle: f32) -> i32;
    pub fn GdipClosePathFigure(path: *mut c_void) -> i32;
    pub fn GdipFillPath(graphics: *mut c_void, brush: *mut c_void, path: *mut c_void) -> i32;
    pub fn GdipDrawPath(graphics: *mut c_void, pen: *mut c_void, path: *mut c_void) -> i32;
    pub fn GdipAddPathLine(path: *mut c_void, x1: f32, y1: f32, x2: f32, y2: f32) -> i32;
    pub fn GdipStartPathFigure(path: *mut c_void) -> i32;
    pub fn GdipSetClipRect(graphics: *mut c_void, x: f32, y: f32, w: f32, h: f32, mode: i32) -> i32;
    pub fn GdipResetClip(graphics: *mut c_void) -> i32;
    pub fn GdipCreateFontFamilyFromName(name: *const u16, collection: *mut c_void, family: *mut *mut c_void) -> i32;
    pub fn GdipDeleteFontFamily(family: *mut c_void) -> i32;
    pub fn GdipCreateFont(family: *mut c_void, emSize: f32, style: i32, unit: i32, font: *mut *mut c_void) -> i32;
    pub fn GdipDeleteFont(font: *mut c_void) -> i32;
    pub fn GdipCreateStringFormat(formatAttributes: i32, language: u16, format: *mut *mut c_void) -> i32;
    pub fn GdipDeleteStringFormat(format: *mut c_void) -> i32;
    pub fn GdipSetStringFormatAlign(format: *mut c_void, align: i32) -> i32;
    pub fn GdipSetStringFormatLineAlign(format: *mut c_void, align: i32) -> i32;
    pub fn GdipSetStringFormatFlags(format: *mut c_void, flags: i32) -> i32;
    pub fn GdipDrawString(
        graphics: *mut c_void, str: *const u16, length: i32, font: *mut c_void,
        layoutRect: *const RectF, stringFormat: *mut c_void, brush: *mut c_void,
    ) -> i32;
}

pub fn wide(s: &str) -> Vec<u16> {
    s.encode_utf16().chain(std::iter::once(0)).collect()
}

pub fn disable_shadow(hwnd: HWND) {
    if hwnd.is_null() { return; }
    unsafe {
        let pol: DWORD = 1; // DWMNCRP_DISABLED
        DwmSetWindowAttribute(hwnd, 2, &pol as *const _ as *const c_void, 4);
        let trans: BOOL = 1;
        DwmSetWindowAttribute(hwnd, 3, &trans as *const _ as *const c_void, 4);
        let corner: DWORD = 1; // DWMWCP_DONOTROUND
        DwmSetWindowAttribute(hwnd, 33, &corner as *const _ as *const c_void, 4);
        let border: DWORD = 0xFFFFFFFE; // DWMWA_COLOR_NONE
        DwmSetWindowAttribute(hwnd, 34, &border as *const _ as *const c_void, 4);
    }
}

pub fn is_browser_foreground(own: &[HWND]) -> bool {
    unsafe {
        let fg = GetForegroundWindow();
        if fg.is_null() { return false; }
        if own.contains(&fg) { return true; }
        let mut pid: DWORD = 0;
        GetWindowThreadProcessId(fg, &mut pid);
        if pid == 0 { return false; }
        let proc = OpenProcess(0x1000, 0, pid);
        if proc.is_null() { return false; }
        let mut buf = [0u16; 260];
        let mut len = buf.len() as DWORD;
        let ok = QueryFullProcessImageNameW(proc, 0, buf.as_mut_ptr(), &mut len);
        CloseHandle(proc);
        if ok == 0 { return false; }
        let path = String::from_utf16_lossy(&buf[..len as usize]).to_ascii_lowercase();
        let exe = path.rsplit('\\').next().unwrap_or("");
        matches!(
            exe,
            "firefox.exe" | "zen.exe" | "librewolf.exe" | "floorp.exe" | "waterfox.exe"
                | "chrome.exe" | "helium.exe" | "chromium.exe" | "msedge.exe" | "brave.exe" | "opera.exe" | "vivaldi.exe"
        )
    }
}

pub fn copy_clipboard(text: &str) {
    let w = wide(text);
    unsafe {
        if OpenClipboard(null_mut()) == 0 { return; }
        EmptyClipboard();
        let h = GlobalAlloc(0x0002, w.len() * 2);
        if !h.is_null() {
            let p = GlobalLock(h) as *mut u16;
            if !p.is_null() {
                std::ptr::copy_nonoverlapping(w.as_ptr(), p, w.len());
                GlobalUnlock(h);
                SetClipboardData(13, h);
            }
        }
        CloseClipboard();
    }
}

#[link(name = "comdlg32")]
extern "system" {
    fn GetOpenFileNameW(lpofn: *mut OPENFILENAMEW) -> BOOL;
}

#[repr(C)]
struct OPENFILENAMEW {
    lStructSize: DWORD,
    hwndOwner: HWND,
    hInstance: HINSTANCE,
    lpstrFilter: *const u16,
    lpstrCustomFilter: *mut u16,
    nMaxCustFilter: DWORD,
    nFilterIndex: DWORD,
    lpstrFile: *mut u16,
    nMaxFile: DWORD,
    lpstrFileTitle: *mut u16,
    nMaxFileTitle: DWORD,
    lpstrInitialDir: *const u16,
    lpstrTitle: *const u16,
    Flags: DWORD,
    nFileOffset: u16,
    nFileExtension: u16,
    lpstrDefExt: *const u16,
    lCustData: LPARAM,
    lpfnHook: *mut c_void,
    lpTemplateName: *const u16,
    pvReserved: *mut c_void,
    dwReserved: DWORD,
    FlagsEx: DWORD,
}

pub fn pick_file(owner: HWND, title: &str, filter_pairs: &[(&str, &str)]) -> Option<String> {
    let mut filter = Vec::<u16>::new();
    for &(label, pat) in filter_pairs {
        filter.extend(label.encode_utf16());
        filter.push(0);
        filter.extend(pat.encode_utf16());
        filter.push(0);
    }
    filter.push(0);
    let mut file_buf = vec![0u16; 520];
    let title_w = wide(title);
    let mut ofn = OPENFILENAMEW {
        lStructSize: std::mem::size_of::<OPENFILENAMEW>() as DWORD,
        hwndOwner: owner,
        hInstance: null_mut(),
        lpstrFilter: filter.as_ptr(),
        lpstrCustomFilter: null_mut(),
        nMaxCustFilter: 0,
        nFilterIndex: 1,
        lpstrFile: file_buf.as_mut_ptr(),
        nMaxFile: file_buf.len() as DWORD,
        lpstrFileTitle: null_mut(),
        nMaxFileTitle: 0,
        lpstrInitialDir: null_mut(),
        lpstrTitle: title_w.as_ptr(),
        Flags: 0x00080000 | 0x00001000 | 0x00000008, // EXPLORER | FILEMUSTEXIST | NOCHANGEDIR
        nFileOffset: 0,
        nFileExtension: 0,
        lpstrDefExt: null_mut(),
        lCustData: 0,
        lpfnHook: null_mut(),
        lpTemplateName: null_mut(),
        pvReserved: null_mut(),
        dwReserved: 0,
        FlagsEx: 0,
    };
    unsafe {
        if GetOpenFileNameW(&mut ofn) != 0 {
            let end = file_buf.iter().position(|&c| c == 0).unwrap_or(file_buf.len());
            Some(String::from_utf16_lossy(&file_buf[..end]))
        } else {
            None
        }
    }
}

pub fn register_native_host(ext_id: &str) {
    let Ok(exe) = std::env::current_exe() else { return; };
    let Ok(local) = std::env::var("LOCALAPPDATA") else { return; };
    let dir = std::path::PathBuf::from(local).join("UnChess");
    let _ = std::fs::create_dir_all(&dir);
    let manifest_path = dir.join("com.unchess.host.json");
    let exe_esc = exe.to_string_lossy().replace('\\', "\\\\").replace('"', "\\\"");
    let json = format!(
        "{{\n  \"name\": \"com.unchess.host\",\n  \"description\": \"UnChess Native Bridge\",\n  \"path\": \"{exe_esc}\",\n  \"type\": \"stdio\",\n  \"allowed_origins\": [\"chrome-extension://{ext_id}/\"]\n}}\n"
    );
    let _ = std::fs::write(&manifest_path, json);
    let mw = wide(&manifest_path.to_string_lossy());
    const HKEY_CURRENT_USER: *mut c_void = 0x80000001u32 as usize as *mut c_void;
    for sub in [
        "Software\\Chromium\\NativeMessagingHosts\\com.unchess.host",
        "Software\\Google\\Chrome\\NativeMessagingHosts\\com.unchess.host",
        "Software\\BraveSoftware\\Brave-Browser\\NativeMessagingHosts\\com.unchess.host",
        "Software\\Microsoft\\Edge\\NativeMessagingHosts\\com.unchess.host",
    ] {
        let sub_w = wide(sub);
        let mut hkey: *mut c_void = null_mut();
        unsafe {
            if RegCreateKeyExW(HKEY_CURRENT_USER, sub_w.as_ptr(), 0, null_mut(), 0, 0x20006, null_mut(), &mut hkey, null_mut()) == 0 {
                let _ = RegSetValueExW(hkey, null_mut(), 0, 1, mw.as_ptr() as *const u8, (mw.len() * 2) as u32);
                RegCloseKey(hkey);
            }
        }
    }
}
