#![cfg_attr(mobile, tauri::mobile_entry_point)]

// Force app to use integrated GPU for screen capture compatibility
// On laptops with switchable graphics (NVIDIA Optimus / AMD PowerXpress),
// the desktop is rendered on the integrated GPU. Screen capture APIs
// only work from the same GPU that renders the desktop.
#[no_mangle]
#[used]
pub static NvOptimusEnablement: u32 = 0;
#[no_mangle]
#[used]
pub static AmdPowerXpressRequestHighPerformance: i32 = 0;

pub mod capture;
mod commands;
mod deepseek;
mod embedded_server;
mod history;
mod ocr;
mod settings;

/// Pre-capture buffer — filled BEFORE the region-selector window opens so the
/// frontend can grab the desktop image without capturing the overlay.
pub(crate) static PRE_CAPTURE: Mutex<Option<String>> = Mutex::new(None);

/// Raw PNG bytes of the pre-captured screen, served directly via HTTP.
/// Avoids base64/Blob issues by letting the frontend use a simple img src URL.
pub(crate) static PRE_CAPTURE_PNG: Mutex<Option<Vec<u8>>> = Mutex::new(None);

use base64::Engine;
use commands::AppState;
use embedded_server::{SharedState, WindowAction};
use history::HistoryStore;
use std::sync::{Arc, Mutex, atomic::{AtomicBool, AtomicU32, Ordering}};
use tauri::{
    menu::{Menu, MenuItem},
    tray::{MouseButton, MouseButtonState, TrayIconBuilder, TrayIconEvent},
    Manager, Url, WebviewUrl, WebviewWindowBuilder,
};
use tauri_plugin_global_shortcut::GlobalShortcutExt;

pub fn run() {
    // Create shared state for HTTP server before starting it
    let db_path = directories::ProjectDirs::from(
        "com",
        "screenshot-translator",
        "ScreenshotTranslator",
    )
    .map(|dirs| {
        let data_dir = dirs.data_dir();
        std::fs::create_dir_all(&data_dir).ok();
        data_dir.join("history.db")
    })
    .expect("Could not determine app data dir");

    let history = HistoryStore::new(db_path.to_str().expect("bad path")).expect("history db");
    let history = Arc::new(Mutex::new(history));
    let captured_screen = Arc::new(Mutex::new(None));

    let (window_tx, mut window_rx) =
        tokio::sync::mpsc::unbounded_channel::<WindowAction>();

    let shared_state = Arc::new(SharedState {
        history: history.clone(),
        window_tx,
    });

    let server_port = embedded_server::start_server(shared_state);
    let frontend_base_url = format!("http://127.0.0.1:{}", server_port);
    eprintln!(
        "[screenshot-translator] Frontend server started at {}",
        frontend_base_url
    );

    tauri::Builder::default()
        .plugin(
            tauri_plugin_global_shortcut::Builder::new()
                .with_handler(|app, shortcut, _event| {
                    static X_GUARD: AtomicBool = AtomicBool::new(false);
                    static H_GUARD: AtomicBool = AtomicBool::new(false);
                    static X_COUNT: AtomicU32 = AtomicU32::new(0);
                    let key = shortcut.to_string();
                    if key.contains("X") {
                        let n = X_COUNT.fetch_add(1, Ordering::Relaxed) + 1;
                        eprintln!("[shortcut] Ctrl+X fired (#{})", n);
                        if X_GUARD.compare_exchange(false, true, Ordering::Acquire, Ordering::Relaxed).is_err() {
                            eprintln!("[shortcut] Ctrl+X BLOCKED by guard");
                            return;
                        }
                        open_region_selector(app);
                        X_GUARD.store(false, Ordering::Release);
                    } else if key.contains("H") {
                        if H_GUARD.compare_exchange(false, true, Ordering::Acquire, Ordering::Relaxed).is_err() {
                            return;
                        }
                        open_translate_window(app);
                        H_GUARD.store(false, Ordering::Release);
                    }
                })
                .build(),
        )
        .plugin(tauri_plugin_clipboard_manager::init())
        .setup(move |app| {
            // Register shortcuts — ignore errors from previous crashed instances
            // that may not have cleaned up OS-level hotkey registrations.
            if let Err(e) = app.global_shortcut().register("Ctrl+X") {
                eprintln!("[setup] Ctrl+X register: {} (may be from previous instance)", e);
            }
            if let Err(e) = app.global_shortcut().register("Ctrl+H") {
                eprintln!("[setup] Ctrl+H register: {} (may be from previous instance)", e);
            }

            app.manage(AppState {
                history: history.clone(),
                captured_screen: captured_screen.clone(),
                frontend_base_url: frontend_base_url.clone(),
            });

            // Navigate the hidden main window away from tauri://localhost (which
            // fails with DNS/proxy) to our embedded server so it never shows an
            // error page if it accidentally gains visibility.
            if let Some(main) = app.get_webview_window("main") {
                let _ = main.navigate(Url::parse(&frontend_base_url).unwrap());
            }

            // Spawn task to handle window actions from HTTP API
            let handle = app.handle().clone();
            tauri::async_runtime::spawn(async move {
                while let Some(action) = window_rx.recv().await {
                    match action {
                        WindowAction::OpenPopup(data_json) => {
                            if let Ok(data) =
                                serde_json::from_str::<commands::TranslationData>(&data_json)
                            {
                                open_popup_with_data(&handle, &data);
                            }
                        }
                        WindowAction::OpenTranslateWindow => {
                            open_translate_window(&handle);
                        }
                        WindowAction::MinimizeWindow(label) => {
                            if let Some(w) = handle.get_webview_window(&label) {
                                let _ = w.minimize();
                            }
                        }
                        WindowAction::CloseWindow(label) => {
                            if let Some(w) = handle.get_webview_window(&label) {
                                let _ = w.close();
                            }
                        }
                        WindowAction::ShowWindow(label) => {
                            if let Some(w) = handle.get_webview_window(&label) {
                                let _ = w.show();
                                let _ = w.set_focus();
                            }
                        }
                    }
                }
            });

            let quit_i = MenuItem::with_id(app, "quit", "Quit", true, None::<&str>)?;
            let settings_i = MenuItem::with_id(app, "settings", "Settings", true, None::<&str>)?;
            let screenshot_i = MenuItem::with_id(app, "screenshot", "Screenshot Translate (Ctrl+X)", true, None::<&str>)?;
            let selection_i = MenuItem::with_id(app, "selection", "Selection Translate (Ctrl+H)", true, None::<&str>)?;
            let menu = Menu::with_items(app, &[&screenshot_i, &selection_i, &settings_i, &quit_i])?;

            let mut tb = TrayIconBuilder::new().menu(&menu).tooltip("Screenshot Translator - Left click for Settings");
            if let Some(icon) = app.default_window_icon().cloned() { tb = tb.icon(icon); }
            let _tray = tb.on_menu_event(|app, event| {
                let id = event.id.as_ref();
                match id {
                    "quit" => app.exit(0),
                    "settings" => open_settings_window(app),
                    "screenshot" => open_region_selector(app),
                    "selection" => open_translate_window(app),
                    _ => {}
                }
            })
            .on_tray_icon_event(|tray, event| {
                if let TrayIconEvent::Click { button: MouseButton::Left, button_state: MouseButtonState::Up, .. } = event {
                    open_settings_window(tray.app_handle());
                }
            })
            .build(app)?;

            // App starts silently in system tray.
            // Open Settings from tray menu to configure API key.
            Ok(())
        })
        .invoke_handler(tauri::generate_handler![
            commands::translate_screenshot, commands::translate_selection,
            commands::capture_full_screen, commands::get_history, commands::get_history_count,
            commands::load_settings_cmd, commands::save_settings_cmd,
            commands::get_api_key_cmd, commands::set_api_key_cmd, commands::get_captured_screen, commands::close_popup_window,
            commands::open_popup_window,
        ])
        .run(tauri::generate_context!())
        .expect("error while running tauri application");
}

fn open_region_selector(app: &tauri::AppHandle) {
    // If window already open, just show it — don't recapture or reload.
    // (Recapturing would capture the region-selector window itself.)
    if let Some(w) = app.get_webview_window("region-selector") {
        let _ = w.show();
        let _ = w.set_focus();
        return;
    }

    let base_url = app.state::<AppState>().frontend_base_url.clone();

    // Capture desktop BEFORE window appears (so we don't capture the overlay).
    match capture::capture_screen()
        .map_err(|e| format!("capture: {}", e))
        .and_then(|img| {
            let mut png = Vec::new();
            img.write_to(&mut std::io::Cursor::new(&mut png), image::ImageFormat::Png)
                .map_err(|e| format!("PNG: {}", e))?;
            // Store raw PNG bytes for direct HTTP serving
            if let Ok(mut p) = PRE_CAPTURE_PNG.lock() { *p = Some(png.clone()); }
            Ok(base64::engine::general_purpose::STANDARD.encode(&png))
        })
    {
        Ok(b64) => {
            let kb = b64.len() / 1024;
            eprintln!("[capture] OK ({} KB)", kb);
            // Save a copy to disk for debugging
            if let Some(dir) = directories::ProjectDirs::from("com", "screenshot-translator", "ScreenshotTranslator") {
                let data_dir = dir.data_dir();
                let _ = std::fs::create_dir_all(data_dir);
                let b64_engine = base64::engine::general_purpose::STANDARD;
                if let Ok(bytes) = b64_engine.decode(&b64) {
                    let _ = std::fs::write(data_dir.join("captured_debug.png"), &bytes);
                    eprintln!("[capture] Saved debug image to {:?}", data_dir.join("captured_debug.png"));
                }
            }
            if let Ok(mut c) = PRE_CAPTURE.lock() { *c = Some(b64); }
        }
        Err(e) => eprintln!("[capture] FAIL: {}", e),
    }

    let url = format!("{}/index.html?view=region-selector", base_url);
    let _ = WebviewWindowBuilder::new(app, "region-selector", WebviewUrl::External(Url::parse(&url).unwrap()))
        .title("Select Region").inner_size(800.0, 600.0).visible(true).focused(true)
        .maximized(true).decorations(false).always_on_top(true).resizable(false).build();
}

fn open_popup_with_data(app: &tauri::AppHandle, _data: &commands::TranslationData) {
    // Data is already saved to history before this is called.
    // The popup loads from history, so no need to pass data via URL (which
    // can exceed length limits and cause window creation failures).
    let base_url = app.state::<AppState>().frontend_base_url.clone();
    let url_str = format!("{}/index.html?view=popup", base_url);

    if let Some(w) = app.get_webview_window("popup") { w.hide().ok(); let _ = w.close(); }
    match WebviewWindowBuilder::new(app, "popup", WebviewUrl::External(Url::parse(&url_str).unwrap()))
        .title("Translation Result").inner_size(480.0, 400.0)
        .decorations(false).always_on_top(true).resizable(true)
        .visible(true).focused(true).build()
    {
        Ok(w) => { let _ = w.set_focus(); }
        Err(e) => { eprintln!("[popup] FAILED to create window: {}", e); }
    }
}

fn open_translate_window(app: &tauri::AppHandle) {
    let base_url = app.state::<AppState>().frontend_base_url.clone();
    let url = format!("{}/index.html?view=translate", base_url);

    if let Some(w) = app.get_webview_window("translate") {
        eprintln!("[translate] reusing existing window");
        // Reload to remount component (reads clipboard on mount)
        let _ = w.eval("location.reload()");
        let _ = w.show();
        let _ = w.unminimize();
        let _ = w.set_focus();
        return;
    }

    eprintln!("[translate] creating new window at {}", url);
    match WebviewWindowBuilder::new(app, "translate", WebviewUrl::External(Url::parse(&url).unwrap()))
        .title("Translate").inner_size(480.0, 500.0).visible(true).focused(true)
        .decorations(false).always_on_top(true).resizable(true).build()
    {
        Ok(w) => {
            eprintln!("[translate] window created OK");
            let _ = w.set_focus();
        }
        Err(e) => { eprintln!("[translate] FAILED: {}", e); }
    }
}

fn open_settings_window(app: &tauri::AppHandle) {
    let base_url = app.state::<AppState>().frontend_base_url.clone();

    if let Some(window) = app.get_webview_window("settings") {
        let _ = window.set_focus();
        let _ = window.unminimize();
        let _ = window.show();
        return;
    }

    let url_str = format!("{}/index.html?view=settings", base_url);
    match WebviewWindowBuilder::new(app, "settings", WebviewUrl::External(Url::parse(&url_str).unwrap()))
        .title("Screenshot Translator - Settings")
        .inner_size(420.0, 520.0)
        .center()
        .always_on_top(true)
        .resizable(false)
        .visible(true)
        .focused(true)
        .build()
    {
        Ok(w) => { let _ = w.set_focus(); }
        Err(e) => { eprintln!("Failed to create settings window: {}", e); }
    }
}
