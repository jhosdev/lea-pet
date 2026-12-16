//! The few Win32 calls Lea needs, declared by hand so there are no dependencies.
#![allow(clippy::upper_case_acronyms)]

use std::ffi::c_void;
use std::mem::{size_of, zeroed};
use std::ptr::{null, null_mut};

pub type Hwnd = *mut c_void;
type Handle = *mut c_void;
pub type WndProc = unsafe extern "system" fn(Hwnd, u32, usize, isize) -> isize;

pub const WM_DESTROY: u32 = 0x02;
pub const WM_TIMER: u32 = 0x113;
pub const WM_MOUSEMOVE: u32 = 0x200;
pub const WM_LBUTTONDOWN: u32 = 0x201;
pub const WM_LBUTTONUP: u32 = 0x202;
pub const WM_RBUTTONUP: u32 = 0x205;
pub const WM_CAPTURECHANGED: u32 = 0x215;
pub const WM_MOUSELEAVE: u32 = 0x2A3;
pub const WM_TRAY: u32 = 0x8001;
pub const SW_HIDE: i32 = 0;
pub const SW_SHOWNOACTIVATE: i32 = 4;

#[repr(C)]
#[derive(Clone, Copy, Default)]
pub struct Rect {
    pub left: i32,
    pub top: i32,
    pub right: i32,
    pub bottom: i32,
}

#[repr(C)]
#[derive(Clone, Copy)]
struct Point {
    x: i32,
    y: i32,
}

#[repr(C)]
struct MonitorInfo {
    size: u32,
    monitor: Rect,
    work: Rect,
    flags: u32,
}

#[repr(C)]
struct Msg {
    hwnd: Hwnd,
    message: u32,
    w: usize,
    l: isize,
    time: u32,
    pt: Point,
}

#[repr(C)]
struct WndClass {
    style: u32,
    proc: WndProc,
    cls_extra: i32,
    wnd_extra: i32,
    instance: Handle,
    icon: Handle,
    cursor: Handle,
    background: Handle,
    menu: *const u16,
    name: *const u16,
}

#[repr(C)]
struct BitmapInfo {
    size: u32,
    width: i32,
    height: i32,
    planes: u16,
    bits: u16,
    compression: u32,
    image_size: u32,
    xppm: i32,
    yppm: i32,
    used: u32,
    important: u32,
    colors: [u32; 1],
}

#[repr(C)]
struct IconInfo {
    icon: i32,
    x: u32,
    y: u32,
    mask: Handle,
    color: Handle,
}

#[repr(C)]
struct NotifyIcon {
    size: u32,
    hwnd: Hwnd,
    id: u32,
    flags: u32,
    message: u32,
    icon: Handle,
    tip: [u16; 128],
    state: u32,
    state_mask: u32,
    info: [u16; 256],
    version: u32,
    title: [u16; 64],
    info_flags: u32,
    guid: [u32; 4],
    balloon: Handle,
}

#[repr(C)]
struct TrackMouse {
    size: u32,
    flags: u32,
    hwnd: Hwnd,
    hover: u32,
}

#[repr(C)]
struct LastInput {
    size: u32,
    time: u32,
}

#[link(name = "user32")]
extern "system" {
    pub fn DefWindowProcW(h: Hwnd, m: u32, w: usize, l: isize) -> isize;
    pub fn DestroyWindow(h: Hwnd) -> i32;
    pub fn GetForegroundWindow() -> Hwnd;
    pub fn PostQuitMessage(code: i32);
    pub fn ReleaseCapture() -> i32;
    pub fn SetCapture(h: Hwnd) -> Hwnd;
    pub fn SetTimer(h: Hwnd, id: usize, ms: u32, f: *const c_void) -> usize;
    pub fn ShowWindow(h: Hwnd, how: i32) -> i32;
    fn AppendMenuW(m: Handle, flags: u32, id: usize, text: *const u16) -> i32;
    fn CreateIconIndirect(i: *const IconInfo) -> Handle;
    fn CreatePopupMenu() -> Handle;
    fn CreateWindowExW(ex: u32, class: *const u16, title: *const u16, style: u32, x: i32, y: i32, w: i32, h: i32, parent: Hwnd, menu: Handle, inst: Handle, param: *const c_void) -> Hwnd;
    fn DestroyMenu(m: Handle) -> i32;
    fn DispatchMessageW(m: *const Msg) -> isize;
    fn FindWindowW(class: *const u16, title: *const u16) -> Hwnd;
    fn GetClassNameW(h: Hwnd, buf: *mut u16, n: i32) -> i32;
    fn GetCursorPos(p: *mut Point) -> i32;
    fn GetDC(h: Hwnd) -> Handle;
    fn GetLastInputInfo(l: *mut LastInput) -> i32;
    fn GetMessageW(m: *mut Msg, h: Hwnd, a: u32, b: u32) -> i32;
    fn GetMonitorInfoW(m: Handle, i: *mut MonitorInfo) -> i32;
    fn GetWindowRect(h: Hwnd, r: *mut Rect) -> i32;
    fn IsIconic(h: Hwnd) -> i32;
    fn IsWindowVisible(h: Hwnd) -> i32;
    fn IsZoomed(h: Hwnd) -> i32;
    fn LoadCursorW(inst: Handle, name: *const u16) -> Handle;
    fn MonitorFromPoint(p: Point, flags: u32) -> Handle;
    fn PostMessageW(h: Hwnd, m: u32, w: usize, l: isize) -> i32;
    fn RegisterClassW(c: *const WndClass) -> u16;
    fn ReleaseDC(h: Hwnd, dc: Handle) -> i32;
    fn SetForegroundWindow(h: Hwnd) -> i32;
    fn SetProcessDpiAwarenessContext(c: isize) -> i32;
    fn TrackMouseEvent(t: *mut TrackMouse) -> i32;
    fn TrackPopupMenu(m: Handle, flags: u32, x: i32, y: i32, r: i32, h: Hwnd, rect: *const Rect) -> i32;
    fn UpdateLayeredWindow(h: Hwnd, dst: Handle, pos: *const Point, size: *const Point, src: Handle, from: *const Point, key: u32, blend: *const [u8; 4], flags: u32) -> i32;
}

#[link(name = "gdi32")]
extern "system" {
    fn CreateBitmap(w: i32, h: i32, planes: u32, bits: u32, data: *const c_void) -> Handle;
    fn CreateCompatibleDC(dc: Handle) -> Handle;
    fn CreateDIBSection(dc: Handle, i: *const BitmapInfo, usage: u32, bits: *mut *mut u32, sec: Handle, off: u32) -> Handle;
    fn DeleteObject(o: Handle) -> i32;
    fn GetDeviceCaps(dc: Handle, i: i32) -> i32;
    fn SelectObject(dc: Handle, o: Handle) -> Handle;
}

#[link(name = "shell32")]
extern "system" {
    fn Shell_NotifyIconW(m: u32, d: *const NotifyIcon) -> i32;
}

#[link(name = "dwmapi")]
extern "system" {
    fn DwmGetWindowAttribute(h: Hwnd, attr: u32, out: *mut c_void, n: u32) -> i32;
}

#[link(name = "kernel32")]
extern "system" {
    pub fn GetTickCount64() -> u64;
    fn GetLocalTime(t: *mut [u16; 8]);
    fn GetModuleHandleW(n: *const u16) -> Handle;
}

fn wide(s: &str) -> Vec<u16> {
    s.encode_utf16().chain([0]).collect()
}

pub fn cursor() -> (i32, i32) {
    let mut p = Point { x: 0, y: 0 };
    unsafe { GetCursorPos(&mut p) };
    (p.x, p.y)
}

pub fn idle_ms() -> u32 {
    let mut l = LastInput { size: 8, time: 0 };
    unsafe {
        GetLastInputInfo(&mut l);
        (GetTickCount64() as u32).wrapping_sub(l.time)
    }
}

/// (month, day)
pub fn today() -> (u16, u16) {
    let mut t = [0u16; 8];
    unsafe { GetLocalTime(&mut t) };
    (t[1], t[3])
}

pub fn dpi() -> i32 {
    unsafe {
        let dc = GetDC(null_mut());
        let n = GetDeviceCaps(dc, 88);
        ReleaseDC(null_mut(), dc);
        n
    }
}

fn monitor(x: i32, y: i32) -> MonitorInfo {
    unsafe {
        let mut i: MonitorInfo = zeroed();
        i.size = size_of::<MonitorInfo>() as u32;
        GetMonitorInfoW(MonitorFromPoint(Point { x, y }, 2), &mut i);
        i
    }
}

/// The part of the nearest screen the taskbar leaves free.
pub fn work_area(x: i32, y: i32) -> Rect {
    monitor(x, y).work
}

/// A window's visible edges, without the invisible resize border.
pub fn frame(h: Hwnd) -> Rect {
    let mut r = Rect::default();
    unsafe {
        if DwmGetWindowAttribute(h, 9, &mut r as *mut Rect as *mut c_void, 16) != 0 {
            GetWindowRect(h, &mut r);
        }
    }
    r
}

fn is_desktop(h: Hwnd) -> bool {
    let mut b = [0u16; 64];
    let n = unsafe { GetClassNameW(h, b.as_mut_ptr(), 64) };
    let name = String::from_utf16_lossy(&b[..n.max(0) as usize]);
    matches!(name.as_str(), "Progman" | "WorkerW" | "Shell_TrayWnd" | "Shell_SecondaryTrayWnd" | "#32769")
}

/// A normal window with a top edge to sit on.
pub fn solid(h: Hwnd) -> bool {
    unsafe { IsWindowVisible(h) != 0 && IsIconic(h) == 0 && IsZoomed(h) == 0 && !is_desktop(h) }
}

pub fn covers_screen(h: Hwnd) -> bool {
    if h.is_null() || is_desktop(h) || unsafe { IsWindowVisible(h) == 0 || IsIconic(h) != 0 || IsZoomed(h) != 0 } {
        return false;
    }
    let r = frame(h);
    let m = monitor((r.left + r.right) / 2, (r.top + r.bottom) / 2).monitor;
    r.left <= m.left && r.top <= m.top && r.right >= m.right && r.bottom >= m.bottom
}

pub fn track_leave(h: Hwnd) {
    let mut t = TrackMouse { size: size_of::<TrackMouse>() as u32, flags: 2, hwnd: h, hover: 0 };
    unsafe { TrackMouseEvent(&mut t) };
}

/// Make the window. None if she's already running: one Lea is enough.
pub fn open(class: &str, title: &str, proc: WndProc) -> Option<Hwnd> {
    unsafe {
        let (class, title) = (wide(class), wide(title));
        if !FindWindowW(class.as_ptr(), null()).is_null() {
            return None;
        }
        SetProcessDpiAwarenessContext(-4);
        let inst = GetModuleHandleW(null());
        let mut c: WndClass = zeroed_class(proc);
        c.instance = inst;
        c.cursor = LoadCursorW(null_mut(), 32649 as *const u16); // the hand
        c.name = class.as_ptr();
        RegisterClassW(&c);
        // layered, always on top, not in the taskbar, never takes the keyboard
        let ex = 0x0008_0000 | 0x8 | 0x80 | 0x0800_0000;
        let h = CreateWindowExW(ex, class.as_ptr(), title.as_ptr(), 0x8000_0000, 0, 0, 1, 1, null_mut(), null_mut(), inst, null());
        (!h.is_null()).then_some(h)
    }
}

fn zeroed_class(proc: WndProc) -> WndClass {
    WndClass {
        style: 0,
        proc,
        cls_extra: 0,
        wnd_extra: 0,
        instance: null_mut(),
        icon: null_mut(),
        cursor: null_mut(),
        background: null_mut(),
        menu: null(),
        name: null(),
    }
}

pub fn run() {
    unsafe {
        let mut m: Msg = zeroed();
        while GetMessageW(&mut m, null_mut(), 0, 0) > 0 {
            DispatchMessageW(&m);
        }
    }
}

/// Show a menu at the cursor. Items are (id, text, ticked); an empty text is a divider.
pub fn popup(h: Hwnd, items: &[(i32, &str, bool)]) -> i32 {
    unsafe {
        let m = CreatePopupMenu();
        for &(id, text, on) in items {
            if text.is_empty() {
                AppendMenuW(m, 0x800, 0, null());
            } else {
                AppendMenuW(m, if on { 8 } else { 0 }, id as usize, wide(text).as_ptr());
            }
        }
        SetForegroundWindow(h); // or the menu won't close when you click away
        let c = cursor();
        let pick = TrackPopupMenu(m, 0x100 | 0x2 | 0x80, c.0, c.1, 0, h, null());
        PostMessageW(h, 0, 0, 0);
        DestroyMenu(m);
        pick
    }
}

pub fn icon(px: &[u32], n: i32) -> Handle {
    unsafe {
        let color = CreateBitmap(n, n, 1, 32, px.as_ptr() as *const c_void);
        let mask = CreateBitmap(n, n, 1, 1, vec![0u8; (n * n / 8) as usize].as_ptr() as *const c_void);
        let i = CreateIconIndirect(&IconInfo { icon: 1, x: 0, y: 0, mask, color });
        DeleteObject(color);
        DeleteObject(mask);
        i
    }
}

pub fn tray(h: Hwnd, icon: Handle, add: bool) {
    unsafe {
        let mut d: NotifyIcon = zeroed();
        d.size = size_of::<NotifyIcon>() as u32;
        d.hwnd = h;
        d.id = 1;
        d.flags = 1 | 2 | 4;
        d.message = WM_TRAY;
        d.icon = icon;
        d.tip[..3].copy_from_slice(&wide("Lea")[..3]);
        Shell_NotifyIconW(if add { 0 } else { 2 }, &d);
    }
}

/// A square picture with per-pixel transparency. Clear pixels let clicks through.
pub struct Canvas {
    dc: Handle,
    bmp: Handle,
    bits: *mut u32,
    n: i32,
}

impl Default for Canvas {
    fn default() -> Self {
        Canvas { dc: unsafe { CreateCompatibleDC(null_mut()) }, bmp: null_mut(), bits: null_mut(), n: 0 }
    }
}

impl Canvas {
    pub fn fit(&mut self, n: i32) {
        if n == self.n {
            return;
        }
        unsafe {
            let i = BitmapInfo { size: 40, width: n, height: -n, planes: 1, bits: 32, compression: 0, image_size: 0, xppm: 0, yppm: 0, used: 0, important: 0, colors: [0] };
            let mut bits = null_mut();
            let bmp = CreateDIBSection(self.dc, &i, 0, &mut bits, null_mut(), 0);
            if bmp.is_null() {
                return;
            }
            SelectObject(self.dc, bmp);
            if !self.bmp.is_null() {
                DeleteObject(self.bmp);
            }
            (self.bmp, self.bits, self.n) = (bmp, bits, n);
        }
    }

    pub fn pixels(&mut self) -> &mut [u32] {
        if self.bits.is_null() {
            return &mut [];
        }
        unsafe { std::slice::from_raw_parts_mut(self.bits, (self.n * self.n) as usize) }
    }

    pub fn show(&self, h: Hwnd, x: i32, y: i32, n: i32) {
        let (at, size, zero) = (Point { x, y }, Point { x: n, y: n }, Point { x: 0, y: 0 });
        unsafe { UpdateLayeredWindow(h, null_mut(), &at, &size, self.dc, &zero, 0, &[0, 0, 255, 1], 2) };
    }
}
