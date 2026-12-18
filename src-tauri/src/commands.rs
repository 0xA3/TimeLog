use crate::api::{self, ApiServer};
use crate::db::Storage;
use crate::models::*;
use crate::timer::{self, StartOptions, StopBehavior, StopOutcome, TimerPatch};
use crate::wifi::{local_ip, WifiServer};
use std::path::PathBuf;
use std::sync::{Arc, Mutex};
use tauri::State;

pub struct AppState {
    pub storage: Arc<Mutex<Storage>>,
    pub wifi: Mutex<Option<WifiServer>>,
    pub api: Mutex<Option<ApiServer>>,
    pub tray_state: Mutex<TrayState>,
}

pub fn reconcile_api_server(
    app: &tauri::AppHandle,
    state: &AppState,
    settings: &Settings,
) -> Result<ApiInfo, String> {
    let mut api_guard = state.api.lock().map_err(lock_err)?;
    if let Some(existing) = api_guard.as_ref() {
        let same = settings.api_enabled
            && existing.port() == settings.api_port
            && existing.lan() == settings.api_lan
            && existing.cors() == settings.api_cors
            && existing.token() == settings.api_token.trim();
        if same {
            return Ok(ApiInfo {
                running: true,
                port: existing.port(),
                url: api::api_url(existing.port(), existing.lan()),
                lan: existing.lan(),
            });
        }
    }
    if let Some(existing) = api_guard.take() {
        existing.stop();
    }
    if !settings.api_enabled {
        return Ok(ApiInfo {
            running: false,
            port: 0,
            url: String::new(),
            lan: false,
        });
    }
    if settings.api_port < 1000 {
        return Err("API port must be a 4 or 5 digit number (1000-65535)".to_string());
    }
    let token = settings.api_token.trim().to_string();
    if token.is_empty() {
        return Err("API token must not be empty".to_string());
    }
    let server = ApiServer::start(
        state.storage.clone(),
        settings.api_port,
        token,
        settings.api_lan,
        settings.api_cors,
        Some(app.clone()),
    )?;
    let info = ApiInfo {
        running: true,
        port: server.port(),
        url: api::api_url(server.port(), settings.api_lan),
        lan: settings.api_lan,
    };
    *api_guard = Some(server);
    Ok(info)
}

fn lock_err<T>(_: T) -> String {
    "Database lock poisoned".to_string()
}

#[tauri::command]
pub fn list_clients(
    state: State<'_, AppState>,
    include_archived: Option<bool>,
) -> Result<Vec<Client>, String> {
    let storage = state.storage.lock().map_err(lock_err)?;
    storage.list_clients(include_archived.unwrap_or(false))
}

#[tauri::command]
pub fn save_client(state: State<'_, AppState>, input: ClientInput) -> Result<Client, String> {
    let storage = state.storage.lock().map_err(lock_err)?;
    storage.save_client(input)
}

#[tauri::command]
pub fn delete_client(state: State<'_, AppState>, id: i64) -> Result<(), String> {
    let storage = state.storage.lock().map_err(lock_err)?;
    storage.delete_client(id)
}

#[tauri::command]
pub fn set_client_archived(
    state: State<'_, AppState>,
    id: i64,
    archived: bool,
) -> Result<Client, String> {
    let storage = state.storage.lock().map_err(lock_err)?;
    storage.set_client_archived(id, archived)
}

#[tauri::command]
pub fn list_projects(
    state: State<'_, AppState>,
    client_id: i64,
    include_archived: Option<bool>,
) -> Result<Vec<Project>, String> {
    let storage = state.storage.lock().map_err(lock_err)?;
    storage.list_projects(client_id, include_archived.unwrap_or(false))
}

#[tauri::command]
pub fn list_all_projects(
    state: State<'_, AppState>,
    include_archived: Option<bool>,
) -> Result<Vec<Project>, String> {
    let storage = state.storage.lock().map_err(lock_err)?;
    storage.list_all_projects(include_archived.unwrap_or(false))
}

#[tauri::command]
pub fn save_project(state: State<'_, AppState>, input: ProjectInput) -> Result<Project, String> {
    let storage = state.storage.lock().map_err(lock_err)?;
    storage.save_project(input)
}

#[tauri::command]
pub fn delete_project(state: State<'_, AppState>, id: i64) -> Result<(), String> {
    let storage = state.storage.lock().map_err(lock_err)?;
    storage.delete_project(id)
}

#[tauri::command]
pub fn set_project_archived(
    state: State<'_, AppState>,
    id: i64,
    archived: bool,
) -> Result<Project, String> {
    let storage = state.storage.lock().map_err(lock_err)?;
    storage.set_project_archived(id, archived)
}

#[tauri::command]
pub fn list_activities(
    state: State<'_, AppState>,
    project_id: i64,
) -> Result<Vec<Activity>, String> {
    let storage = state.storage.lock().map_err(lock_err)?;
    storage.list_activities(project_id)
}

#[tauri::command]
pub fn save_activity(state: State<'_, AppState>, input: ActivityInput) -> Result<Activity, String> {
    let storage = state.storage.lock().map_err(lock_err)?;
    storage.save_activity(input)
}

#[tauri::command]
pub fn list_all_activities(state: State<'_, AppState>) -> Result<Vec<Activity>, String> {
    let storage = state.storage.lock().map_err(lock_err)?;
    storage.list_all_activities()
}

#[tauri::command]
pub fn add_project_activity(
    state: State<'_, AppState>,
    project_id: i64,
    activity_id: i64,
) -> Result<Activity, String> {
    let storage = state.storage.lock().map_err(lock_err)?;
    storage.add_project_activity(project_id, activity_id)
}

#[tauri::command]
pub fn delete_activity(
    state: State<'_, AppState>,
    project_id: i64,
    activity_id: i64,
) -> Result<(), String> {
    let storage = state.storage.lock().map_err(lock_err)?;
    storage.delete_activity(project_id, activity_id)
}

#[tauri::command]
pub fn list_tags(state: State<'_, AppState>) -> Result<Vec<Tag>, String> {
    let storage = state.storage.lock().map_err(lock_err)?;
    storage.list_tags()
}

#[tauri::command]
pub fn save_tag(state: State<'_, AppState>, input: TagInput) -> Result<Tag, String> {
    let storage = state.storage.lock().map_err(lock_err)?;
    storage.save_tag(input)
}

#[tauri::command]
pub fn delete_tag(state: State<'_, AppState>, id: i64) -> Result<(), String> {
    let storage = state.storage.lock().map_err(lock_err)?;
    storage.delete_tag(id)
}

#[tauri::command]
pub fn list_entries(state: State<'_, AppState>) -> Result<Vec<Entry>, String> {
    let storage = state.storage.lock().map_err(lock_err)?;
    storage.list_entries()
}

#[tauri::command]
pub fn save_entry(state: State<'_, AppState>, input: EntryInput) -> Result<Entry, String> {
    let storage = state.storage.lock().map_err(lock_err)?;
    storage.save_entry(input)
}

#[tauri::command]
pub fn delete_entry(state: State<'_, AppState>, id: i64) -> Result<(), String> {
    let storage = state.storage.lock().map_err(lock_err)?;
    storage.delete_entry(id)
}

#[tauri::command]
pub fn delete_entries(state: State<'_, AppState>, ids: Vec<i64>) -> Result<usize, String> {
    let mut storage = state.storage.lock().map_err(lock_err)?;
    storage.delete_entries(&ids)
}

#[tauri::command]
pub fn get_settings(state: State<'_, AppState>) -> Result<Settings, String> {
    let storage = state.storage.lock().map_err(lock_err)?;
    storage.get_settings()
}

#[tauri::command]
pub fn save_settings(
    app: tauri::AppHandle,
    state: State<'_, AppState>,
    mut settings: Settings,
) -> Result<Settings, String> {
    if settings.api_enabled && settings.api_token.trim().is_empty() {
        settings.api_token = api::generate_token();
    }
    let saved = {
        let storage = state.storage.lock().map_err(lock_err)?;
        storage.save_settings(settings)?
    };
    crate::autostart::apply(saved.autostart, saved.autostart_minimized)?;
    reconcile_api_server(&app, &state, &saved)?;
    Ok(saved)
}

#[tauri::command]
pub fn get_api_status(state: State<'_, AppState>) -> Result<ApiInfo, String> {
    let api_guard = state.api.lock().map_err(lock_err)?;
    match api_guard.as_ref() {
        Some(server) => Ok(ApiInfo {
            running: true,
            port: server.port(),
            url: api::api_url(server.port(), server.lan()),
            lan: server.lan(),
        }),
        None => Ok(ApiInfo {
            running: false,
            port: 0,
            url: String::new(),
            lan: false,
        }),
    }
}

#[tauri::command]
pub fn get_active_timer(state: State<'_, AppState>) -> Result<Option<ActiveTimer>, String> {
    let storage = state.storage.lock().map_err(lock_err)?;
    storage.get_active_timer()
}

#[tauri::command]
pub fn save_active_timer(
    state: State<'_, AppState>,
    timer: ActiveTimer,
) -> Result<ActiveTimer, String> {
    let storage = state.storage.lock().map_err(lock_err)?;
    storage.save_active_timer(timer)
}

#[tauri::command]
pub fn clear_active_timer(state: State<'_, AppState>) -> Result<(), String> {
    let storage = state.storage.lock().map_err(lock_err)?;
    storage.clear_active_timer()
}

#[tauri::command]
pub fn get_selection(state: State<'_, AppState>) -> Result<Selection, String> {
    let storage = state.storage.lock().map_err(lock_err)?;
    storage.get_selection()
}

#[tauri::command]
pub fn save_selection(
    state: State<'_, AppState>,
    selection: Selection,
) -> Result<Selection, String> {
    let storage = state.storage.lock().map_err(lock_err)?;
    storage.validate_selection(&selection)?;
    storage.save_selection(selection)
}

#[tauri::command]
pub fn get_selection_memory(state: State<'_, AppState>) -> Result<SelectionMemory, String> {
    let storage = state.storage.lock().map_err(lock_err)?;
    storage.get_selection_memory()
}

#[tauri::command]
pub fn get_log_filter(state: State<'_, AppState>) -> Result<LogFilter, String> {
    let storage = state.storage.lock().map_err(lock_err)?;
    storage.get_log_filter()
}

#[tauri::command]
pub fn save_log_filter(
    state: State<'_, AppState>,
    filter: LogFilter,
) -> Result<LogFilter, String> {
    let storage = state.storage.lock().map_err(lock_err)?;
    storage.save_log_filter(filter)
}

#[tauri::command]
pub fn timer_start(
    state: State<'_, AppState>,
    options: Option<StartOptions>,
) -> Result<ActiveTimer, String> {
    let storage = state.storage.lock().map_err(lock_err)?;
    timer::start(&storage, options.unwrap_or_default())
}

#[tauri::command]
pub fn timer_pause(state: State<'_, AppState>) -> Result<ActiveTimer, String> {
    let storage = state.storage.lock().map_err(lock_err)?;
    timer::pause(&storage)
}

#[tauri::command]
pub fn timer_continue(state: State<'_, AppState>) -> Result<ActiveTimer, String> {
    let storage = state.storage.lock().map_err(lock_err)?;
    timer::continue_timer(&storage)
}

#[tauri::command]
pub fn timer_patch(
    state: State<'_, AppState>,
    patch: TimerPatch,
) -> Result<ActiveTimer, String> {
    let storage = state.storage.lock().map_err(lock_err)?;
    timer::patch(&storage, patch)
}

#[tauri::command]
pub fn timer_stop(
    state: State<'_, AppState>,
    behavior: Option<String>,
    end_ms: Option<i64>,
) -> Result<StopOutcome, String> {
    let behavior = StopBehavior::parse(behavior.as_deref())?;
    let storage = state.storage.lock().map_err(lock_err)?;
    timer::stop(&storage, behavior, end_ms)
}

fn expand_env_vars(input: &str) -> String {
    let chars: Vec<char> = input.chars().collect();
    let mut out = String::new();
    let mut i = 0;
    while i < chars.len() {
        if chars[i] == '%' {
            if let Some(end) = (i + 1..chars.len()).find(|&j| chars[j] == '%') {
                if end > i + 1 {
                    let name: String = chars[i + 1..end].iter().collect();
                    if let Ok(value) = std::env::var(&name) {
                        out.push_str(&value);
                        i = end + 1;
                        continue;
                    }
                }
            }
        }
        out.push(chars[i]);
        i += 1;
    }
    out
}

#[tauri::command]
pub fn get_data_directory(state: State<'_, AppState>) -> Result<String, String> {
    let storage = state.storage.lock().map_err(lock_err)?;
    Ok(storage.data_dir_string())
}

#[tauri::command]
pub fn log_error(message: String) -> Result<(), String> {
    crate::logger::error(&message);
    Ok(())
}

#[tauri::command]
pub fn set_data_directory(state: State<'_, AppState>, path: String) -> Result<String, String> {
    let trimmed = path.trim().trim_matches('"');
    if trimmed.is_empty() {
        return Err("Directory path must not be empty".to_string());
    }
    let expanded = expand_env_vars(trimmed);
    let new_path = PathBuf::from(expanded);
    if !new_path.is_absolute() {
        return Err("Please enter an absolute directory path".to_string());
    }
    {
        let mut wifi = state.wifi.lock().map_err(lock_err)?;
        if let Some(existing) = wifi.take() {
            existing.stop();
        }
    }
    let mut storage = state.storage.lock().map_err(lock_err)?;
    let result = storage.relocate_data_directory(&new_path)?;
    crate::logger::set_log_dir(std::path::Path::new(&result));
    Ok(result)
}

#[tauri::command]
pub fn show_main_window(app: tauri::AppHandle) -> Result<(), String> {
    crate::tray::show_main_window(&app);
    Ok(())
}

#[tauri::command]
pub fn update_tray_menu(
    app: tauri::AppHandle,
    state: State<'_, AppState>,
    tray: TrayState,
) -> Result<(), String> {
    {
        let mut stored = state.tray_state.lock().map_err(lock_err)?;
        *stored = tray.clone();
    }
    crate::tray::update_tray_menu(&app, &tray).map_err(|e| e.to_string())
}

#[tauri::command]
pub fn start_wifi_transfer(
    state: State<'_, AppState>,
    port: u32,
    password: Option<String>,
) -> Result<WifiInfo, String> {
    if !(1000..=65535).contains(&port) {
        return Err("WiFi port must be a 4 or 5 digit number (1000-65535)".to_string());
    }
    let data_dir = {
        let storage = state.storage.lock().map_err(lock_err)?;
        storage.data_dir()
    };
    let mut wifi = state.wifi.lock().map_err(lock_err)?;
    if let Some(existing) = wifi.take() {
        existing.stop();
    }
    let cleaned_password = password.filter(|p| !p.is_empty());
    let server = WifiServer::start(data_dir, port as u16, cleaned_password)?;
    let url = format!("http://{}:{}", local_ip(), port);
    *wifi = Some(server);
    Ok(WifiInfo {
        running: true,
        port: port as u16,
        url,
    })
}

#[tauri::command]
pub fn stop_wifi_transfer(state: State<'_, AppState>) -> Result<WifiInfo, String> {
    let mut wifi = state.wifi.lock().map_err(lock_err)?;
    if let Some(existing) = wifi.take() {
        existing.stop();
    }
    Ok(WifiInfo {
        running: false,
        port: 0,
        url: String::new(),
    })
}

#[tauri::command]
pub fn get_wifi_status(state: State<'_, AppState>) -> Result<WifiInfo, String> {
    let wifi = state.wifi.lock().map_err(lock_err)?;
    match wifi.as_ref() {
        Some(server) => Ok(WifiInfo {
            running: true,
            port: server.port(),
            url: format!("http://{}:{}", local_ip(), server.port()),
        }),
        None => Ok(WifiInfo {
            running: false,
            port: 0,
            url: String::new(),
        }),
    }
}

#[tauri::command]
pub fn save_export(
    state: State<'_, AppState>,
    filename: String,
    content: String,
) -> Result<String, String> {
    let storage = state.storage.lock().map_err(lock_err)?;
    storage.save_export(&filename, &content)
}

#[tauri::command]
pub fn save_pdf_export(
    state: State<'_, AppState>,
    request: PdfExportRequest,
) -> Result<String, String> {
    let storage = state.storage.lock().map_err(lock_err)?;
    storage.save_pdf_export(request)
}

#[tauri::command]
pub fn list_data_files(state: State<'_, AppState>) -> Result<Vec<DataFile>, String> {
    let storage = state.storage.lock().map_err(lock_err)?;
    storage.list_data_files()
}

#[tauri::command]
pub fn read_data_file(
    state: State<'_, AppState>,
    kind: String,
    name: String,
) -> Result<String, String> {
    let storage = state.storage.lock().map_err(lock_err)?;
    storage.read_data_file(&kind, &name)
}

#[tauri::command]
pub fn rename_data_file(
    state: State<'_, AppState>,
    kind: String,
    old_name: String,
    new_name: String,
) -> Result<(), String> {
    let storage = state.storage.lock().map_err(lock_err)?;
    storage.rename_data_file(&kind, &old_name, &new_name)
}

#[tauri::command]
pub fn delete_data_file(
    state: State<'_, AppState>,
    kind: String,
    name: String,
) -> Result<(), String> {
    let storage = state.storage.lock().map_err(lock_err)?;
    storage.delete_data_file(&kind, &name)
}

#[tauri::command]
pub fn open_data_file(
    state: State<'_, AppState>,
    kind: String,
    name: String,
) -> Result<(), String> {
    let storage = state.storage.lock().map_err(lock_err)?;
    storage.open_data_file(&kind, &name)
}

#[tauri::command]
pub fn show_data_file_in_folder(
    state: State<'_, AppState>,
    kind: String,
    name: String,
) -> Result<(), String> {
    let storage = state.storage.lock().map_err(lock_err)?;
    storage.show_data_file_in_folder(&kind, &name)
}

#[tauri::command]
pub fn list_backups(state: State<'_, AppState>) -> Result<Vec<String>, String> {
    let storage = state.storage.lock().map_err(lock_err)?;
    storage.list_backups()
}

#[tauri::command]
pub fn backup_database(state: State<'_, AppState>, filename: String) -> Result<String, String> {
    let storage = state.storage.lock().map_err(lock_err)?;
    storage.backup_database(&filename)
}

#[tauri::command]
pub fn restore_database(state: State<'_, AppState>, filename: String) -> Result<(), String> {
    let mut storage = state.storage.lock().map_err(lock_err)?;
    storage.restore_database(&filename)
}

#[tauri::command]
pub fn reset_database(state: State<'_, AppState>) -> Result<(), String> {
    let storage = state.storage.lock().map_err(lock_err)?;
    storage.reset_database()
}
