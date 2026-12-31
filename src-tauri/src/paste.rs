//! Returns to the window the user came from and presses Ctrl+V there.

use std::ffi::c_void;
use std::sync::atomic::{AtomicIsize, Ordering};
use std::time::{Duration, Instant};
use windows::Win32::Foundation::HWND;
use windows::Win32::UI::Input::KeyboardAndMouse::{
    GetAsyncKeyState, MapVirtualKeyW, SendInput, INPUT, INPUT_0, INPUT_KEYBOARD, KEYBDINPUT,
    KEYBD_EVENT_FLAGS, KEYEVENTF_KEYUP, MAPVK_VK_TO_VSC, VIRTUAL_KEY, VK_CONTROL, VK_LWIN, VK_MENU,
    VK_RWIN, VK_SHIFT, VK_V,
};
use windows::Win32::UI::WindowsAndMessaging::{
    GetForegroundWindow, GetWindowThreadProcessId, IsWindow, SetForegroundWindow,
};

static TARGET: AtomicIsize = AtomicIsize::new(0);

/// Call before Stash opens, while the user's window is still in front.
pub fn remember_target() {
    let window = unsafe { GetForegroundWindow() };
    let mut process = 0;
    unsafe { GetWindowThreadProcessId(window, Some(&mut process)) };
    if process != std::process::id() {
        TARGET.store(window.0 as isize, Ordering::Relaxed);
    }
}

/// Goes back to the remembered window. Call while Stash is still in front:
/// Windows only lets the front program hand over its place.
pub fn return_to_target() -> bool {
    let target = target();
    unsafe { IsWindow(Some(target)).as_bool() && SetForegroundWindow(target).as_bool() }
}

/// Presses Ctrl+V once the remembered window is in front. Returns whether it did.
pub fn press_paste() -> bool {
    let deadline = Instant::now() + Duration::from_millis(600);
    while unsafe { GetForegroundWindow() } != target() {
        if Instant::now() > deadline {
            return false;
        }
        std::thread::sleep(Duration::from_millis(10));
    }
    // A key still held from choosing the clip would turn Ctrl+V into something else.
    let mut keys: Vec<INPUT> = [VK_SHIFT, VK_CONTROL, VK_MENU, VK_LWIN, VK_RWIN]
        .into_iter()
        .filter(|key| unsafe { GetAsyncKeyState(key.0.into()) } < 0)
        .map(|key| input(key, KEYEVENTF_KEYUP))
        .collect();
    keys.extend([
        input(VK_CONTROL, KEYBD_EVENT_FLAGS(0)),
        input(VK_V, KEYBD_EVENT_FLAGS(0)),
        input(VK_V, KEYEVENTF_KEYUP),
        input(VK_CONTROL, KEYEVENTF_KEYUP),
    ]);
    unsafe { SendInput(&keys, size_of::<INPUT>() as i32) as usize == keys.len() }
}

fn target() -> HWND {
    HWND(TARGET.load(Ordering::Relaxed) as *mut c_void)
}

fn input(key: VIRTUAL_KEY, flags: KEYBD_EVENT_FLAGS) -> INPUT {
    let scan_code = unsafe { MapVirtualKeyW(key.0.into(), MAPVK_VK_TO_VSC) } as u16;
    INPUT {
        r#type: INPUT_KEYBOARD,
        Anonymous: INPUT_0 {
            ki: KEYBDINPUT { wVk: key, wScan: scan_code, dwFlags: flags, time: 0, dwExtraInfo: 0 },
        },
    }
}
