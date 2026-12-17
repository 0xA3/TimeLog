mod commands;
mod db;
mod models;
mod tray;
mod wifi;

use commands::AppState;
use std::sync::Mutex;
use tauri::Manager;

#[cfg_attr(mobile, tauri::mobile_entry_point)]
pub fn run() {
    tauri::Builder::default()
        .setup(|app| {
            let data_dir = app.path().app_data_dir()?;
            std::fs::create_dir_all(&data_dir)?;
            let db_path = data_dir.join("timelog.db");
            let storage = db::Storage::open(&db_path).map_err(|e| {
                Box::<dyn std::error::Error>::from(e)
            })?;
            let initial_tray = models::TrayState::default();
            app.manage(AppState {
                storage: Mutex::new(storage),
                wifi: Mutex::new(None),
                tray_state: Mutex::new(initial_tray.clone()),
            });
            tray::create_tray(app.handle(), &initial_tray)?;
            if let Some(window) = app.get_webview_window("main") {
                let w = window.clone();
                window.on_window_event(move |event| {
                    if let tauri::WindowEvent::CloseRequested { api, .. } = event {
                        api.prevent_close();
                        let _ = w.hide();
                    }
                });
            }
            Ok(())
        })
        .invoke_handler(tauri::generate_handler![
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
            commands::get_active_timer,
            commands::save_active_timer,
            commands::clear_active_timer,
            commands::get_selection,
            commands::save_selection,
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
        .run(tauri::generate_context!())
        .expect("error while running XA3 TimeLog");
}
