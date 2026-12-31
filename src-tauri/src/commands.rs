//! What the window can ask for.

use crate::app::{self, Stash};
use crate::store::{Clip, Content};
use crate::{clipboard, paste};
use base64::{engine::general_purpose::STANDARD, Engine};
use serde::Serialize;
use std::sync::atomic::Ordering;
use tauri::{AppHandle, Emitter, State};

type Answer<T> = Result<T, String>;

/// Enough to recognise a long text without slowing the window down.
const SHOWN_CHARS: usize = 20_000;

#[derive(Serialize)]
#[serde(tag = "type", rename_all = "camelCase", rename_all_fields = "camelCase")]
pub enum Detail {
    Text { text: String, total_chars: usize },
    Image { url: String, width: u32, height: u32 },
}

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Status {
    paused: bool,
    hotkey_ok: bool,
    /// The last copy could not be saved.
    save_failed: bool,
    /// The history file was damaged and a new one was started.
    history_damaged: bool,
}

#[tauri::command(async)]
pub fn list_clips(stash: State<Stash>, query: &str) -> Answer<Vec<Clip>> {
    stash.store().list(query).map_err(explain)
}

#[tauri::command(async)]
pub fn clip_detail(stash: State<Stash>, id: i64) -> Answer<Option<Detail>> {
    let content = stash.store().content(id).map_err(explain)?;
    Ok(content.map(|content| match content {
        Content::Text(text) => Detail::Text {
            total_chars: text.chars().count(),
            text: text.chars().take(SHOWN_CHARS).collect(),
        },
        Content::Image { png, width, height } => Detail::Image {
            url: format!("data:image/png;base64,{}", STANDARD.encode(png)),
            width,
            height,
        },
    }))
}

/// Puts the clip on the clipboard and pastes it into the window the user came from.
#[tauri::command(async)]
pub fn paste_clip(app: AppHandle, stash: State<Stash>, id: i64) -> Answer<()> {
    let content = stash.store().content(id).map_err(explain)?;
    let content = content.ok_or("This clip is no longer in your history.")?;
    clipboard::write(&content)
        .map_err(|_| "Another program is using the clipboard. Try again.".to_string())?;
    stash.store().touch(id, app::now_ms()).map_err(explain)?;
    paste::wait_for_enter_up();
    if !paste::return_to_target() {
        // It was closed while Stash stayed open.
        return Err("Copied. Press Ctrl+V where you want it.".into());
    }
    app::hide(&app).map_err(|e| e.to_string())?;
    paste::press_paste();
    Ok(())
}

#[tauri::command(async)]
pub fn set_pinned(stash: State<Stash>, id: i64, pinned: bool) -> Answer<()> {
    stash.store().set_pinned(id, pinned, app::now_ms()).map_err(explain)
}

#[tauri::command(async)]
pub fn remove_clip(stash: State<Stash>, id: i64) -> Answer<()> {
    stash.store().remove(id).map_err(explain)
}

#[tauri::command(async)]
pub fn restore_clip(stash: State<Stash>, id: i64) -> Answer<()> {
    stash.store().restore(id).map_err(explain)
}

#[tauri::command(async)]
pub fn forget_removed(stash: State<Stash>) -> Answer<()> {
    stash.store().forget_removed().map_err(explain)
}

#[tauri::command(async)]
pub fn clear_history(app: AppHandle, stash: State<Stash>) -> Answer<usize> {
    let cleared = stash.store().clear().map_err(explain)?;
    let _ = app.emit("clips-changed", ());
    Ok(cleared)
}

#[tauri::command]
pub fn status(stash: State<Stash>) -> Status {
    Status {
        paused: stash.paused.load(Ordering::Relaxed),
        hotkey_ok: stash.hotkey_ok,
        save_failed: stash.save_failed.load(Ordering::Relaxed),
        history_damaged: stash.store().damaged_file().is_some(),
    }
}

#[tauri::command]
pub fn set_paused(app: AppHandle, paused: bool) {
    app::set_paused(&app, paused);
}

#[tauri::command]
pub fn hide_window(app: AppHandle) -> Answer<()> {
    app::hide(&app).map_err(|e| e.to_string())
}

/// The window has loaded. Shows it, unless Stash started with Windows.
#[tauri::command]
pub fn window_ready(app: AppHandle) {
    if !std::env::args().any(|arg| arg == app::HIDDEN_ARG) {
        app::open(&app);
    }
}

fn explain(error: rusqlite::Error) -> String {
    format!("Stash had a problem with its history file: {error}")
}
