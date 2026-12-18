mod api;
mod autostart;
mod commands;
mod db;
mod logger;
mod models;
mod timer;
mod tray;
mod wifi;

use commands::AppState;
use std::path::PathBuf;
use std::sync::{Arc, Mutex};
use tauri::Manager;

#[cfg_attr(mobile, tauri::mobile_entry_point)]
pub fn run() {
    tauri::Builder::default()
        .plugin(tauri_plugin_single_instance::init(|app, args, _cwd| {
            if !args.iter().any(|arg| arg == "--minimized") {
                tray::show_main_window(app);
            }
        }))
        .setup(|app| {
            let roaming = app.path().data_dir()?;
            let default_data_dir = roaming.join("TimeLog");
            let config_path = default_data_dir.join("config.json");
            let configured_dir = std::fs::read_to_string(&config_path)
                .ok()
                .and_then(|text| serde_json::from_str::<serde_json::Value>(&text).ok())
                .and_then(|value| {
                    value
                        .get("dataDir")
                        .and_then(|v| v.as_str())
                        .map(|s| s.trim().trim_matches('"').to_string())
                })
                .filter(|s| !s.is_empty())
                .map(PathBuf::from);
            let data_dir = configured_dir.unwrap_or_else(|| default_data_dir.clone());
            if data_dir == default_data_dir && !default_data_dir.join("timelog.db").exists() {
                if let Ok(old_app_data) = app.path().app_data_dir() {
                    if old_app_data != default_data_dir && old_app_data.join("timelog.db").exists() {
                        let _ = db::migrate_legacy_data(&old_app_data, &default_data_dir);
                    }
                }
            }
            logger::set_log_dir(&data_dir);
            if let Err(err) = std::fs::create_dir_all(&data_dir) {
                logger::error(&format!("Failed to create data directory: {err}"));
                return Err(Box::<dyn std::error::Error>::from(err));
            }
            let db_path = data_dir.join("timelog.db");
            let storage = match db::Storage::open_with_config(&db_path, data_dir, config_path) {
                Ok(storage) => storage,
                Err(err) => {
                    logger::error(&format!("Failed to open database: {err}"));
                    return Err(Box::<dyn std::error::Error>::from(err));
                }
            };
            let startup_settings = storage.get_settings().ok();
            if let Some(settings) = &startup_settings {
                if settings.autostart {
                    if let Err(err) = autostart::apply(true, settings.autostart_minimized) {
                        logger::error(&format!("Failed to apply autostart: {err}"));
                    }
                }
            }
            let start_minimized = std::env::args().any(|arg| arg == "--minimized");
            let initial_tray = models::TrayState::default();
            let storage = Arc::new(Mutex::new(storage));
            app.manage(AppState {
                storage: storage.clone(),
                wifi: Mutex::new(None),
                api: Mutex::new(None),
                tray_state: Mutex::new(initial_tray.clone()),
            });
            if let Some(mut settings) = startup_settings {
                if settings.api_enabled && settings.api_token.trim().is_empty() {
                    settings.api_token = api::generate_token();
                    if let Ok(guard) = storage.lock() {
                        if let Err(err) = guard.save_settings(settings.clone()) {
                            logger::error(&format!("Failed to store generated API token: {err}"));
                        }
                    }
                }
                if settings.api_enabled {
                    let state = app.state::<AppState>();
                    if let Err(err) = commands::reconcile_api_server(app.handle(), state.inner(), &settings) {
                        logger::error(&format!("Failed to start API server: {err}"));
                    }
                }
            }
            tray::create_tray(app.handle(), &initial_tray)?;
            if let Some(window) = app.get_webview_window("main") {
                if start_minimized {
                    let _ = window.hide();
                } else {
                    let _ = window.show();
                    let _ = window.set_focus();
                }
                let w = window.clone();
                let handle = app.handle().clone();
                window.on_window_event(move |event| match event {
                    tauri::WindowEvent::CloseRequested { api, .. } => {
                        api.prevent_close();
                        let _ = w.hide();
                    }
                    tauri::WindowEvent::ThemeChanged(theme) => {
                        tray::update_tray_theme_icon(&handle, *theme);
                    }
                    _ => {}
                });
            }
            Ok(())
        })
        .invoke_handler(tauri::generate_handler![
            commands::get_data_directory,
            commands::set_data_directory,
            commands::log_error,
            commands::show_main_window,
            commands::update_tray_menu,
            commands::list_clients,
            commands::save_client,
            commands::delete_client,
            commands::set_client_archived,
            commands::list_projects,
            commands::list_all_projects,
            commands::save_project,
            commands::delete_project,
            commands::set_project_archived,
            commands::list_activities,
            commands::list_all_activities,
            commands::save_activity,
            commands::add_project_activity,
            commands::delete_activity,
            commands::list_tags,
            commands::save_tag,
            commands::delete_tag,
            commands::list_entries,
            commands::save_entry,
            commands::delete_entry,
            commands::delete_entries,
            commands::get_settings,
            commands::save_settings,
            commands::get_api_status,
            commands::get_active_timer,
            commands::save_active_timer,
            commands::clear_active_timer,
            commands::get_selection,
            commands::save_selection,
            commands::get_selection_memory,
            commands::get_log_filter,
            commands::save_log_filter,
            commands::timer_start,
            commands::timer_pause,
            commands::timer_continue,
            commands::timer_patch,
            commands::timer_stop,
            commands::start_wifi_transfer,
            commands::stop_wifi_transfer,
            commands::get_wifi_status,
            commands::save_export,
            commands::save_pdf_export,
            commands::list_data_files,
            commands::read_data_file,
            commands::rename_data_file,
            commands::delete_data_file,
            commands::open_data_file,
            commands::show_data_file_in_folder,
            commands::list_backups,
            commands::backup_database,
            commands::restore_database,
            commands::reset_database
        ])
        .build(tauri::generate_context!())
        .expect("error while building XA3 TimeLog")
        .run(|app_handle, event| {
            if let tauri::RunEvent::Ready = event {
                if std::env::args().any(|arg| arg == "--minimized") {
                    if let Some(window) = app_handle.get_webview_window("main") {
                        let _ = window.hide();
                    }
                }
            }
        });
}
