//! Puts the parts together: tray, hotkey, window and clipboard capture.

use crate::store::Store;
use crate::{clipboard, commands, paste};
use std::path::PathBuf;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Mutex, MutexGuard};
use std::time::{SystemTime, UNIX_EPOCH};
use tauri::image::Image;
use tauri::menu::{CheckMenuItem, Menu, MenuItem, PredefinedMenuItem};
use tauri::tray::{MouseButton, MouseButtonState, TrayIconBuilder, TrayIconEvent};
use tauri::{App, AppHandle, Emitter, Manager, PhysicalPosition, PhysicalSize, WebviewWindow, Wry};
use tauri_plugin_autostart::{MacosLauncher, ManagerExt};
use tauri_plugin_global_shortcut::{GlobalShortcutExt, ShortcutState};

pub const HIDDEN_ARG: &str = "--hidden";
const HOTKEY: &str = "ctrl+alt+v";
const TRAY: &str = "stash";
/// The window's size in CSS pixels, as in tauri.conf.json.
const WIDTH: f64 = 848.0;
const HEIGHT: f64 = 596.0;

pub struct Stash {
    store: Mutex<Store>,
    pub paused: AtomicBool,
    pub hotkey_ok: AtomicBool,
    pause_item: CheckMenuItem<Wry>,
}

impl Stash {
    pub fn store(&self) -> MutexGuard<'_, Store> {
        self.store.lock().unwrap()
    }
}

pub fn run() {
    tauri::Builder::default()
        .plugin(tauri_plugin_single_instance::init(|app, _, _| open(app)))
        .plugin(tauri_plugin_autostart::init(MacosLauncher::LaunchAgent, Some(vec![HIDDEN_ARG])))
        .plugin(
            tauri_plugin_global_shortcut::Builder::new()
                .with_handler(|app, _, event| {
                    if event.state == ShortcutState::Pressed {
                        toggle(app);
                    }
                })
                .build(),
        )
        .setup(set_up)
        .invoke_handler(tauri::generate_handler![
            commands::list_clips,
            commands::clip_detail,
            commands::paste_clip,
            commands::set_pinned,
            commands::remove_clip,
            commands::restore_clip,
            commands::forget_removed,
            commands::clear_history,
            commands::status,
            commands::set_paused,
            commands::hide_window,
            commands::window_ready,
        ])
        .run(tauri::generate_context!())
        .expect("Stash could not start");
}

fn set_up(app: &mut App) -> Result<(), Box<dyn std::error::Error>> {
    let folder = match std::env::var_os("STASH_DATA_DIR") {
        Some(folder) => PathBuf::from(folder),
        None => app.path().app_local_data_dir()?,
    };
    std::fs::create_dir_all(&folder)?;
    let store = Store::open(&folder.join("stash.db"))?;
    store.forget_removed()?;

    let pause_item =
        CheckMenuItem::with_id(app, "pause", "Pause capture", true, false, None::<&str>)?;
    app.manage(Stash {
        store: Mutex::new(store),
        paused: AtomicBool::new(false),
        hotkey_ok: AtomicBool::new(app.global_shortcut().register(HOTKEY).is_ok()),
        pause_item: pause_item.clone(),
    });
    add_tray(app, &pause_item)?;

    let handle = app.handle().clone();
    clipboard::watch(move |content| {
        let stash = handle.state::<Stash>();
        if stash.paused.load(Ordering::Relaxed) {
            return;
        }
        let recorded = stash.store().record(&content, now_ms());
        match recorded {
            Ok(Some(_)) => {
                let _ = handle.emit("clips-changed", ());
            }
            Ok(None) => {}
            Err(error) => eprintln!("Stash could not save a clip: {error}"),
        }
    });
    Ok(())
}

fn add_tray(app: &App, pause_item: &CheckMenuItem<Wry>) -> tauri::Result<()> {
    let starts_with_windows = app.autolaunch().is_enabled().unwrap_or(false);
    let start_item = CheckMenuItem::with_id(
        app,
        "autostart",
        "Start with Windows",
        true,
        starts_with_windows,
        None::<&str>,
    )?;
    let menu = Menu::with_items(
        app,
        &[
            &MenuItem::with_id(app, "open", "Open Stash", true, Some("Ctrl+Alt+V"))?,
            &PredefinedMenuItem::separator(app)?,
            pause_item,
            &MenuItem::with_id(app, "clear", "Clear history…", true, None::<&str>)?,
            &start_item,
            &PredefinedMenuItem::separator(app)?,
            &MenuItem::with_id(app, "quit", "Quit", true, None::<&str>)?,
        ],
    )?;
    TrayIconBuilder::with_id(TRAY)
        .icon(Image::from_bytes(include_bytes!("../icons/32x32.png"))?)
        .tooltip("Stash")
        .menu(&menu)
        .show_menu_on_left_click(false)
        .on_tray_icon_event(|tray, event| {
            if let TrayIconEvent::Click {
                button: MouseButton::Left,
                button_state: MouseButtonState::Up,
                ..
            } = event
            {
                open(tray.app_handle());
            }
        })
        .on_menu_event(move |app, event| match event.id().as_ref() {
            "open" => open(app),
            "pause" => set_paused(app, !app.state::<Stash>().paused.load(Ordering::Relaxed)),
            "clear" => {
                open(app);
                let _ = app.emit("ask-clear", ());
            }
            "autostart" => {
                let autostart = app.autolaunch();
                let enabled = autostart.is_enabled().unwrap_or(false);
                let _ = if enabled { autostart.disable() } else { autostart.enable() };
                // Show what Windows now has, not what was asked for.
                let _ = start_item.set_checked(autostart.is_enabled().unwrap_or(false));
            }
            "quit" => app.exit(0),
            _ => {}
        })
        .build(app)?;
    Ok(())
}

pub fn set_paused(app: &AppHandle, paused: bool) {
    let stash = app.state::<Stash>();
    stash.paused.store(paused, Ordering::Relaxed);
    let _ = stash.pause_item.set_checked(paused);
    if let Some(tray) = app.tray_by_id(TRAY) {
        let _ = tray.set_tooltip(Some(if paused { "Stash (capture paused)" } else { "Stash" }));
    }
    let _ = app.emit("status-changed", ());
}

fn toggle(app: &AppHandle) {
    let window = main_window(app);
    if window.is_visible().unwrap_or(false) && window.is_focused().unwrap_or(false) {
        // The window plays its closing animation and then hides itself.
        let _ = app.emit("close", ());
    } else {
        open(app);
    }
}

/// Shows the window in the middle of the screen the pointer is on.
pub fn open(app: &AppHandle) {
    paste::remember_target();
    let window = main_window(app);
    let _ = place(app, &window);
    let _ = app.emit("opened", ());
    let _ = window.show();
    let _ = window.set_focus();
}

fn place(app: &AppHandle, window: &WebviewWindow) -> tauri::Result<()> {
    let pointer = app.cursor_position()?;
    let monitor = match app.monitor_from_point(pointer.x, pointer.y)? {
        Some(monitor) => Some(monitor),
        None => app.primary_monitor()?,
    };
    let Some(monitor) = monitor else { return Ok(()) };
    let (corner, screen) = (*monitor.position(), *monitor.size());
    let zoom = whole_pixel_zoom(monitor.scale_factor(), screen);
    let size = PhysicalSize::new((WIDTH * zoom) as u32, (HEIGHT * zoom) as u32);
    // Move first, so that the window has that screen's scaling when it gets its size.
    window.set_position(corner)?;
    window.set_size(size)?;
    window.set_zoom(zoom / monitor.scale_factor())?;
    window.set_position(PhysicalPosition::new(
        corner.x + (screen.width as i32 - size.width as i32) / 2,
        corner.y + (screen.height as i32 - size.height as i32) / 2,
    ))
}

/// Art pixels are 2 CSS pixels wide, so they stay sharp at 1x, 1.5x, 2x and so on.
/// Takes the step nearest to the screen's own scaling that still fits on the screen.
fn whole_pixel_zoom(scale: f64, screen: PhysicalSize<u32>) -> f64 {
    let mut zoom = ((scale * 2.0).round() / 2.0).max(1.0);
    while zoom > 1.0
        && (WIDTH * zoom > f64::from(screen.width) || HEIGHT * zoom > f64::from(screen.height))
    {
        zoom -= 0.5;
    }
    zoom
}

fn main_window(app: &AppHandle) -> WebviewWindow {
    app.get_webview_window("main").expect("the main window always exists")
}

pub fn now_ms() -> i64 {
    SystemTime::now().duration_since(UNIX_EPOCH).map_or(0, |time| time.as_millis() as i64)
}
