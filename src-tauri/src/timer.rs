use crate::db::Storage;
use crate::models::*;
use serde::{Deserialize, Serialize};
use std::time::{SystemTime, UNIX_EPOCH};

pub fn now_ms() -> i64 {
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|d| d.as_millis() as i64)
        .unwrap_or(0)
}

#[derive(Debug, Clone, Default, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct StartOptions {
    pub client_id: Option<i64>,
    pub project_id: Option<i64>,
    pub activity_id: Option<i64>,
    pub start_ms: Option<i64>,
    pub notes: Option<String>,
    pub tag_ids: Option<Vec<i64>>,
}

#[derive(Debug, Clone, Default, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct TimerPatch {
    pub activity_id: Option<i64>,
    pub notes: Option<String>,
    pub tag_ids: Option<Vec<i64>>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum StopBehavior {
    Auto,
    Save,
    Discard,
}

impl StopBehavior {
    pub fn parse(value: Option<&str>) -> Result<Self, String> {
        match value.map(|v| v.trim().to_lowercase()).as_deref() {
            None | Some("") | Some("auto") => Ok(StopBehavior::Auto),
            Some("save") | Some("enter") => Ok(StopBehavior::Save),
            Some("discard") | Some("ignore") => Ok(StopBehavior::Discard),
            Some(other) => Err(format!("Unknown stop behavior: {other}")),
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct StopOutcome {
    pub saved: bool,
    pub entry: Option<Entry>,
}

pub fn start(storage: &Storage, options: StartOptions) -> Result<ActiveTimer, String> {
    let saved = storage.get_selection()?;
    let client_id = options
        .client_id
        .or(saved.client_id)
        .ok_or_else(|| "No client selected".to_string())?;
    let project_id = options
        .project_id
        .or(saved.project_id)
        .ok_or_else(|| "No project selected".to_string())?;
    let activity_id = options
        .activity_id
        .or(saved.activity_id)
        .ok_or_else(|| "No activity selected".to_string())?;
    let selection = Selection {
        client_id: Some(client_id),
        project_id: Some(project_id),
        activity_id: Some(activity_id),
    };
    storage.validate_selection(&selection)?;
    let tag_ids = options.tag_ids.unwrap_or_default();
    storage.validate_tags(&tag_ids)?;
    if storage.get_active_timer()?.is_some() {
        return Err("A recording is already running".to_string());
    }
    let start_ms = options.start_ms.unwrap_or_else(now_ms);
    if start_ms < 0 {
        return Err("Start time is invalid".to_string());
    }
    let timer = ActiveTimer {
        client_id,
        project_id,
        activity_id,
        start_ms,
        tag_ids,
        notes: options.notes.unwrap_or_default().trim().to_string(),
        is_pause: false,
        paused_activity_id: None,
        paused_tag_ids: Vec::new(),
        paused_notes: String::new(),
    };
    storage.save_active_timer(timer.clone())?;
    storage.save_selection(selection)?;
    Ok(timer)
}

fn pause_activity(storage: &Storage, project_id: i64) -> Result<Activity, String> {
    let activities = storage.list_activities(project_id)?;
    if let Some(existing) = activities
        .into_iter()
        .find(|a| a.name.eq_ignore_ascii_case("pause"))
    {
        return Ok(existing);
    }
    storage.save_activity(ActivityInput {
        id: None,
        project_id,
        name: "Pause".to_string(),
    })
}

pub fn pause(storage: &Storage) -> Result<ActiveTimer, String> {
    let timer = storage
        .get_active_timer()?
        .ok_or_else(|| "No active recording".to_string())?;
    if timer.is_pause {
        return Err("Recording is already paused".to_string());
    }
    let now = now_ms();
    storage.save_entry(EntryInput {
        id: None,
        project_id: timer.project_id,
        activity_id: timer.activity_id,
        start_ms: timer.start_ms,
        end_ms: now,
        notes: timer.notes.clone(),
        is_pause: false,
        tag_ids: timer.tag_ids.clone(),
    })?;
    let pause_act = pause_activity(storage, timer.project_id)?;
    let paused = ActiveTimer {
        client_id: timer.client_id,
        project_id: timer.project_id,
        activity_id: pause_act.id,
        start_ms: now,
        tag_ids: Vec::new(),
        notes: String::new(),
        is_pause: true,
        paused_activity_id: Some(timer.activity_id),
        paused_tag_ids: timer.tag_ids,
        paused_notes: timer.notes,
    };
    storage.save_active_timer(paused.clone())?;
    Ok(paused)
}

pub fn continue_timer(storage: &Storage) -> Result<ActiveTimer, String> {
    let timer = storage
        .get_active_timer()?
        .ok_or_else(|| "No active recording".to_string())?;
    if !timer.is_pause {
        return Err("Recording is not paused".to_string());
    }
    let now = now_ms();
    storage.save_entry(EntryInput {
        id: None,
        project_id: timer.project_id,
        activity_id: timer.activity_id,
        start_ms: timer.start_ms,
        end_ms: now,
        notes: timer.notes.clone(),
        is_pause: true,
        tag_ids: timer.tag_ids.clone(),
    })?;
    let resumed = ActiveTimer {
        client_id: timer.client_id,
        project_id: timer.project_id,
        activity_id: timer.paused_activity_id.unwrap_or(timer.activity_id),
        start_ms: now,
        tag_ids: timer.paused_tag_ids,
        notes: timer.paused_notes,
        is_pause: false,
        paused_activity_id: None,
        paused_tag_ids: Vec::new(),
        paused_notes: String::new(),
    };
    storage.save_active_timer(resumed.clone())?;
    Ok(resumed)
}

pub fn stop(
    storage: &Storage,
    behavior: StopBehavior,
    end_ms: Option<i64>,
) -> Result<StopOutcome, String> {
    let timer = storage
        .get_active_timer()?
        .ok_or_else(|| "No active recording".to_string())?;
    let end = end_ms.unwrap_or_else(now_ms);
    let duration = end - timer.start_ms;
    let save_entry = match behavior {
        StopBehavior::Save => true,
        StopBehavior::Discard => false,
        StopBehavior::Auto => {
            if !timer.is_pause && duration < 2 * 60 * 1000 {
                match storage.get_settings()?.recording_below_two_minutes {
                    RecordingBehavior::Ignore => false,
                    RecordingBehavior::Ask | RecordingBehavior::Enter => true,
                }
            } else {
                true
            }
        }
    };
    if save_entry {
        let entry = storage.save_entry(EntryInput {
            id: None,
            project_id: timer.project_id,
            activity_id: timer.activity_id,
            start_ms: timer.start_ms,
            end_ms: end,
            notes: timer.notes.clone(),
            is_pause: timer.is_pause,
            tag_ids: timer.tag_ids.clone(),
        })?;
        storage.clear_active_timer()?;
        Ok(StopOutcome {
            saved: true,
            entry: Some(entry),
        })
    } else {
        storage.clear_active_timer()?;
        Ok(StopOutcome {
            saved: false,
            entry: None,
        })
    }
}

pub fn patch(storage: &Storage, patch: TimerPatch) -> Result<ActiveTimer, String> {
    let mut timer = storage
        .get_active_timer()?
        .ok_or_else(|| "No active recording".to_string())?;
    if let Some(activity_id) = patch.activity_id {
        if timer.is_pause {
            return Err("Activity cannot be changed while paused".to_string());
        }
        if activity_id != timer.activity_id {
            storage.validate_entry_refs(timer.project_id, activity_id)?;
            timer.activity_id = activity_id;
            let mut selection = storage.get_selection()?;
            selection.client_id = Some(timer.client_id);
            selection.project_id = Some(timer.project_id);
            selection.activity_id = Some(activity_id);
            storage.save_selection(selection)?;
        }
    }
    if let Some(notes) = patch.notes {
        timer.notes = notes.trim().to_string();
    }
    if let Some(tag_ids) = patch.tag_ids {
        storage.validate_tags(&tag_ids)?;
        timer.tag_ids = tag_ids;
    }
    storage.save_active_timer(timer.clone())?;
    Ok(timer)
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::fs;
    use std::path::PathBuf;
    use std::time::{SystemTime, UNIX_EPOCH};

    fn temp_dir(name: &str) -> PathBuf {
        let stamp = SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .map(|d| d.as_nanos())
            .unwrap_or(0);
        let dir = std::env::temp_dir().join(format!(
            "timelog-timer-test-{name}-{}-{stamp}",
            std::process::id()
        ));
        fs::create_dir_all(&dir).unwrap();
        dir
    }

    fn seed(storage: &Storage) -> (Client, Project, Activity, Activity) {
        let client = storage
            .save_client(ClientInput {
                id: None,
                name: "Client".to_string(),
            })
            .unwrap();
        let project = storage
            .save_project(ProjectInput {
                id: None,
                client_id: client.id,
                name: "Project".to_string(),
                hourly_rate_cents: Some(6000),
            })
            .unwrap();
        let a1 = storage
            .save_activity(ActivityInput {
                id: None,
                project_id: project.id,
                name: "Work".to_string(),
            })
            .unwrap();
        let a2 = storage
            .save_activity(ActivityInput {
                id: None,
                project_id: project.id,
                name: "Review".to_string(),
            })
            .unwrap();
        (client, project, a1, a2)
    }

    #[test]
    fn start_pause_continue_stop_flow() {
        let dir = temp_dir("flow");
        let storage = Storage::open_in_memory(&dir).unwrap();
        let (client, project, a1, a2) = seed(&storage);
        storage
            .save_selection(Selection {
                client_id: Some(client.id),
                project_id: Some(project.id),
                activity_id: Some(a1.id),
            })
            .unwrap();

        let timer = start(
            &storage,
            StartOptions {
                start_ms: Some(now_ms() - 60_000),
                notes: Some(" note ".to_string()),
                ..Default::default()
            },
        )
        .unwrap();
        assert_eq!(timer.activity_id, a1.id);
        assert_eq!(timer.notes, "note");
        assert!(start(&storage, StartOptions::default()).is_err());

        let paused = pause(&storage).unwrap();
        assert!(paused.is_pause);
        assert_eq!(paused.paused_activity_id, Some(a1.id));
        let entries = storage.list_entries().unwrap();
        assert_eq!(entries.len(), 1);
        assert!(!entries[0].is_pause);
        assert_eq!(entries[0].notes, "note");

        let continued = continue_timer(&storage).unwrap();
        assert!(!continued.is_pause);
        assert_eq!(continued.activity_id, a1.id);
        assert_eq!(continued.notes, "note");

        let patched = patch(
            &storage,
            TimerPatch {
                activity_id: Some(a2.id),
                notes: Some("changed".to_string()),
                tag_ids: None,
            },
        )
        .unwrap();
        assert_eq!(patched.activity_id, a2.id);
        assert_eq!(patched.notes, "changed");

        let outcome = stop(&storage, StopBehavior::Save, Some(now_ms())).unwrap();
        assert!(outcome.saved);
        assert!(outcome.entry.is_some());
        assert!(storage.get_active_timer().unwrap().is_none());
        let entries = storage.list_entries().unwrap();
        assert_eq!(entries.len(), 3);
        assert_eq!(entries.iter().filter(|e| e.is_pause).count(), 1);
        assert!(entries.iter().any(|e| e.activity_name == "Review"));
        fs::remove_dir_all(dir).ok();
    }

    #[test]
    fn short_recording_discard_behavior() {
        let dir = temp_dir("short");
        let storage = Storage::open_in_memory(&dir).unwrap();
        let (client, project, a1, _) = seed(&storage);
        storage
            .save_selection(Selection {
                client_id: Some(client.id),
                project_id: Some(project.id),
                activity_id: Some(a1.id),
            })
            .unwrap();
        let mut settings = storage.get_settings().unwrap();
        settings.recording_below_two_minutes = RecordingBehavior::Ignore;
        storage.save_settings(settings).unwrap();

        start(&storage, StartOptions::default()).unwrap();
        let outcome = stop(&storage, StopBehavior::Auto, None).unwrap();
        assert!(!outcome.saved);
        assert!(outcome.entry.is_none());
        assert!(storage.list_entries().unwrap().is_empty());

        start(&storage, StartOptions::default()).unwrap();
        let outcome = stop(&storage, StopBehavior::Save, None).unwrap();
        assert!(outcome.saved);
        assert_eq!(storage.list_entries().unwrap().len(), 1);
        fs::remove_dir_all(dir).ok();
    }
}
