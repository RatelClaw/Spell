#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

use std::sync::{Arc, Mutex};
use tauri::{AppHandle, Emitter, Manager, State};
use tauri::menu::{Menu, MenuItem, PredefinedMenuItem};
use tauri::tray::TrayIconBuilder;

mod groq_client;
mod storage;

// ---------- App State ----------

pub struct SpellState {
    pub clipboard_text: Arc<Mutex<String>>,
    pub groq_api_key: Arc<Mutex<String>>,
    pub db: Arc<Mutex<Option<storage::Db>>>,
}

// ---------- Tauri Commands ----------

#[tauri::command]
fn get_text(state: State<SpellState>) -> String {
    state.clipboard_text.lock().unwrap().clone()
}

#[tauri::command]
async fn process_text(
    text: String,
    action: String,
    extra: Option<String>,
    state: State<'_, SpellState>,
) -> Result<String, String> {
    let api_key = state.groq_api_key.lock().unwrap().clone();
    if api_key.is_empty() {
        return Err(
            "No API key set. Click the ✨ tray icon → Settings to add your OpenRouter key.\n\
             Get a free key at: openrouter.ai/keys"
                .into(),
        );
    }

    let result = groq_client::run(&api_key, &text, &action, extra.as_deref())
        .await
        .map_err(|e| e.to_string())?;

    // Save to history
    if let Some(db) = state.db.lock().unwrap().as_ref() {
        let _ = db.add_history(&text, &result, &action);
    }

    Ok(result)
}

#[tauri::command]
fn set_clipboard_text(text: String) -> Result<(), String> {
    use arboard::Clipboard;
    Clipboard::new()
        .and_then(|mut c| c.set_text(text))
        .map_err(|e| e.to_string())
}

#[tauri::command]
fn get_settings(state: State<SpellState>) -> serde_json::Value {
    let key = state.groq_api_key.lock().unwrap().clone();
    serde_json::json!({ "groq_api_key": key })
}

#[tauri::command]
fn save_settings(groq_api_key: String, state: State<SpellState>) -> Result<(), String> {
    *state.groq_api_key.lock().unwrap() = groq_api_key.clone();
    if let Some(db) = state.db.lock().unwrap().as_ref() {
        db.set("groq_api_key", &groq_api_key)
            .map_err(|e| e.to_string())?;
    }
    Ok(())
}

#[tauri::command]
fn close_overlay(app: AppHandle) {
    if let Some(w) = app.get_webview_window("overlay") {
        let _ = w.hide();
    }
}

// ---------- Main ----------

fn main() {
    tauri::Builder::default()
        .plugin(tauri_plugin_global_shortcut::Builder::new().build())
        .plugin(tauri_plugin_opener::init())
        .setup(|app| {
            // Load settings from DB
            let db = storage::Db::open().expect("Failed to initialize local database");
            let api_key = db.get("groq_api_key").unwrap_or_default();

            app.manage(SpellState {
                clipboard_text: Arc::new(Mutex::new(String::new())),
                groq_api_key: Arc::new(Mutex::new(api_key)),
                db: Arc::new(Mutex::new(Some(db))),
            });

            // System tray
            let menu = Menu::with_items(
                app,
                &[
                    &MenuItem::with_id(app, "settings", "Settings", true, None::<&str>)?,
                    &PredefinedMenuItem::separator(app)?,
                    &MenuItem::with_id(app, "quit", "Quit Spell", true, None::<&str>)?,
                ],
            )?;

            TrayIconBuilder::new()
                .icon(app.default_window_icon().unwrap().clone())
                .tooltip("Spell — Copy text, press Cmd+Shift+F")
                .menu(&menu)
                .show_menu_on_left_click(true)
                .on_menu_event(|app, event| match event.id.as_ref() {
                    "settings" => show_settings(app),
                    "quit" => app.exit(0),
                    _ => {}
                })
                .build(app)?;

            // Pre-create overlay window (hidden) — instant show on hotkey
            let overlay = tauri::WebviewWindowBuilder::new(
                app,
                "overlay",
                tauri::WebviewUrl::App("overlay.html".into()),
            )
            .title("Spell")
            .decorations(false)
            .always_on_top(true)
            .skip_taskbar(true)
            .visible(false)
            .inner_size(360.0, 310.0)
            .center()
            .build()?;

            // Hide overlay instead of closing it when X is clicked
            let overlay_clone = overlay.clone();
            overlay.on_window_event(move |event| {
                if let tauri::WindowEvent::CloseRequested { api, .. } = event {
                    api.prevent_close();
                    let _ = overlay_clone.hide();
                }
            });

            // Register global hotkey: Cmd+Shift+F (Mac) / Ctrl+Shift+F (Win)
            use tauri_plugin_global_shortcut::{GlobalShortcutExt, ShortcutState};
            let app_handle = app.handle().clone();
            app.handle()
                .global_shortcut()
                .on_shortcut("CommandOrControl+Shift+F", move |_app, _shortcut, event| {
                    if event.state() == ShortcutState::Pressed {
                        trigger_spell(app_handle.clone());
                    }
                })?;

            Ok(())
        })
        .invoke_handler(tauri::generate_handler![
            get_text,
            process_text,
            set_clipboard_text,
            get_settings,
            save_settings,
            close_overlay,
        ])
        .run(tauri::generate_context!())
        .expect("error running Spell");
}

// Read clipboard and show the overlay (marshalled to main thread for safety)
fn trigger_spell(app: AppHandle) {
    app.clone().run_on_main_thread(move || {
        use arboard::Clipboard;
        let text = match Clipboard::new().and_then(|mut c| c.get_text()) {
            Ok(t) if !t.trim().is_empty() => t,
            _ => {
                // Nothing in clipboard — show a hint toast in overlay
                if let Some(w) = app.get_webview_window("overlay") {
                    let _ = w.emit("spell:empty", ());
                    let _ = w.show();
                    let _ = w.set_focus();
                }
                return;
            }
        };

        // Update shared state
        if let Some(state) = app.try_state::<SpellState>() {
            *state.clipboard_text.lock().unwrap() = text;
        }

        // Show overlay
        if let Some(w) = app.get_webview_window("overlay") {
            let _ = w.emit("spell:ready", ());
            let _ = w.show();
            let _ = w.set_focus();
        }
    })
    .ok();
}

fn show_settings(app: &AppHandle) {
    if let Some(w) = app.get_webview_window("settings") {
        let _ = w.show();
        let _ = w.set_focus();
    } else {
        let _ = tauri::WebviewWindowBuilder::new(
            app,
            "settings",
            tauri::WebviewUrl::App("settings.html".into()),
        )
        .title("Spell Settings")
        .inner_size(480.0, 360.0)
        .resizable(false)
        .center()
        .build();
    }
}
