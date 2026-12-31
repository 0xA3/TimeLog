use crate::commands::AppState;
use crate::models::TrayState;
use serde_json::json;
use tauri::image::Image;
use tauri::menu::{CheckMenuItem, IsMenuItem, Menu, MenuItem, PredefinedMenuItem, Submenu};
use tauri::tray::{MouseButton, MouseButtonState, TrayIconBuilder, TrayIconEvent};
use tauri::{AppHandle, Emitter, Manager, Theme, Wry};

pub const TRAY_ID: &str = "main-tray";

const TRAY_LIGHT_ICON: &[u8] = include_bytes!("../icons/tray-light.png");
const TRAY_DARK_ICON: &[u8] = include_bytes!("../icons/tray-dark.png");
const TRAY_LIGHT_RECORDING_ICON: &[u8] =
    include_bytes!("../icons/tray-light-recording.png");
const TRAY_DARK_RECORDING_ICON: &[u8] =
    include_bytes!("../icons/tray-dark-recording.png");

fn is_recording_status(status: &str) -> bool {
    status == "running" || status == "paused"
}

fn tray_icon_for_theme(theme: Theme, recording: bool) -> tauri::Result<Image<'static>> {
    let bytes = match (theme, recording) {
        (Theme::Dark, true) => TRAY_DARK_RECORDING_ICON,
        (Theme::Dark, false) => TRAY_DARK_ICON,
        (_, true) => TRAY_LIGHT_RECORDING_ICON,
        (_, false) => TRAY_LIGHT_ICON,
    };
    Image::from_bytes(bytes)
}

fn current_theme(app: &AppHandle) -> Theme {
    app.get_webview_window("main")
        .and_then(|window| window.theme().ok())
        .unwrap_or(Theme::Light)
}

pub fn update_tray_theme_icon(app: &AppHandle, theme: Theme) {
    let recording = app
        .state::<AppState>()
        .tray_state
        .lock()
        .map(|state| is_recording_status(&state.timer_status))
        .unwrap_or(false);
    if let Some(tray) = app.tray_by_id(TRAY_ID) {
        if let Ok(icon) = tray_icon_for_theme(theme, recording) {
            let _ = tray.set_icon(Some(icon));
        }
    }
}

struct Labels {
    show: &'static str,
    start: &'static str,
    pause: &'static str,
    stop: &'static str,
    clients: &'static str,
    no_clients: &'static str,
    projects: &'static str,
    no_projects: &'static str,
    activities: &'static str,
    no_activities: &'static str,
    quit: &'static str,
}

fn labels(language: Option<&str>) -> Labels {
    if language == Some("de") {
        Labels {
            show: "Anzeigen",
            start: "Start",
            pause: "Pause",
            stop: "Stopp",
            clients: "Kunden",
            no_clients: "Keine Kunden",
            projects: "Projekte",
            no_projects: "Keine Projekte",
            activities: "Tätigkeiten",
            no_activities: "Keine Tätigkeiten",
            quit: "Beenden",
        }
    } else {
        Labels {
            show: "Show",
            start: "Start",
            pause: "Pause",
            stop: "Stop",
            clients: "Clients",
            no_clients: "No clients",
            projects: "Projects",
            no_projects: "No projects",
            activities: "Activities",
            no_activities: "No activities",
            quit: "Quit",
        }
    }
}

fn submenu_title(label: &str, name: Option<&str>) -> String {
    match name {
        Some(name) if !name.trim().is_empty() => format!("{label}: {name}"),
        _ => label.to_string(),
    }
}

fn build_menu(app: &AppHandle, state: &TrayState) -> tauri::Result<Menu<Wry>> {
    let labels = labels(state.language.as_deref());

    let show = MenuItem::with_id(app, "show", labels.show, true, None::<&str>)?;
    let sep1 = PredefinedMenuItem::separator(app)?;

    let status = state.timer_status.as_str();
    let idle = status.is_empty() || status == "idle";
    let running = status == "running";
    let paused = status == "paused";
    let selection_enabled = !is_recording_status(status);

    let start = MenuItem::with_id(app, "start", labels.start, idle || paused, None::<&str>)?;
    let pause = MenuItem::with_id(app, "pause", labels.pause, running, None::<&str>)?;
    let stop = MenuItem::with_id(app, "stop", labels.stop, running || paused, None::<&str>)?;
    let sep2 = PredefinedMenuItem::separator(app)?;

    let mut client_items: Vec<CheckMenuItem<Wry>> = Vec::new();
    if state.clients.is_empty() {
        client_items.push(CheckMenuItem::with_id(
            app,
            "no_clients",
            labels.no_clients,
            false,
            false,
            None::<&str>,
        )?);
    } else {
        for client in &state.clients {
            let id = format!("client_{}", client.id);
            let checked = state.client_id == Some(client.id);
            client_items.push(CheckMenuItem::with_id(
                app,
                id,
                client.name.as_str(),
                selection_enabled,
                checked,
                None::<&str>,
            )?);
        }
    }
    let client_refs: Vec<&dyn IsMenuItem<Wry>> = client_items
        .iter()
        .map(|item| item as &dyn IsMenuItem<Wry>)
        .collect();
    let clients = Submenu::with_items(
        app,
        submenu_title(labels.clients, state.client_name.as_deref()),
        selection_enabled,
        &client_refs,
    )?;

    let mut project_items: Vec<CheckMenuItem<Wry>> = Vec::new();
    if state.projects.is_empty() {
        project_items.push(CheckMenuItem::with_id(
            app,
            "no_projects",
            labels.no_projects,
            false,
            false,
            None::<&str>,
        )?);
    } else {
        for project in &state.projects {
            let id = format!("project_{}", project.id);
            let checked = state.project_id == Some(project.id);
            project_items.push(CheckMenuItem::with_id(
                app,
                id,
                project.name.as_str(),
                selection_enabled,
                checked,
                None::<&str>,
            )?);
        }
    }
    let project_refs: Vec<&dyn IsMenuItem<Wry>> = project_items
        .iter()
        .map(|item| item as &dyn IsMenuItem<Wry>)
        .collect();
    let projects = Submenu::with_items(
        app,
        submenu_title(labels.projects, state.project_name.as_deref()),
        selection_enabled,
        &project_refs,
    )?;

    let mut activity_items: Vec<CheckMenuItem<Wry>> = Vec::new();
    if state.activities.is_empty() {
        activity_items.push(CheckMenuItem::with_id(
            app,
            "no_activities",
            labels.no_activities,
            false,
            false,
            None::<&str>,
        )?);
    } else {
        for activity in &state.activities {
            let id = format!("activity_{}", activity.id);
            let checked = state.current_activity_id == Some(activity.id);
            activity_items.push(CheckMenuItem::with_id(
                app,
                id,
                activity.name.as_str(),
                true,
                checked,
                None::<&str>,
            )?);
        }
    }
    let activity_refs: Vec<&dyn IsMenuItem<Wry>> = activity_items
        .iter()
        .map(|item| item as &dyn IsMenuItem<Wry>)
        .collect();
    let activities = Submenu::with_items(
        app,
        submenu_title(labels.activities, state.current_activity_name.as_deref()),
        true,
        &activity_refs,
    )?;

    let sep3 = PredefinedMenuItem::separator(app)?;
    let quit = MenuItem::with_id(app, "quit", labels.quit, true, None::<&str>)?;

    let items: Vec<&dyn IsMenuItem<Wry>> = vec![
        &show,
        &sep1,
        &start,
        &pause,
        &stop,
        &sep2,
        &clients,
        &projects,
        &activities,
        &sep3,
        &quit,
    ];
    Menu::with_items(app, &items)
}

pub fn show_main_window(app: &AppHandle) {
    if let Some(window) = app.get_webview_window("main") {
        let _ = window.show();
        let _ = window.unminimize();
        let _ = window.set_focus();
    }
}

pub fn create_tray(app: &AppHandle, initial_state: &TrayState) -> tauri::Result<()> {
    let menu = build_menu(app, initial_state)?;
    let icon = tray_icon_for_theme(
        current_theme(app),
        is_recording_status(&initial_state.timer_status),
    )?;
    let builder = TrayIconBuilder::with_id(TRAY_ID)
        .menu(&menu)
        .icon(icon)
        .tooltip("XA3 TimeLog")
        .show_menu_on_left_click(false)
        .on_menu_event(|app, event| {
            let id = event.id().as_ref();
            match id {
                "show" => show_main_window(app),
                "quit" => app.exit(0),
                "start" | "pause" | "stop" => {
                    let _ = app.emit("tray-action", json!({ "action": id }));
                }
                other if other.starts_with("client_") => {
                    if let Ok(client_id) = other["client_".len()..].parse::<i64>() {
                        let _ = app.emit(
                            "tray-action",
                            json!({ "action": "client", "clientId": client_id }),
                        );
                    }
                }
                other if other.starts_with("project_") => {
                    if let Ok(project_id) = other["project_".len()..].parse::<i64>() {
                        let _ = app.emit(
                            "tray-action",
                            json!({ "action": "project", "projectId": project_id }),
                        );
                    }
                }
                other if other.starts_with("activity_") => {
                    if let Ok(activity_id) = other["activity_".len()..].parse::<i64>() {
                        let _ = app.emit(
                            "tray-action",
                            json!({ "action": "activity", "activityId": activity_id }),
                        );
                    }
                }
                _ => {}
            }
        })
        .on_tray_icon_event(|tray, event| match event {
            TrayIconEvent::DoubleClick { .. } => show_main_window(tray.app_handle()),
            TrayIconEvent::Click {
                button: MouseButton::Left,
                button_state: MouseButtonState::Up,
                ..
            } => show_main_window(tray.app_handle()),
            _ => {}
        });
    builder.build(app)?;
    Ok(())
}

pub fn update_tray_menu(app: &AppHandle, state: &TrayState) -> tauri::Result<()> {
    let menu = build_menu(app, state)?;
    if let Some(tray) = app.tray_by_id(TRAY_ID) {
        tray.set_menu(Some(menu))?;
        let icon = tray_icon_for_theme(
            current_theme(app),
            is_recording_status(&state.timer_status),
        )?;
        tray.set_icon(Some(icon))?;
    }
    Ok(())
}
