//! Returns to the window the user came from and presses Ctrl+V there.

use std::ffi::c_void;
use std::sync::atomic::{AtomicIsize, Ordering};
use std::time::{Duration, Instant};
use windows::Win32::Foundation::HWND;
use windows::Win32::UI::Accessibility::{SetWinEventHook, HWINEVENTHOOK};
use windows::Win32::UI::Input::KeyboardAndMouse::{
    GetAsyncKeyState, MapVirtualKeyW, SendInput, INPUT, INPUT_0, INPUT_KEYBOARD, KEYBDINPUT,
    KEYBD_EVENT_FLAGS, KEYEVENTF_KEYUP, MAPVK_VK_TO_VSC, VIRTUAL_KEY, VK_CONTROL, VK_LWIN, VK_MENU,
    VK_RETURN, VK_RWIN, VK_SHIFT, VK_V,
};
use windows::Win32::UI::WindowsAndMessaging::{
    GetClassNameW, GetForegroundWindow, GetWindowThreadProcessId, IsWindow, SetForegroundWindow,
    EVENT_SYSTEM_FOREGROUND, WINEVENT_OUTOFCONTEXT,
};

/// The taskbar, its overflow panel and Alt+Tab: in front while the user reaches for
/// the tray icon, but never where they want to paste.
const SHELL_WINDOWS: [&str; 5] = [
    "Shell_TrayWnd",
    "Shell_SecondaryTrayWnd",
    "NotifyIconOverflowWindow",
    "TopLevelWindowForOverflowXamlIsland",
    "XamlExplorerHostIslandWindow",
];

/// The last window the user worked in.
static TARGET: AtomicIsize = AtomicIsize::new(0);

/// Keeps track of the window the user works in. Call on a thread that handles
/// window messages, because Windows reports changes through them.
pub fn watch_target() {
    remember(unsafe { GetForegroundWindow() });
    unsafe {
        SetWinEventHook(
            EVENT_SYSTEM_FOREGROUND,
            EVENT_SYSTEM_FOREGROUND,
            None,
            Some(on_foreground),
            0,
            0,
            WINEVENT_OUTOFCONTEXT,
        )
    };
}

unsafe extern "system" fn on_foreground(
    _: HWINEVENTHOOK,
    _: u32,
    window: HWND,
    _: i32,
    _: i32,
    _: u32,
    _: u32,
) {
    remember(window);
}

fn remember(window: HWND) {
    let mut process = 0;
    let mut class = [0; 64];
    let length = unsafe {
        GetWindowThreadProcessId(window, Some(&mut process));
        GetClassNameW(window, &mut class) as usize
    };
    let class = String::from_utf16_lossy(&class[..length]);
    if process != 0 && process != std::process::id() && !SHELL_WINDOWS.contains(&class.as_str()) {
        TARGET.store(window.0 as isize, Ordering::Relaxed);
    }
}

/// Waits for the Enter key that chose the clip to come up. Held longer, it would
/// type line breaks into the other app, or send a message there.
pub fn wait_for_enter_up() {
    let deadline = Instant::now() + Duration::from_secs(3);
    while is_down(VK_RETURN) && Instant::now() < deadline {
        std::thread::sleep(Duration::from_millis(5));
    }
}

/// Goes back to the remembered window. Call while CopyLoot is still in front:
/// Windows only lets the front program hand over its place.
pub fn return_to_target() -> bool {
    let target = target();
    unsafe { IsWindow(Some(target)).as_bool() && SetForegroundWindow(target).as_bool() }
}

/// Presses Ctrl+V once the remembered window is in front.
pub fn press_paste() {
    let deadline = Instant::now() + Duration::from_millis(600);
    while unsafe { GetForegroundWindow() } != target() {
        if Instant::now() > deadline {
            return;
        }
        std::thread::sleep(Duration::from_millis(10));
    }
    // A key still held from choosing the clip would turn Ctrl+V into something else.
    let mut keys: Vec<INPUT> = [VK_SHIFT, VK_CONTROL, VK_MENU, VK_LWIN, VK_RWIN]
        .into_iter()
        .filter(|key| is_down(*key))
        .map(|key| input(key, KEYEVENTF_KEYUP))
        .collect();
    keys.extend([
        input(VK_CONTROL, KEYBD_EVENT_FLAGS(0)),
        input(VK_V, KEYBD_EVENT_FLAGS(0)),
        input(VK_V, KEYEVENTF_KEYUP),
        input(VK_CONTROL, KEYEVENTF_KEYUP),
    ]);
    unsafe { SendInput(&keys, size_of::<INPUT>() as i32) };
}

fn is_down(key: VIRTUAL_KEY) -> bool {
    unsafe { GetAsyncKeyState(key.0.into()) < 0 }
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
