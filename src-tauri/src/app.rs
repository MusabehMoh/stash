//! Puts the parts together: tray, hotkey, window and clipboard capture.

use crate::placement::{self, Placed, Placement, Rect, Screen};
use crate::store::Store;
use crate::{clipboard, commands, paste};
use std::path::PathBuf;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Mutex, MutexGuard};
use std::time::{SystemTime, UNIX_EPOCH};
use tauri::image::Image;
use tauri::menu::{CheckMenuItem, Menu, MenuItem, PredefinedMenuItem};
use tauri::tray::{MouseButton, MouseButtonState, TrayIconBuilder, TrayIconEvent};
use tauri::{
    App, AppHandle, Emitter, Manager, Monitor, PhysicalPosition, PhysicalSize, WebviewWindow,
    WindowEvent, Wry,
};
use tauri_plugin_autostart::{MacosLauncher, ManagerExt};
use tauri_plugin_global_shortcut::{GlobalShortcutExt, ShortcutState};
use windows::core::{w, HSTRING};
use windows::Win32::UI::WindowsAndMessaging::{MessageBoxW, MB_ICONERROR};

pub const HIDDEN_ARG: &str = "--hidden";
const HOTKEY: &str = "ctrl+alt+v";
const TRAY: &str = "stash";

pub struct Stash {
    store: Mutex<Store>,
    pub paused: AtomicBool,
    pub save_failed: AtomicBool,
    pub hotkey_ok: bool,
    pause_item: CheckMenuItem<Wry>,
    shape: Mutex<Shape>,
}

/// The window's size and place.
struct Shape {
    /// What the user chose, kept in `file`.
    chosen: Placement,
    file: PathBuf,
    /// What `file` holds.
    saved: String,
    /// Where the window was when `chosen` was last brought up to date.
    placed: Option<Placed>,
    /// Screen pixels per CSS pixel.
    zoom: f64,
    /// Windows' own scaling on the screen the window is on.
    scale: f64,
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
    // There is no window yet to show the problem in, and no console in the installed app.
    if let Err(error) = start(app) {
        let text = HSTRING::from(format!("Stash could not start.\n\n{error}"));
        unsafe { MessageBoxW(None, &text, w!("Stash"), MB_ICONERROR) };
        std::process::exit(1);
    }
    Ok(())
}

fn start(app: &App) -> Result<(), Box<dyn std::error::Error>> {
    let folder = match std::env::var_os("STASH_DATA_DIR") {
        Some(folder) => PathBuf::from(folder),
        None => app.path().app_local_data_dir()?,
    };
    std::fs::create_dir_all(&folder)?;
    let store = Store::open(&folder.join("stash.db"))?;
    store.forget_removed()?;

    let window_file = folder.join("window.txt");
    let window_text = std::fs::read_to_string(&window_file).unwrap_or_default();
    let pause_item =
        CheckMenuItem::with_id(app, "pause", "Pause capture", true, false, None::<&str>)?;
    app.manage(Stash {
        store: Mutex::new(store),
        paused: AtomicBool::new(false),
        save_failed: AtomicBool::new(false),
        hotkey_ok: app.global_shortcut().register(HOTKEY).is_ok(),
        pause_item: pause_item.clone(),
        shape: Mutex::new(Shape {
            chosen: Placement::parse(&window_text),
            file: window_file,
            saved: window_text,
            placed: None,
            zoom: 1.0,
            scale: 1.0,
        }),
    });
    add_tray(app, &pause_item)?;
    paste::watch_target();
    let handle = app.handle().clone();
    main_window(app.handle()).on_window_event(move |event| match event {
        WindowEvent::ScaleFactorChanged { scale_factor, new_inner_size, .. } => {
            let (handle, scale, size) = (handle.clone(), *scale_factor, *new_inner_size);
            // Windows sets the new size after this event, so the zoom has to come later.
            std::thread::spawn(move || follow_scaling(&handle, scale, size));
        }
        // The window can stay open until the PC is switched off, so do not wait for it to close.
        WindowEvent::Focused(false) => remember_shape(&handle),
        // Alt+F4 closes the window like Esc does. Only Quit ends Stash.
        WindowEvent::CloseRequested { api, .. } => {
            api.prevent_close();
            let _ = handle.emit("close", ());
        }
        _ => {}
    });

    let handle = app.handle().clone();
    clipboard::watch(move |content| {
        let stash = handle.state::<Stash>();
        if stash.paused.load(Ordering::Relaxed) {
            return;
        }
        let recorded = stash.store().record(&content, now_ms());
        let failed = recorded.is_err();
        if stash.save_failed.swap(failed, Ordering::Relaxed) != failed {
            show_status(&handle);
        }
        if let Ok(Some(_)) = recorded {
            let _ = handle.emit("clips-changed", ());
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
            "quit" => {
                remember_shape(app);
                app.exit(0);
            }
            _ => {}
        })
        .build(app)?;
    Ok(())
}

pub fn set_paused(app: &AppHandle, paused: bool) {
    let stash = app.state::<Stash>();
    stash.paused.store(paused, Ordering::Relaxed);
    let _ = stash.pause_item.set_checked(paused);
    show_status(app);
}

/// Shows on the tray icon and in the window whether Stash is saving copies.
fn show_status(app: &AppHandle) {
    let stash = app.state::<Stash>();
    let tooltip = if stash.save_failed.load(Ordering::Relaxed) {
        "Stash (could not save your last copy)"
    } else if stash.paused.load(Ordering::Relaxed) {
        "Stash (capture paused)"
    } else {
        "Stash"
    };
    if let Some(tray) = app.tray_by_id(TRAY) {
        let _ = tray.set_tooltip(Some(tooltip));
    }
    let _ = app.emit("status-changed", ());
}

fn toggle(app: &AppHandle) {
    let window = main_window(app);
    if window.is_visible().unwrap_or(false) && window.is_focused().unwrap_or(false) {
        // The window plays its closing animation and then asks to be hidden.
        let _ = app.emit("close", ());
    } else {
        open(app);
    }
}

/// Shows the window, or brings it to the front if it is already open.
pub fn open(app: &AppHandle) {
    let window = main_window(app);
    let was_hidden = !window.is_visible().unwrap_or(false);
    if was_hidden {
        let _ = place(app, &window);
    }
    let _ = app.emit("opened", was_hidden);
    let _ = window.unminimize();
    let _ = window.show();
    let _ = window.set_focus();
}

pub fn hide(app: &AppHandle) -> tauri::Result<()> {
    remember_shape(app);
    main_window(app).hide()
}

fn place(app: &AppHandle, window: &WebviewWindow) -> tauri::Result<()> {
    let pointer = app.cursor_position()?;
    let screens: Vec<Screen> = window.available_monitors()?.iter().map(screen).collect();
    let stash = app.state::<Stash>();
    let placed = {
        let mut shape = stash.shape.lock().unwrap();
        shape.placed = shape.chosen.place(&screens, (pointer.x as i32, pointer.y as i32));
        let Some(placed) = shape.placed else { return Ok(()) };
        shape.zoom = placed.zoom;
        placed
    };
    let Rect { x, y, width, height } = placed.rect;
    // Move first, so that the window has that screen's scaling when it gets its size.
    window.set_position(PhysicalPosition::new(x, y))?;
    stash.shape.lock().unwrap().scale = window.scale_factor()?;
    set_zoom(window, placed.zoom)?;
    window.set_size(PhysicalSize::new(width, height))?;
    window.set_position(PhysicalPosition::new(x, y))
}

/// The user dragged the window to a screen with other scaling, and Windows made it `size`.
/// Leaves that size alone, or the window could jump back and forth between the two screens,
/// and only keeps art pixels whole.
fn follow_scaling(app: &AppHandle, scale: f64, size: PhysicalSize<u32>) -> tauri::Result<()> {
    let window = main_window(app);
    let Some(monitor) = window.current_monitor()? else { return Ok(()) };
    let zoom = placement::whole_pixel_zoom(scale, screen(&monitor).work);
    {
        let stash = app.state::<Stash>();
        let mut shape = stash.shape.lock().unwrap();
        let Some(mut placed) = shape.placed else { return Ok(()) };
        if shape.scale == scale {
            return Ok(()); // `place` moved it there and has done all this.
        }
        // Keep what the user did to the size before. What Windows did to it is not their choice.
        let before = |length: u32| (f64::from(length) * shape.scale / scale).round() as u32;
        let rect = Rect { width: before(size.width), height: before(size.height), ..placed.rect };
        let before = Placed { rect, zoom: shape.zoom };
        shape.chosen.learn(placed, before);
        (placed.rect.width, placed.rect.height) = (size.width, size.height);
        shape.placed = Some(placed);
        (shape.scale, shape.zoom) = (scale, zoom);
    }
    set_zoom(&window, zoom)
}

fn set_zoom(window: &WebviewWindow, zoom: f64) -> tauri::Result<()> {
    let (width, height) = placement::MIN;
    window.set_min_size(Some(PhysicalSize::new(width * zoom, height * zoom)))?;
    window.set_zoom(zoom / window.scale_factor()?)
}

/// Keeps the size and place the user gave the window for next time.
fn remember_shape(app: &AppHandle) {
    let window = main_window(app);
    if !window.is_visible().unwrap_or(false) || window.is_minimized().unwrap_or(false) {
        return;
    }
    let (Ok(corner), Ok(size)) = (window.outer_position(), window.inner_size()) else { return };
    let stash = app.state::<Stash>();
    let mut shape = stash.shape.lock().unwrap();
    let Some(placed) = shape.placed else { return };
    let rect = Rect { x: corner.x, y: corner.y, width: size.width, height: size.height };
    let now = Placed { rect, zoom: shape.zoom };
    shape.chosen.learn(placed, now);
    shape.placed = Some(now);
    let text = shape.chosen.to_text();
    if text != shape.saved {
        // Not worth a message: the window only opens where it did before.
        let _ = std::fs::write(&shape.file, &text);
        shape.saved = text;
    }
}

fn screen(monitor: &Monitor) -> Screen {
    let (corner, size, work) = (monitor.position(), monitor.size(), monitor.work_area());
    Screen {
        area: Rect { x: corner.x, y: corner.y, width: size.width, height: size.height },
        work: Rect {
            x: work.position.x,
            y: work.position.y,
            width: work.size.width,
            height: work.size.height,
        },
        scale: monitor.scale_factor(),
    }
}

fn main_window(app: &AppHandle) -> WebviewWindow {
    app.get_webview_window("main").expect("the main window always exists")
}

pub fn now_ms() -> i64 {
    SystemTime::now().duration_since(UNIX_EPOCH).map_or(0, |time| time.as_millis() as i64)
}
