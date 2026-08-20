//! Aurora desktop · entry point.
//!
//! Lifecycle:
//!   1. `setup()` registers shared state and spawns the dsh sidecar.
//!   2. On readiness it navigates the main webview to the harness URL.
//!   3. The native menu surfaces "打开插件中心" — the entry point the user
//!      needs once the harness webview owns the main window.

mod awesome_catalog;
mod host_supervisor;
mod plugin_center;
mod readiness;
mod translation;

use std::sync::Mutex;
use tauri::menu::{MenuBuilder, MenuItemBuilder, SubmenuBuilder};
use tauri::{Emitter, Manager};

#[derive(Default)]
struct SetupState {
    host_url: Option<String>,
}

type SharedSetupState = Mutex<SetupState>;

#[tauri::command]
fn get_host_url(state: tauri::State<'_, SharedSetupState>) -> Result<String, String> {
    let s = state.lock().map_err(|e| e.to_string())?;
    s.host_url
        .clone()
        .ok_or_else(|| "host not ready".to_string())
}

#[tauri::command]
fn show_plugins_window(app: tauri::AppHandle) -> Result<(), String> {
    if let Some(win) = app.get_webview_window("plugins") {
        win.show().map_err(|e| e.to_string())?;
        win.set_focus().map_err(|e| e.to_string())?;
        Ok(())
    } else {
        Err("plugins window not found".into())
    }
}

#[cfg_attr(mobile, tauri::mobile_entry_point)]
pub fn run() {
    tauri::Builder::default()
        .plugin(
            tauri_plugin_log::Builder::new()
                .level(log::LevelFilter::Info)
                .build(),
        )
        .plugin(tauri_plugin_shell::init())
        .manage::<SharedSetupState>(Mutex::new(SetupState::default()))
        .invoke_handler(tauri::generate_handler![
            get_host_url,
            show_plugins_window,
            plugin_center::list_plugins,
            plugin_center::get_plugin_detail,
            plugin_center::install_plugin,
            plugin_center::uninstall_plugin,
            plugin_center::recommend_plugins,
            plugin_center::refresh_catalog,
            plugin_center::catalog_status,
            plugin_center::dsh_profile_info,
            translation::list_translations,
            translation::translate_plugin,
            translation::supported_locales,
            translation::normalize_locale_cmd,
        ])
        .setup(|app| {
            let _main = app
                .get_webview_window("main")
                .ok_or("main window not found")?;

            let open_plugins = MenuItemBuilder::with_id("open_plugins", "打开插件中心…")
                .accelerator("CmdOrCtrl+Shift+P")
                .build(app)?;
            let aurora_menu = SubmenuBuilder::new(app, "Aurora")
                .item(&open_plugins)
                .separator()
                .quit()
                .build()?;
            let menu = MenuBuilder::new(app).item(&aurora_menu).build()?;
            app.set_menu(menu)?;

            // Spawn sidecar and wait for readiness on a worker so setup()
            // returns immediately. The main window stays visible during
            // startup; once dsh prints its readiness line we navigate the
            // webview to the harness URL.
            let app_handle = app.handle().clone();
            std::thread::spawn(move || match host_supervisor::spawn_and_wait_for_ready(&app_handle) {
                Ok((url, _child)) => {
                    log::info!("host ready: {url}");
                    if let Some(state) = app_handle.try_state::<SharedSetupState>() {
                        if let Ok(mut s) = state.lock() {
                            s.host_url = Some(url.clone());
                        }
                    }
                    if let Some(main) = app_handle.get_webview_window("main") {
                        if let Ok(parsed) = url.parse() {
                            let _ = main.navigate(parsed);
                        }
                    }
                }
                Err(err) => {
                    log::error!("harness failed to start: {err}");
                    if let Some(main) = app_handle.get_webview_window("main") {
                        let _ = main.emit("host-failed", &err);
                    }
                }
            });

            Ok(())
        })
        .on_menu_event(|app, event| {
            if event.id().as_ref() == "open_plugins" {
                if let Some(win) = app.get_webview_window("plugins") {
                    let _ = win.show();
                    let _ = win.set_focus();
                }
            }
        })
        .run(tauri::generate_context!())
        .expect("error while running tauri application");
}