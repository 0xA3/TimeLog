use crate::models::*;
use rusqlite::{params, Connection, OptionalExtension};
use std::collections::HashMap;
use std::fs;
use std::path::{Path, PathBuf};
use std::time::{Duration, SystemTime, UNIX_EPOCH};

const SCHEMA_VERSION: i64 = 3;
const SETTINGS_KEY: &str = "settings";
const ACTIVE_TIMER_KEY: &str = "active_timer";
const SELECTION_KEY: &str = "selection";
const SELECTION_MEMORY_KEY: &str = "selection_memory";
const LOG_FILTER_KEY: &str = "log_filter";

pub struct Storage {
    conn: Connection,
    data_dir: PathBuf,
    config_path: PathBuf,
}

fn now_ms() -> i64 {
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|d| d.as_millis() as i64)
        .unwrap_or(0)
}

fn copy_dir_missing(src: &Path, dst: &Path) -> Result<(), String> {
    if !src.is_dir() {
        return Ok(());
    }
    fs::create_dir_all(dst).map_err(|e| e.to_string())?;
    for entry in fs::read_dir(src).map_err(|e| e.to_string())? {
        let entry = entry.map_err(|e| e.to_string())?;
        let from = entry.path();
        let to = dst.join(entry.file_name());
        if from.is_dir() {
            copy_dir_missing(&from, &to)?;
        } else if from.is_file() && !to.exists() {
            fs::copy(&from, &to).map_err(|e| e.to_string())?;
        }
    }
    Ok(())
}

/// Copies database, exports and backups from a legacy data directory if the
/// target directory does not contain a database yet.
pub fn migrate_legacy_data(old_dir: &Path, new_dir: &Path) -> Result<(), String> {
    if !old_dir.is_dir() {
        return Ok(());
    }
    fs::create_dir_all(new_dir).map_err(|e| e.to_string())?;
    let old_db = old_dir.join("timelog.db");
    let new_db = new_dir.join("timelog.db");
    if old_db.exists() && !new_db.exists() {
        let mut dst = Connection::open(&new_db).map_err(|e| e.to_string())?;
        let src = Connection::open(&old_db).map_err(|e| e.to_string())?;
        {
            let backup = rusqlite::backup::Backup::new(&src, &mut dst)
                .map_err(|e| e.to_string())?;
            backup
                .run_to_completion(100, Duration::from_millis(0), None)
                .map_err(|e| e.to_string())?;
        }
        copy_dir_missing(&old_dir.join("exports"), &new_dir.join("exports"))?;
        copy_dir_missing(&old_dir.join("backups"), &new_dir.join("backups"))?;
    }
    Ok(())
}

fn map_row_bool(v: i64) -> bool {
    v != 0
}

fn normalize_name(name: &str) -> String {
    name.trim().to_lowercase()
}

fn remap_ids(ids: &[i64], remap: &HashMap<i64, i64>) -> Vec<i64> {
    let mut out = Vec::new();
    for id in ids {
        let mapped = remap.get(id).copied().unwrap_or(*id);
        if !out.contains(&mapped) {
            out.push(mapped);
        }
    }
    out
}

impl Storage {
    #[cfg(test)]
    pub fn open(path: &Path) -> Result<Self, String> {
        let data_dir = path
            .parent()
            .map(|p| p.to_path_buf())
            .unwrap_or_else(|| PathBuf::from("."));
        let config_path = data_dir.join("config.json");
        Self::open_with_config(path, data_dir, config_path)
    }

    pub fn open_with_config(
        path: &Path,
        data_dir: PathBuf,
        config_path: PathBuf,
    ) -> Result<Self, String> {
        if let Some(parent) = path.parent() {
            if !parent.as_os_str().is_empty() {
                fs::create_dir_all(parent).map_err(|e| e.to_string())?;
            }
        }
        fs::create_dir_all(&data_dir).map_err(|e| e.to_string())?;
        fs::create_dir_all(data_dir.join("exports")).map_err(|e| e.to_string())?;
        fs::create_dir_all(data_dir.join("backups")).map_err(|e| e.to_string())?;
        let conn = Connection::open(path).map_err(|e| e.to_string())?;
        let storage = Self {
            conn,
            data_dir,
            config_path,
        };
        storage.init()?;
        Ok(storage)
    }

    #[cfg(test)]
    pub fn open_in_memory(data_dir: &Path) -> Result<Self, String> {
        let conn = Connection::open_in_memory().map_err(|e| e.to_string())?;
        let storage = Self {
            conn,
            data_dir: data_dir.to_path_buf(),
            config_path: data_dir.join("config.json"),
        };
        storage.init()?;
        Ok(storage)
    }

    pub fn data_dir(&self) -> PathBuf {
        self.data_dir.clone()
    }

    pub fn data_dir_string(&self) -> String {
        self.data_dir.to_string_lossy().to_string()
    }

    pub fn relocate_data_directory(&mut self, new_dir: &Path) -> Result<String, String> {
        if new_dir == self.data_dir {
            return Ok(self.data_dir_string());
        }
        fs::create_dir_all(new_dir).map_err(|e| e.to_string())?;
        fs::create_dir_all(new_dir.join("exports")).map_err(|e| e.to_string())?;
        fs::create_dir_all(new_dir.join("backups")).map_err(|e| e.to_string())?;
        let new_db_path = new_dir.join("timelog.db");
        if !new_db_path.exists() {
            let mut dst = Connection::open(&new_db_path).map_err(|e| e.to_string())?;
            {
                let backup = rusqlite::backup::Backup::new(&self.conn, &mut dst)
                    .map_err(|e| e.to_string())?;
                backup
                    .run_to_completion(100, Duration::from_millis(0), None)
                    .map_err(|e| e.to_string())?;
            }
            copy_dir_missing(&self.data_dir.join("exports"), &new_dir.join("exports"))?;
            copy_dir_missing(&self.data_dir.join("backups"), &new_dir.join("backups"))?;
        }
        let new_conn = Connection::open(&new_db_path).map_err(|e| e.to_string())?;
        let old_conn = std::mem::replace(&mut self.conn, new_conn);
        let old_dir = std::mem::replace(&mut self.data_dir, new_dir.to_path_buf());
        if let Err(err) = self.init() {
            self.conn = old_conn;
            self.data_dir = old_dir;
            return Err(err);
        }
        drop(old_conn);
        self.write_config()?;
        Ok(self.data_dir_string())
    }

    fn write_config(&self) -> Result<(), String> {
        if let Some(parent) = self.config_path.parent() {
            if !parent.as_os_str().is_empty() {
                fs::create_dir_all(parent).map_err(|e| e.to_string())?;
            }
        }
        let config = serde_json::json!({
            "dataDir": self.data_dir.to_string_lossy()
        });
        fs::write(
            &self.config_path,
            serde_json::to_string_pretty(&config).map_err(|e| e.to_string())?,
        )
        .map_err(|e| e.to_string())
    }

    fn init(&self) -> Result<(), String> {
        self.conn
            .execute_batch(
                "PRAGMA foreign_keys = ON;
                 PRAGMA journal_mode = WAL;",
            )
            .map_err(|e| e.to_string())?;
        let version: i64 = self
            .conn
            .pragma_query_value(None, "user_version", |row| row.get(0))
            .map_err(|e| e.to_string())?;
        if version == 0 {
            self.create_schema_v2()?;
        } else {
            if version < 2 {
                self.migrate_to_v2()?;
            }
            if version < 3 {
                self.migrate_to_v3()?;
            }
        }
        if version < SCHEMA_VERSION {
            self.conn
                .pragma_update(None, "user_version", SCHEMA_VERSION)
                .map_err(|e| e.to_string())?;
        }
        Ok(())
    }

    fn create_schema_v2(&self) -> Result<(), String> {
        self.conn
            .execute_batch(
                "CREATE TABLE IF NOT EXISTS clients (
                    id INTEGER PRIMARY KEY AUTOINCREMENT,
                    name TEXT NOT NULL,
                    archived INTEGER NOT NULL DEFAULT 0,
                    created_at INTEGER NOT NULL
                );

                CREATE TABLE IF NOT EXISTS projects (
                    id INTEGER PRIMARY KEY AUTOINCREMENT,
                    client_id INTEGER NOT NULL REFERENCES clients(id) ON DELETE CASCADE,
                    name TEXT NOT NULL,
                    hourly_rate_cents INTEGER,
                    archived INTEGER NOT NULL DEFAULT 0,
                    created_at INTEGER NOT NULL
                );

                CREATE TABLE IF NOT EXISTS activities (
                    id INTEGER PRIMARY KEY AUTOINCREMENT,
                    name TEXT NOT NULL,
                    created_at INTEGER NOT NULL
                );

                CREATE TABLE IF NOT EXISTS project_activities (
                    project_id INTEGER NOT NULL REFERENCES projects(id) ON DELETE CASCADE,
                    activity_id INTEGER NOT NULL REFERENCES activities(id) ON DELETE CASCADE,
                    PRIMARY KEY (project_id, activity_id)
                );

                CREATE TABLE IF NOT EXISTS entries (
                    id INTEGER PRIMARY KEY AUTOINCREMENT,
                    project_id INTEGER NOT NULL REFERENCES projects(id) ON DELETE CASCADE,
                    activity_id INTEGER NOT NULL REFERENCES activities(id) ON DELETE CASCADE,
                    start_ms INTEGER NOT NULL,
                    end_ms INTEGER NOT NULL,
                    notes TEXT NOT NULL DEFAULT '',
                    is_pause INTEGER NOT NULL DEFAULT 0,
                    created_at INTEGER NOT NULL,
                    CHECK (end_ms >= start_ms)
                );

                CREATE TABLE IF NOT EXISTS tags (
                    id INTEGER PRIMARY KEY AUTOINCREMENT,
                    name TEXT NOT NULL,
                    created_at INTEGER NOT NULL
                );

                CREATE TABLE IF NOT EXISTS entry_tags (
                    entry_id INTEGER NOT NULL REFERENCES entries(id) ON DELETE CASCADE,
                    tag_id INTEGER NOT NULL REFERENCES tags(id) ON DELETE CASCADE,
                    PRIMARY KEY (entry_id, tag_id)
                );

                CREATE TABLE IF NOT EXISTS settings (
                    key TEXT PRIMARY KEY,
                    value TEXT NOT NULL
                );

                CREATE INDEX IF NOT EXISTS idx_projects_client ON projects(client_id);
                CREATE INDEX IF NOT EXISTS idx_project_activities_activity ON project_activities(activity_id);
                CREATE INDEX IF NOT EXISTS idx_entries_project ON entries(project_id);
                CREATE INDEX IF NOT EXISTS idx_entries_start ON entries(start_ms);
                CREATE INDEX IF NOT EXISTS idx_entry_tags_tag ON entry_tags(tag_id);",
            )
            .map_err(|e| e.to_string())
    }

    /// v1 stored one project per activity. v2 makes activities global and links
    /// them to projects through `project_activities`.
    fn migrate_to_v2(&self) -> Result<(), String> {
        self.conn
            .execute_batch(
                "PRAGMA foreign_keys = OFF;
                 BEGIN;
                 CREATE TABLE activities_new (
                    id INTEGER PRIMARY KEY AUTOINCREMENT,
                    name TEXT NOT NULL,
                    created_at INTEGER NOT NULL
                 );
                 INSERT INTO activities_new (id, name, created_at)
                    SELECT id, name, created_at FROM activities;
                 CREATE TABLE project_activities_tmp (
                    project_id INTEGER NOT NULL,
                    activity_id INTEGER NOT NULL,
                    PRIMARY KEY (project_id, activity_id)
                 );
                 INSERT OR IGNORE INTO project_activities_tmp (project_id, activity_id)
                    SELECT project_id, id FROM activities;
                 DROP TABLE activities;
                 ALTER TABLE activities_new RENAME TO activities;
                 CREATE TABLE project_activities (
                    project_id INTEGER NOT NULL REFERENCES projects(id) ON DELETE CASCADE,
                    activity_id INTEGER NOT NULL REFERENCES activities(id) ON DELETE CASCADE,
                    PRIMARY KEY (project_id, activity_id)
                 );
                 INSERT OR IGNORE INTO project_activities (project_id, activity_id)
                    SELECT project_id, activity_id FROM project_activities_tmp;
                 DROP TABLE project_activities_tmp;
                 CREATE INDEX IF NOT EXISTS idx_project_activities_activity
                    ON project_activities(activity_id);
                 COMMIT;
                 PRAGMA foreign_keys = ON;",
            )
            .map_err(|e| e.to_string())
    }

    /// v3 merges clients and projects that share the same trimmed,
    /// case-insensitive name, preserving their projects, entries and selection.
    fn migrate_to_v3(&self) -> Result<(), String> {
        let mut log_filter = self.get_log_filter()?;
        self.conn
            .execute_batch("BEGIN;")
            .map_err(|e| e.to_string())?;
        let result = (|| -> Result<(), String> {
            let mut client_remap: HashMap<i64, i64> = HashMap::new();
            let mut clients: Vec<(i64, String, bool)> = Vec::new();
            {
                let mut stmt = self
                    .conn
                    .prepare("SELECT id, name, archived FROM clients ORDER BY id")
                    .map_err(|e| e.to_string())?;
                let rows = stmt
                    .query_map([], |row| {
                        Ok((
                            row.get::<_, i64>(0)?,
                            row.get::<_, String>(1)?,
                            map_row_bool(row.get::<_, i64>(2)?),
                        ))
                    })
                    .map_err(|e| e.to_string())?;
                for row in rows {
                    clients.push(row.map_err(|e| e.to_string())?);
                }
            }
            let mut client_groups: HashMap<String, Vec<(i64, String, bool)>> = HashMap::new();
            for client in clients {
                client_groups
                    .entry(normalize_name(&client.1))
                    .or_default()
                    .push(client);
            }
            let mut duplicate_clients: Vec<Vec<(i64, String, bool)>> = client_groups
                .into_values()
                .filter(|group| group.len() > 1)
                .collect();
            duplicate_clients.sort_by_key(|group| group.iter().map(|c| c.0).min().unwrap_or(0));
            for group in duplicate_clients {
                let canonical_id = group[0].0;
                let all_archived = group.iter().all(|client| client.2);
                self.conn
                    .execute(
                        "UPDATE clients SET archived = ?1 WHERE id = ?2",
                        params![all_archived as i64, canonical_id],
                    )
                    .map_err(|e| e.to_string())?;
                for (duplicate_id, _, _) in group.iter().skip(1) {
                    self.conn
                        .execute(
                            "UPDATE projects SET client_id = ?1 WHERE client_id = ?2",
                            params![canonical_id, duplicate_id],
                        )
                        .map_err(|e| e.to_string())?;
                    self.conn
                        .execute("DELETE FROM clients WHERE id = ?1", params![duplicate_id])
                        .map_err(|e| e.to_string())?;
                    client_remap.insert(*duplicate_id, canonical_id);
                }
            }

            let mut project_remap: HashMap<i64, i64> = HashMap::new();
            let mut projects: Vec<(i64, i64, String, bool, Option<i64>)> = Vec::new();
            {
                let mut stmt = self
                    .conn
                    .prepare(
                        "SELECT id, client_id, name, archived, hourly_rate_cents
                         FROM projects ORDER BY id",
                    )
                    .map_err(|e| e.to_string())?;
                let rows = stmt
                    .query_map([], |row| {
                        Ok((
                            row.get::<_, i64>(0)?,
                            row.get::<_, i64>(1)?,
                            row.get::<_, String>(2)?,
                            map_row_bool(row.get::<_, i64>(3)?),
                            row.get::<_, Option<i64>>(4)?,
                        ))
                    })
                    .map_err(|e| e.to_string())?;
                for row in rows {
                    projects.push(row.map_err(|e| e.to_string())?);
                }
            }
            let mut project_groups: HashMap<(i64, String), Vec<(i64, i64, String, bool, Option<i64>)>> =
                HashMap::new();
            for project in projects {
                project_groups
                    .entry((project.1, normalize_name(&project.2)))
                    .or_default()
                    .push(project);
            }
            let mut duplicate_projects: Vec<Vec<(i64, i64, String, bool, Option<i64>)>> =
                project_groups
                    .into_values()
                    .filter(|group| group.len() > 1)
                    .collect();
            duplicate_projects.sort_by_key(|group| group.iter().map(|p| p.0).min().unwrap_or(0));
            for group in duplicate_projects {
                let canonical_id = group[0].0;
                let all_archived = group.iter().all(|project| project.3);
                let merged_rate = group.iter().find_map(|project| project.4).or(group[0].4);
                self.conn
                    .execute(
                        "UPDATE projects
                         SET archived = ?1, hourly_rate_cents = ?2
                         WHERE id = ?3",
                        params![all_archived as i64, merged_rate, canonical_id],
                    )
                    .map_err(|e| e.to_string())?;
                for (duplicate_id, _, _, _, _) in group.iter().skip(1) {
                    self.conn
                        .execute(
                            "INSERT OR IGNORE INTO project_activities (project_id, activity_id)
                             SELECT ?1, activity_id FROM project_activities WHERE project_id = ?2",
                            params![canonical_id, duplicate_id],
                        )
                        .map_err(|e| e.to_string())?;
                    self.conn
                        .execute(
                            "UPDATE entries SET project_id = ?1 WHERE project_id = ?2",
                            params![canonical_id, duplicate_id],
                        )
                        .map_err(|e| e.to_string())?;
                    self.conn
                        .execute("DELETE FROM projects WHERE id = ?1", params![duplicate_id])
                        .map_err(|e| e.to_string())?;
                    project_remap.insert(*duplicate_id, canonical_id);
                }
            }
            self.cleanup_orphan_activities()?;

            if !client_remap.is_empty() || !project_remap.is_empty() {
                let mut selection = self.get_selection()?;
                let mut selection_changed = false;
                if let Some(client_id) = selection.client_id {
                    if let Some(mapped) = client_remap.get(&client_id) {
                        selection.client_id = Some(*mapped);
                        selection_changed = true;
                    }
                }
                if let Some(project_id) = selection.project_id {
                    if let Some(mapped) = project_remap.get(&project_id) {
                        selection.project_id = Some(*mapped);
                        selection_changed = true;
                    }
                }
                if selection_changed {
                    self.save_selection(selection)?;
                }

                if let Some(mut timer) = self.get_active_timer()? {
                    let mut timer_changed = false;
                    if let Some(mapped) = client_remap.get(&timer.client_id) {
                        timer.client_id = *mapped;
                        timer_changed = true;
                    }
                    if let Some(mapped) = project_remap.get(&timer.project_id) {
                        timer.project_id = *mapped;
                        timer_changed = true;
                    }
                    if timer_changed {
                        self.save_active_timer(timer)?;
                    }
                }

                let memory = self.load_selection_memory_raw()?;
                let mut project_memory = HashMap::new();
                for (client_id, project_id) in &memory.projects {
                    if !client_remap.contains_key(client_id) {
                        let project_id = project_remap.get(project_id).copied().unwrap_or(*project_id);
                        project_memory.insert(*client_id, project_id);
                    }
                }
                for (client_id, project_id) in &memory.projects {
                    if let Some(mapped_client) = client_remap.get(client_id) {
                        let project_id = project_remap.get(project_id).copied().unwrap_or(*project_id);
                        project_memory.entry(*mapped_client).or_insert(project_id);
                    }
                }
                let mut activity_memory = HashMap::new();
                for (project_id, activity_id) in &memory.activities {
                    if !project_remap.contains_key(project_id) {
                        activity_memory.insert(*project_id, *activity_id);
                    }
                }
                for (project_id, activity_id) in &memory.activities {
                    if let Some(mapped_project) = project_remap.get(project_id) {
                        activity_memory.entry(*mapped_project).or_insert(*activity_id);
                    }
                }
                self.store_selection_memory(&SelectionMemory {
                    projects: project_memory,
                    activities: activity_memory,
                })?;

                log_filter.client_ids = remap_ids(&log_filter.client_ids, &client_remap);
                log_filter.project_ids = remap_ids(&log_filter.project_ids, &project_remap);
                self.save_log_filter(log_filter)?;
            }
            Ok(())
        })();
        match result {
            Ok(()) => self
                .conn
                .execute_batch("COMMIT;")
                .map_err(|e| e.to_string()),
            Err(err) => {
                let _ = self.conn.execute_batch("ROLLBACK;");
                Err(err)
            }
        }
    }

    fn validate_name(name: &str, kind: &str) -> Result<String, String> {
        let trimmed = name.trim();
        if trimmed.is_empty() {
            Err(format!("{kind} name must not be empty"))
        } else {
            Ok(trimmed.to_string())
        }
    }

    fn client_exists(&self, id: i64) -> Result<bool, String> {
        self.conn
            .query_row("SELECT 1 FROM clients WHERE id = ?1", params![id], |_| Ok(true))
            .optional()
            .map(|v| v.is_some())
            .map_err(|e| e.to_string())
    }

    fn project_exists(&self, id: i64) -> Result<bool, String> {
        self.conn
            .query_row("SELECT 1 FROM projects WHERE id = ?1", params![id], |_| Ok(true))
            .optional()
            .map(|v| v.is_some())
            .map_err(|e| e.to_string())
    }

    fn activity_exists(&self, id: i64) -> Result<bool, String> {
        self.conn
            .query_row("SELECT 1 FROM activities WHERE id = ?1", params![id], |_| Ok(true))
            .optional()
            .map(|v| v.is_some())
            .map_err(|e| e.to_string())
    }

    fn tag_exists(&self, id: i64) -> Result<bool, String> {
        self.conn
            .query_row("SELECT 1 FROM tags WHERE id = ?1", params![id], |_| Ok(true))
            .optional()
            .map(|v| v.is_some())
            .map_err(|e| e.to_string())
    }

    pub fn validate_selection(&self, selection: &Selection) -> Result<(), String> {
        if let Some(client_id) = selection.client_id {
            if !self.client_exists(client_id)? {
                return Err(format!("Client {client_id} not found"));
            }
        }
        if let Some(project_id) = selection.project_id {
            let client_id = selection
                .client_id
                .ok_or_else(|| "A client must be selected for the project".to_string())?;
            let project = self.get_project(project_id)?;
            if project.client_id != client_id {
                return Err(format!(
                    "Project {project_id} does not belong to client {client_id}"
                ));
            }
        }
        if let Some(activity_id) = selection.activity_id {
            let project_id = selection
                .project_id
                .ok_or_else(|| "A project must be selected for the activity".to_string())?;
            self.validate_entry_refs(project_id, activity_id)?;
        }
        Ok(())
    }

    pub fn validate_tags(&self, tag_ids: &[i64]) -> Result<(), String> {
        for tag_id in tag_ids {
            let exists: Option<i64> = self
                .conn
                .query_row("SELECT id FROM tags WHERE id = ?1", params![tag_id], |row| row.get(0))
                .optional()
                .map_err(|e| e.to_string())?;
            if exists.is_none() {
                return Err(format!("Tag {tag_id} not found"));
            }
        }
        Ok(())
    }

    pub fn rename_activity(&self, id: i64, name: &str) -> Result<Activity, String> {
        let name = Self::validate_name(name, "Activity")?;
        let changed = self
            .conn
            .execute(
                "UPDATE activities SET name = ?1 WHERE id = ?2",
                params![name, id],
            )
            .map_err(|e| e.to_string())?;
        if changed == 0 {
            return Err(format!("Activity {id} not found"));
        }
        self.get_activity(id)
    }

    // ---------- Clients ----------

    pub fn list_clients(&self, include_archived: bool) -> Result<Vec<Client>, String> {
        let mut stmt = self
            .conn
            .prepare(
                "SELECT id, name, archived, created_at FROM clients
                 WHERE (?1 != 0 OR archived = 0)
                 ORDER BY name COLLATE NOCASE, id",
            )
            .map_err(|e| e.to_string())?;
        let rows = stmt
            .query_map(params![include_archived as i64], |row| {
                Ok(Client {
                    id: row.get(0)?,
                    name: row.get(1)?,
                    archived: map_row_bool(row.get::<_, i64>(2)?),
                    created_at: row.get(3)?,
                })
            })
            .map_err(|e| e.to_string())?;
        rows.collect::<Result<Vec<_>, _>>().map_err(|e| e.to_string())
    }

    pub fn get_client(&self, id: i64) -> Result<Client, String> {
        self.conn
            .query_row(
                "SELECT id, name, archived, created_at FROM clients WHERE id = ?1",
                params![id],
                |row| {
                    Ok(Client {
                        id: row.get(0)?,
                        name: row.get(1)?,
                        archived: map_row_bool(row.get::<_, i64>(2)?),
                        created_at: row.get(3)?,
                    })
                },
            )
            .optional()
            .map_err(|e| e.to_string())?
            .ok_or_else(|| format!("Client {id} not found"))
    }

    fn find_client_by_name(&self, name: &str, exclude_id: Option<i64>) -> Result<Option<Client>, String> {
        let key = normalize_name(name);
        for client in self.list_clients(true)? {
            if Some(client.id) != exclude_id && normalize_name(&client.name) == key {
                return Ok(Some(client));
            }
        }
        Ok(None)
    }

    pub fn save_client(&self, input: ClientInput) -> Result<Client, String> {
        let name = Self::validate_name(&input.name, "Client")?;
        if let Some(existing) = self.find_client_by_name(&name, input.id)? {
            if input.id.is_none() {
                return Ok(existing);
            }
            return Err(format!("Client '{}' already exists", existing.name));
        }
        match input.id {
            Some(id) => {
                let changed = self
                    .conn
                    .execute(
                        "UPDATE clients SET name = ?1 WHERE id = ?2",
                        params![name, id],
                    )
                    .map_err(|e| e.to_string())?;
                if changed == 0 {
                    return Err(format!("Client {id} not found"));
                }
                self.get_client(id)
            }
            None => {
                self.conn
                    .execute(
                        "INSERT INTO clients (name, archived, created_at) VALUES (?1, 0, ?2)",
                        params![name, now_ms()],
                    )
                    .map_err(|e| e.to_string())?;
                self.get_client(self.conn.last_insert_rowid())
            }
        }
    }

    pub fn delete_client(&self, id: i64) -> Result<(), String> {
        let changed = self
            .conn
            .execute("DELETE FROM clients WHERE id = ?1", params![id])
            .map_err(|e| e.to_string())?;
        if changed == 0 {
            return Err(format!("Client {id} not found"));
        }
        self.cleanup_orphan_activities()?;
        Ok(())
    }

    pub fn set_client_archived(&self, id: i64, archived: bool) -> Result<Client, String> {
        let changed = self
            .conn
            .execute(
                "UPDATE clients SET archived = ?1 WHERE id = ?2",
                params![archived as i64, id],
            )
            .map_err(|e| e.to_string())?;
        if changed == 0 {
            return Err(format!("Client {id} not found"));
        }
        self.get_client(id)
    }

    // ---------- Projects ----------

    pub fn list_projects(
        &self,
        client_id: i64,
        include_archived: bool,
    ) -> Result<Vec<Project>, String> {
        let mut stmt = self
            .conn
            .prepare(
                "SELECT id, client_id, name, hourly_rate_cents, archived, created_at
                 FROM projects
                 WHERE client_id = ?1 AND (?2 != 0 OR archived = 0)
                 ORDER BY name COLLATE NOCASE, id",
            )
            .map_err(|e| e.to_string())?;
        let rows = stmt
            .query_map(params![client_id, include_archived as i64], |row| {
                Ok(Project {
                    id: row.get(0)?,
                    client_id: row.get(1)?,
                    name: row.get(2)?,
                    hourly_rate_cents: row.get(3)?,
                    archived: map_row_bool(row.get::<_, i64>(4)?),
                    created_at: row.get(5)?,
                })
            })
            .map_err(|e| e.to_string())?;
        rows.collect::<Result<Vec<_>, _>>().map_err(|e| e.to_string())
    }

    pub fn list_all_projects(&self, include_archived: bool) -> Result<Vec<Project>, String> {
        let mut stmt = self
            .conn
            .prepare(
                "SELECT id, client_id, name, hourly_rate_cents, archived, created_at
                 FROM projects
                 WHERE (?1 != 0 OR archived = 0)
                 ORDER BY name COLLATE NOCASE, id",
            )
            .map_err(|e| e.to_string())?;
        let rows = stmt
            .query_map(params![include_archived as i64], |row| {
                Ok(Project {
                    id: row.get(0)?,
                    client_id: row.get(1)?,
                    name: row.get(2)?,
                    hourly_rate_cents: row.get(3)?,
                    archived: map_row_bool(row.get::<_, i64>(4)?),
                    created_at: row.get(5)?,
                })
            })
            .map_err(|e| e.to_string())?;
        rows.collect::<Result<Vec<_>, _>>().map_err(|e| e.to_string())
    }

    pub fn get_project(&self, id: i64) -> Result<Project, String> {
        self.conn
            .query_row(
                "SELECT id, client_id, name, hourly_rate_cents, archived, created_at
                 FROM projects WHERE id = ?1",
                params![id],
                |row| {
                    Ok(Project {
                        id: row.get(0)?,
                        client_id: row.get(1)?,
                        name: row.get(2)?,
                        hourly_rate_cents: row.get(3)?,
                        archived: map_row_bool(row.get::<_, i64>(4)?),
                        created_at: row.get(5)?,
                    })
                },
            )
            .optional()
            .map_err(|e| e.to_string())?
            .ok_or_else(|| format!("Project {id} not found"))
    }

    fn find_project_by_name(
        &self,
        client_id: i64,
        name: &str,
        exclude_id: Option<i64>,
    ) -> Result<Option<Project>, String> {
        let key = normalize_name(name);
        for project in self.list_projects(client_id, true)? {
            if Some(project.id) != exclude_id && normalize_name(&project.name) == key {
                return Ok(Some(project));
            }
        }
        Ok(None)
    }

    pub fn save_project(&self, input: ProjectInput) -> Result<Project, String> {
        let name = Self::validate_name(&input.name, "Project")?;
        if !self.client_exists(input.client_id)? {
            return Err(format!("Client {} not found", input.client_id));
        }
        if let Some(rate) = input.hourly_rate_cents {
            if rate < 0 {
                return Err("Hourly rate must not be negative".to_string());
            }
        }
        if let Some(existing) = self.find_project_by_name(input.client_id, &name, input.id)? {
            if input.id.is_none() {
                return Ok(existing);
            }
            return Err(format!(
                "Project '{}' already exists for this client",
                existing.name
            ));
        }
        match input.id {
            Some(id) => {
                let changed = self
                    .conn
                    .execute(
                        "UPDATE projects
                         SET client_id = ?1, name = ?2, hourly_rate_cents = ?3
                         WHERE id = ?4",
                        params![input.client_id, name, input.hourly_rate_cents, id],
                    )
                    .map_err(|e| e.to_string())?;
                if changed == 0 {
                    return Err(format!("Project {id} not found"));
                }
                self.get_project(id)
            }
            None => {
                self.conn
                    .execute(
                        "INSERT INTO projects (client_id, name, hourly_rate_cents, archived, created_at)
                         VALUES (?1, ?2, ?3, 0, ?4)",
                        params![input.client_id, name, input.hourly_rate_cents, now_ms()],
                    )
                    .map_err(|e| e.to_string())?;
                self.get_project(self.conn.last_insert_rowid())
            }
        }
    }

    pub fn delete_project(&self, id: i64) -> Result<(), String> {
        let changed = self
            .conn
            .execute("DELETE FROM projects WHERE id = ?1", params![id])
            .map_err(|e| e.to_string())?;
        if changed == 0 {
            return Err(format!("Project {id} not found"));
        }
        self.cleanup_orphan_activities()?;
        Ok(())
    }

    pub fn set_project_archived(&self, id: i64, archived: bool) -> Result<Project, String> {
        let changed = self
            .conn
            .execute(
                "UPDATE projects SET archived = ?1 WHERE id = ?2",
                params![archived as i64, id],
            )
            .map_err(|e| e.to_string())?;
        if changed == 0 {
            return Err(format!("Project {id} not found"));
        }
        self.get_project(id)
    }

    // ---------- Activities ----------

    fn cleanup_orphan_activities(&self) -> Result<(), String> {
        self.conn
            .execute(
                "DELETE FROM activities
                 WHERE id NOT IN (SELECT activity_id FROM project_activities)",
                [],
            )
            .map_err(|e| e.to_string())?;
        Ok(())
    }

    pub fn list_activities(&self, project_id: i64) -> Result<Vec<Activity>, String> {
        let mut stmt = self
            .conn
            .prepare(
                "SELECT a.id, a.name, a.created_at
                 FROM activities a
                 JOIN project_activities pa ON pa.activity_id = a.id
                 WHERE pa.project_id = ?1
                 ORDER BY a.name COLLATE NOCASE, a.id",
            )
            .map_err(|e| e.to_string())?;
        let rows = stmt
            .query_map(params![project_id], |row| {
                Ok(Activity {
                    id: row.get(0)?,
                    name: row.get(1)?,
                    created_at: row.get(2)?,
                })
            })
            .map_err(|e| e.to_string())?;
        rows.collect::<Result<Vec<_>, _>>().map_err(|e| e.to_string())
    }

    pub fn list_all_activities(&self) -> Result<Vec<Activity>, String> {
        let mut stmt = self
            .conn
            .prepare(
                "SELECT id, name, created_at FROM activities
                 ORDER BY name COLLATE NOCASE, id",
            )
            .map_err(|e| e.to_string())?;
        let rows = stmt
            .query_map([], |row| {
                Ok(Activity {
                    id: row.get(0)?,
                    name: row.get(1)?,
                    created_at: row.get(2)?,
                })
            })
            .map_err(|e| e.to_string())?;
        rows.collect::<Result<Vec<_>, _>>().map_err(|e| e.to_string())
    }

    pub fn get_activity(&self, id: i64) -> Result<Activity, String> {
        self.conn
            .query_row(
                "SELECT id, name, created_at FROM activities WHERE id = ?1",
                params![id],
                |row| {
                    Ok(Activity {
                        id: row.get(0)?,
                        name: row.get(1)?,
                        created_at: row.get(2)?,
                    })
                },
            )
            .optional()
            .map_err(|e| e.to_string())?
            .ok_or_else(|| format!("Activity {id} not found"))
    }

    fn link_project_activity(&self, project_id: i64, activity_id: i64) -> Result<(), String> {
        let activity_exists: Option<i64> = self
            .conn
            .query_row(
                "SELECT 1 FROM activities WHERE id = ?1",
                params![activity_id],
                |row| row.get(0),
            )
            .optional()
            .map_err(|e| e.to_string())?;
        if activity_exists.is_none() {
            return Err(format!("Activity {activity_id} not found"));
        }
        self.conn
            .execute(
                "INSERT OR IGNORE INTO project_activities (project_id, activity_id)
                 VALUES (?1, ?2)",
                params![project_id, activity_id],
            )
            .map_err(|e| e.to_string())?;
        Ok(())
    }

    pub fn add_project_activity(
        &self,
        project_id: i64,
        activity_id: i64,
    ) -> Result<Activity, String> {
        if !self.project_exists(project_id)? {
            return Err(format!("Project {project_id} not found"));
        }
        self.link_project_activity(project_id, activity_id)?;
        self.get_activity(activity_id)
    }

    pub fn save_activity(&self, input: ActivityInput) -> Result<Activity, String> {
        let name = Self::validate_name(&input.name, "Activity")?;
        if !self.project_exists(input.project_id)? {
            return Err(format!("Project {} not found", input.project_id));
        }
        match input.id {
            Some(id) => {
                let changed = self
                    .conn
                    .execute(
                        "UPDATE activities SET name = ?1 WHERE id = ?2",
                        params![name, id],
                    )
                    .map_err(|e| e.to_string())?;
                if changed == 0 {
                    return Err(format!("Activity {id} not found"));
                }
                self.link_project_activity(input.project_id, id)?;
                self.get_activity(id)
            }
            None => {
                let existing: Option<i64> = self
                    .conn
                    .query_row(
                        "SELECT id FROM activities
                         WHERE name = ?1 COLLATE NOCASE
                         ORDER BY id LIMIT 1",
                        params![name],
                        |row| row.get(0),
                    )
                    .optional()
                    .map_err(|e| e.to_string())?;
                let activity_id = match existing {
                    Some(id) => id,
                    None => {
                        self.conn
                            .execute(
                                "INSERT INTO activities (name, created_at) VALUES (?1, ?2)",
                                params![name, now_ms()],
                            )
                            .map_err(|e| e.to_string())?;
                        self.conn.last_insert_rowid()
                    }
                };
                self.link_project_activity(input.project_id, activity_id)?;
                self.get_activity(activity_id)
            }
        }
    }

    /// Removes an activity from one project. Log entries of that project for
    /// this activity are deleted as well. The global activity is kept while
    /// other projects still use it.
    pub fn delete_activity(&self, project_id: i64, activity_id: i64) -> Result<(), String> {
        let tx = self
            .conn
            .unchecked_transaction()
            .map_err(|e| e.to_string())?;
        let changed = tx
            .execute(
                "DELETE FROM project_activities WHERE project_id = ?1 AND activity_id = ?2",
                params![project_id, activity_id],
            )
            .map_err(|e| e.to_string())?;
        if changed == 0 {
            return Err(format!(
                "Activity {activity_id} is not assigned to project {project_id}"
            ));
        }
        tx.execute(
            "DELETE FROM entries WHERE project_id = ?1 AND activity_id = ?2",
            params![project_id, activity_id],
        )
        .map_err(|e| e.to_string())?;
        let remaining: i64 = tx
            .query_row(
                "SELECT COUNT(*) FROM project_activities WHERE activity_id = ?1",
                params![activity_id],
                |row| row.get(0),
            )
            .map_err(|e| e.to_string())?;
        if remaining == 0 {
            tx.execute(
                "DELETE FROM activities WHERE id = ?1",
                params![activity_id],
            )
            .map_err(|e| e.to_string())?;
        }
        tx.commit().map_err(|e| e.to_string())?;
        Ok(())
    }

    // ---------- Tags ----------

    pub fn list_tags(&self) -> Result<Vec<Tag>, String> {
        let mut stmt = self
            .conn
            .prepare(
                "SELECT id, name, created_at FROM tags
                 ORDER BY name COLLATE NOCASE, id",
            )
            .map_err(|e| e.to_string())?;
        let rows = stmt
            .query_map([], |row| {
                Ok(Tag {
                    id: row.get(0)?,
                    name: row.get(1)?,
                    created_at: row.get(2)?,
                })
            })
            .map_err(|e| e.to_string())?;
        rows.collect::<Result<Vec<_>, _>>().map_err(|e| e.to_string())
    }

    pub fn get_tag(&self, id: i64) -> Result<Tag, String> {
        self.conn
            .query_row(
                "SELECT id, name, created_at FROM tags WHERE id = ?1",
                params![id],
                |row| {
                    Ok(Tag {
                        id: row.get(0)?,
                        name: row.get(1)?,
                        created_at: row.get(2)?,
                    })
                },
            )
            .optional()
            .map_err(|e| e.to_string())?
            .ok_or_else(|| format!("Tag {id} not found"))
    }

    pub fn save_tag(&self, input: TagInput) -> Result<Tag, String> {
        let name = Self::validate_name(&input.name, "Tag")?;
        match input.id {
            Some(id) => {
                let changed = self
                    .conn
                    .execute(
                        "UPDATE tags SET name = ?1 WHERE id = ?2",
                        params![name, id],
                    )
                    .map_err(|e| e.to_string())?;
                if changed == 0 {
                    return Err(format!("Tag {id} not found"));
                }
                self.get_tag(id)
            }
            None => {
                self.conn
                    .execute(
                        "INSERT INTO tags (name, created_at) VALUES (?1, ?2)",
                        params![name, now_ms()],
                    )
                    .map_err(|e| e.to_string())?;
                self.get_tag(self.conn.last_insert_rowid())
            }
        }
    }

    pub fn delete_tag(&self, id: i64) -> Result<(), String> {
        let changed = self
            .conn
            .execute("DELETE FROM tags WHERE id = ?1", params![id])
            .map_err(|e| e.to_string())?;
        if changed == 0 {
            return Err(format!("Tag {id} not found"));
        }
        Ok(())
    }

    // ---------- Entries ----------

    pub fn list_entries(&self) -> Result<Vec<Entry>, String> {
        let mut stmt = self
            .conn
            .prepare(
                "SELECT e.id, p.client_id, c.name, e.project_id, p.name,
                        e.activity_id, a.name, e.start_ms, e.end_ms, e.notes,
                        e.is_pause, p.hourly_rate_cents
                 FROM entries e
                 JOIN projects p ON p.id = e.project_id
                 JOIN clients c ON c.id = p.client_id
                 JOIN activities a ON a.id = e.activity_id
                 ORDER BY e.start_ms ASC, e.id ASC",
            )
            .map_err(|e| e.to_string())?;
        let rows = stmt
            .query_map([], |row| {
                Ok(Entry {
                    id: row.get(0)?,
                    client_id: row.get(1)?,
                    client_name: row.get(2)?,
                    project_id: row.get(3)?,
                    project_name: row.get(4)?,
                    activity_id: row.get(5)?,
                    activity_name: row.get(6)?,
                    start_ms: row.get(7)?,
                    end_ms: row.get(8)?,
                    notes: row.get(9)?,
                    is_pause: map_row_bool(row.get::<_, i64>(10)?),
                    hourly_rate_cents: row.get(11)?,
                    tags: Vec::new(),
                })
            })
            .map_err(|e| e.to_string())?;
        let mut entries = rows
            .collect::<Result<Vec<_>, _>>()
            .map_err(|e| e.to_string())?;
        for entry in &mut entries {
            entry.tags = self.tags_for_entry(entry.id)?;
        }
        Ok(entries)
    }

    fn tags_for_entry(&self, entry_id: i64) -> Result<Vec<Tag>, String> {
        let mut stmt = self
            .conn
            .prepare(
                "SELECT t.id, t.name, t.created_at
                 FROM entry_tags et
                 JOIN tags t ON t.id = et.tag_id
                 WHERE et.entry_id = ?1
                 ORDER BY t.name COLLATE NOCASE, t.id",
            )
            .map_err(|e| e.to_string())?;
        let rows = stmt
            .query_map(params![entry_id], |row| {
                Ok(Tag {
                    id: row.get(0)?,
                    name: row.get(1)?,
                    created_at: row.get(2)?,
                })
            })
            .map_err(|e| e.to_string())?;
        rows.collect::<Result<Vec<_>, _>>().map_err(|e| e.to_string())
    }

    pub fn get_entry(&self, id: i64) -> Result<Entry, String> {
        let mut entry = self
            .conn
            .query_row(
                "SELECT e.id, p.client_id, c.name, e.project_id, p.name,
                        e.activity_id, a.name, e.start_ms, e.end_ms, e.notes,
                        e.is_pause, p.hourly_rate_cents
                 FROM entries e
                 JOIN projects p ON p.id = e.project_id
                 JOIN clients c ON c.id = p.client_id
                 JOIN activities a ON a.id = e.activity_id
                 WHERE e.id = ?1",
                params![id],
                |row| {
                    Ok(Entry {
                        id: row.get(0)?,
                        client_id: row.get(1)?,
                        client_name: row.get(2)?,
                        project_id: row.get(3)?,
                        project_name: row.get(4)?,
                        activity_id: row.get(5)?,
                        activity_name: row.get(6)?,
                        start_ms: row.get(7)?,
                        end_ms: row.get(8)?,
                        notes: row.get(9)?,
                        is_pause: map_row_bool(row.get::<_, i64>(10)?),
                        hourly_rate_cents: row.get(11)?,
                        tags: Vec::new(),
                    })
                },
            )
            .optional()
            .map_err(|e| e.to_string())?
            .ok_or_else(|| format!("Entry {id} not found"))?;
        entry.tags = self.tags_for_entry(entry.id)?;
        Ok(entry)
    }

    pub fn validate_entry_refs(&self, project_id: i64, activity_id: i64) -> Result<(), String> {
        if !self.project_exists(project_id)? {
            return Err(format!("Project {project_id} not found"));
        }
        let activity_exists: Option<i64> = self
            .conn
            .query_row(
                "SELECT 1 FROM activities WHERE id = ?1",
                params![activity_id],
                |row| row.get(0),
            )
            .optional()
            .map_err(|e| e.to_string())?;
        if activity_exists.is_none() {
            return Err(format!("Activity {activity_id} not found"));
        }
        let linked: Option<i64> = self
            .conn
            .query_row(
                "SELECT 1 FROM project_activities
                 WHERE project_id = ?1 AND activity_id = ?2",
                params![project_id, activity_id],
                |row| row.get(0),
            )
            .optional()
            .map_err(|e| e.to_string())?;
        if linked.is_none() {
            return Err(format!(
                "Activity {activity_id} is not assigned to project {project_id}"
            ));
        }
        Ok(())
    }

    fn replace_entry_tags(&self, entry_id: i64, tag_ids: &[i64]) -> Result<(), String> {
        self.conn
            .execute("DELETE FROM entry_tags WHERE entry_id = ?1", params![entry_id])
            .map_err(|e| e.to_string())?;
        let mut seen = Vec::new();
        for tag_id in tag_ids {
            if seen.contains(tag_id) {
                continue;
            }
            seen.push(*tag_id);
            let tag_exists: Option<i64> = self
                .conn
                .query_row("SELECT id FROM tags WHERE id = ?1", params![tag_id], |row| row.get(0))
                .optional()
                .map_err(|e| e.to_string())?;
            if tag_exists.is_none() {
                return Err(format!("Tag {tag_id} not found"));
            }
            self.conn
                .execute(
                    "INSERT INTO entry_tags (entry_id, tag_id) VALUES (?1, ?2)",
                    params![entry_id, tag_id],
                )
                .map_err(|e| e.to_string())?;
        }
        Ok(())
    }

    pub fn save_entry(&self, input: EntryInput) -> Result<Entry, String> {
        if input.end_ms < input.start_ms {
            return Err("End time must not be before start time".to_string());
        }
        self.validate_entry_refs(input.project_id, input.activity_id)?;
        let notes = input.notes.trim().to_string();
        let is_pause = input.is_pause as i64;
        let id = match input.id {
            Some(id) => {
                let changed = self
                    .conn
                    .execute(
                        "UPDATE entries
                         SET project_id = ?1, activity_id = ?2, start_ms = ?3,
                             end_ms = ?4, notes = ?5, is_pause = ?6
                         WHERE id = ?7",
                        params![
                            input.project_id,
                            input.activity_id,
                            input.start_ms,
                            input.end_ms,
                            notes,
                            is_pause,
                            id
                        ],
                    )
                    .map_err(|e| e.to_string())?;
                if changed == 0 {
                    return Err(format!("Entry {id} not found"));
                }
                id
            }
            None => {
                self.conn
                    .execute(
                        "INSERT INTO entries
                            (project_id, activity_id, start_ms, end_ms, notes, is_pause, created_at)
                         VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7)",
                        params![
                            input.project_id,
                            input.activity_id,
                            input.start_ms,
                            input.end_ms,
                            notes,
                            is_pause,
                            now_ms()
                        ],
                    )
                    .map_err(|e| e.to_string())?;
                self.conn.last_insert_rowid()
            }
        };
        self.replace_entry_tags(id, &input.tag_ids)?;
        self.get_entry(id)
    }

    pub fn delete_entry(&self, id: i64) -> Result<(), String> {
        let changed = self
            .conn
            .execute("DELETE FROM entries WHERE id = ?1", params![id])
            .map_err(|e| e.to_string())?;
        if changed == 0 {
            return Err(format!("Entry {id} not found"));
        }
        Ok(())
    }

    pub fn delete_entries(&mut self, ids: &[i64]) -> Result<usize, String> {
        let tx = self.conn.transaction().map_err(|e| e.to_string())?;
        let mut deleted = 0usize;
        for id in ids {
            deleted += tx
                .execute("DELETE FROM entries WHERE id = ?1", params![id])
                .map_err(|e| e.to_string())?;
        }
        tx.commit().map_err(|e| e.to_string())?;
        Ok(deleted)
    }

    // ---------- Settings ----------

    pub fn get_settings(&self) -> Result<Settings, String> {
        let raw: Option<String> = self
            .conn
            .query_row(
                "SELECT value FROM settings WHERE key = ?1",
                params![SETTINGS_KEY],
                |row| row.get(0),
            )
            .optional()
            .map_err(|e| e.to_string())?;
        match raw {
            Some(json) => serde_json::from_str(&json).map_err(|e| e.to_string()),
            None => Ok(Settings::default()),
        }
    }

    pub fn save_settings(&self, settings: Settings) -> Result<Settings, String> {
        if settings.wifi_port < 1000 {
            return Err("WiFi port must be a 4 or 5 digit number".to_string());
        }
        if settings.api_port < 1000 {
            return Err("API port must be a 4 or 5 digit number".to_string());
        }
        let json = serde_json::to_string(&settings).map_err(|e| e.to_string())?;
        self.conn
            .execute(
                "INSERT INTO settings (key, value) VALUES (?1, ?2)
                 ON CONFLICT(key) DO UPDATE SET value = excluded.value",
                params![SETTINGS_KEY, json],
            )
            .map_err(|e| e.to_string())?;
        Ok(settings)
    }

    // ---------- Active timer ----------

    pub fn get_active_timer(&self) -> Result<Option<ActiveTimer>, String> {
        let raw: Option<String> = self
            .conn
            .query_row(
                "SELECT value FROM settings WHERE key = ?1",
                params![ACTIVE_TIMER_KEY],
                |row| row.get(0),
            )
            .optional()
            .map_err(|e| e.to_string())?;
        match raw {
            Some(json) => serde_json::from_str(&json)
                .map(Some)
                .map_err(|e| e.to_string()),
            None => Ok(None),
        }
    }

    pub fn save_active_timer(&self, timer: ActiveTimer) -> Result<ActiveTimer, String> {
        if timer.start_ms < 0 {
            return Err("Active timer start time is invalid".to_string());
        }
        let project_client: Option<i64> = self
            .conn
            .query_row(
                "SELECT client_id FROM projects WHERE id = ?1",
                params![timer.project_id],
                |row| row.get(0),
            )
            .optional()
            .map_err(|e| e.to_string())?;
        match project_client {
            None => return Err(format!("Project {} not found", timer.project_id)),
            Some(cid) if cid != timer.client_id => {
                return Err(format!(
                    "Project {} does not belong to client {}",
                    timer.project_id, timer.client_id
                ))
            }
            Some(_) => {}
        }
        self.validate_entry_refs(timer.project_id, timer.activity_id)?;
        if let Some(paused_id) = timer.paused_activity_id {
            self.validate_entry_refs(timer.project_id, paused_id)?;
        }
        let json = serde_json::to_string(&timer).map_err(|e| e.to_string())?;
        self.conn
            .execute(
                "INSERT INTO settings (key, value) VALUES (?1, ?2)
                 ON CONFLICT(key) DO UPDATE SET value = excluded.value",
                params![ACTIVE_TIMER_KEY, json],
            )
            .map_err(|e| e.to_string())?;
        Ok(timer)
    }

    pub fn clear_active_timer(&self) -> Result<(), String> {
        self.conn
            .execute(
                "DELETE FROM settings WHERE key = ?1",
                params![ACTIVE_TIMER_KEY],
            )
            .map_err(|e| e.to_string())?;
        Ok(())
    }

    // ---------- Last selection ----------

    pub fn get_selection(&self) -> Result<Selection, String> {
        let raw: Option<String> = self
            .conn
            .query_row(
                "SELECT value FROM settings WHERE key = ?1",
                params![SELECTION_KEY],
                |row| row.get(0),
            )
            .optional()
            .map_err(|e| e.to_string())?;
        match raw {
            Some(json) => serde_json::from_str(&json).map_err(|e| e.to_string()),
            None => Ok(Selection::default()),
        }
    }

    pub fn save_selection(&self, selection: Selection) -> Result<Selection, String> {
        let json = serde_json::to_string(&selection).map_err(|e| e.to_string())?;
        self.conn
            .execute(
                "INSERT INTO settings (key, value) VALUES (?1, ?2)
                 ON CONFLICT(key) DO UPDATE SET value = excluded.value",
                params![SELECTION_KEY, json],
            )
            .map_err(|e| e.to_string())?;
        let mut memory = self.load_selection_memory_raw()?;
        if let (Some(client_id), Some(project_id)) = (selection.client_id, selection.project_id) {
            memory.projects.insert(client_id, project_id);
        }
        if let (Some(project_id), Some(activity_id)) =
            (selection.project_id, selection.activity_id)
        {
            memory.activities.insert(project_id, activity_id);
        }
        self.store_selection_memory(&memory)?;
        Ok(selection)
    }

    fn load_selection_memory_raw(&self) -> Result<SelectionMemory, String> {
        let raw: Option<String> = self
            .conn
            .query_row(
                "SELECT value FROM settings WHERE key = ?1",
                params![SELECTION_MEMORY_KEY],
                |row| row.get(0),
            )
            .optional()
            .map_err(|e| e.to_string())?;
        match raw {
            Some(json) => Ok(serde_json::from_str(&json).unwrap_or_default()),
            None => Ok(SelectionMemory::default()),
        }
    }

    fn store_selection_memory(&self, memory: &SelectionMemory) -> Result<(), String> {
        let json = serde_json::to_string(memory).map_err(|e| e.to_string())?;
        self.conn
            .execute(
                "INSERT INTO settings (key, value) VALUES (?1, ?2)
                 ON CONFLICT(key) DO UPDATE SET value = excluded.value",
                params![SELECTION_MEMORY_KEY, json],
            )
            .map_err(|e| e.to_string())?;
        Ok(())
    }

    pub fn get_selection_memory(&self) -> Result<SelectionMemory, String> {
        let mut memory = self.load_selection_memory_raw()?;
        let projects: Vec<(i64, i64)> = memory.projects.iter().map(|(k, v)| (*k, *v)).collect();
        for (client_id, project_id) in projects {
            let valid = match self.get_project(project_id) {
                Ok(project) => project.client_id == client_id,
                Err(_) => false,
            };
            if !valid {
                memory.projects.remove(&client_id);
            }
        }
        let activities: Vec<(i64, i64)> =
            memory.activities.iter().map(|(k, v)| (*k, *v)).collect();
        for (project_id, activity_id) in activities {
            if self.validate_entry_refs(project_id, activity_id).is_err() {
                memory.activities.remove(&project_id);
            }
        }
        Ok(memory)
    }

    // ---------- Log filter ----------

    pub fn get_log_filter(&self) -> Result<LogFilter, String> {
        let raw: Option<String> = self
            .conn
            .query_row(
                "SELECT value FROM settings WHERE key = ?1",
                params![LOG_FILTER_KEY],
                |row| row.get(0),
            )
            .optional()
            .map_err(|e| e.to_string())?;
        let mut filter: LogFilter = match raw {
            Some(json) => serde_json::from_str(&json).unwrap_or_default(),
            None => LogFilter::default(),
        };
        filter.client_ids.retain(|id| self.client_exists(*id).unwrap_or(false));
        filter.project_ids.retain(|id| self.project_exists(*id).unwrap_or(false));
        filter.activity_ids.retain(|id| self.activity_exists(*id).unwrap_or(false));
        filter.tag_ids.retain(|id| self.tag_exists(*id).unwrap_or(false));
        Ok(filter)
    }

    pub fn save_log_filter(&self, filter: LogFilter) -> Result<LogFilter, String> {
        let json = serde_json::to_string(&filter).map_err(|e| e.to_string())?;
        self.conn
            .execute(
                "INSERT INTO settings (key, value) VALUES (?1, ?2)
                 ON CONFLICT(key) DO UPDATE SET value = excluded.value",
                params![LOG_FILTER_KEY, json],
            )
            .map_err(|e| e.to_string())?;
        Ok(filter)
    }

    // ---------- Export files / file manager ----------

    fn data_subdir(kind: &str) -> Result<&'static str, String> {
        match kind {
            "export" => Ok("exports"),
            "backup" => Ok("backups"),
            _ => Err(format!("Unknown file kind: {kind}")),
        }
    }

    pub fn save_export(&self, filename: &str, content: &str) -> Result<String, String> {
        let path = self.resolve_data_file("exports", filename)?;
        fs::write(&path, content.as_bytes()).map_err(|e| e.to_string())?;
        Ok(path.to_string_lossy().to_string())
    }

    pub fn save_pdf_export(&self, request: PdfExportRequest) -> Result<String, String> {
        let path = self.resolve_data_file("exports", &request.filename)?;
        let bytes = build_pdf(
            &request.title,
            &request.headers,
            &request.rows,
            &request.paper_size,
            &request.orientation,
            &request.combine_lines,
        );
        fs::write(&path, bytes).map_err(|e| e.to_string())?;
        Ok(path.to_string_lossy().to_string())
    }

    pub fn list_data_files(&self) -> Result<Vec<DataFile>, String> {
        let mut files = Vec::new();
        for (kind, subdir) in [("export", "exports"), ("backup", "backups")] {
            let dir = self.data_dir.join(subdir);
            if !dir.exists() {
                continue;
            }
            for entry in fs::read_dir(&dir).map_err(|e| e.to_string())? {
                let entry = entry.map_err(|e| e.to_string())?;
                let path = entry.path();
                if !path.is_file() {
                    continue;
                }
                let metadata = entry.metadata().map_err(|e| e.to_string())?;
                let modified_ms = metadata
                    .modified()
                    .ok()
                    .and_then(|t| t.duration_since(UNIX_EPOCH).ok())
                    .map(|d| d.as_millis() as i64)
                    .unwrap_or(0);
                let name = path
                    .file_name()
                    .and_then(|n| n.to_str())
                    .unwrap_or_default()
                    .to_string();
                files.push(DataFile {
                    name,
                    kind: kind.to_string(),
                    size: metadata.len(),
                    modified_ms,
                    path: path.to_string_lossy().to_string(),
                });
            }
        }
        files.sort_by(|a, b| b.modified_ms.cmp(&a.modified_ms).then(a.name.cmp(&b.name)));
        Ok(files)
    }

    fn resolve_existing_data_file(&self, kind: &str, name: &str) -> Result<PathBuf, String> {
        let subdir = Self::data_subdir(kind)?;
        let path = self.resolve_data_file(subdir, name)?;
        if !path.exists() {
            return Err(format!("File {name} not found"));
        }
        Ok(path)
    }

    pub fn read_data_file(&self, kind: &str, name: &str) -> Result<String, String> {
        let path = self.resolve_existing_data_file(kind, name)?;
        fs::read_to_string(&path).map_err(|e| e.to_string())
    }

    pub fn rename_data_file(&self, kind: &str, old_name: &str, new_name: &str) -> Result<(), String> {
        let old_path = self.resolve_existing_data_file(kind, old_name)?;
        let subdir = Self::data_subdir(kind)?;
        let new_path = self.resolve_data_file(subdir, new_name)?;
        if new_path.exists() {
            return Err(format!("File {new_name} already exists"));
        }
        fs::rename(&old_path, &new_path).map_err(|e| e.to_string())
    }

    pub fn delete_data_file(&self, kind: &str, name: &str) -> Result<(), String> {
        let path = self.resolve_existing_data_file(kind, name)?;
        fs::remove_file(&path).map_err(|e| e.to_string())
    }

    pub fn open_data_file(&self, kind: &str, name: &str) -> Result<(), String> {
        let path = self.resolve_existing_data_file(kind, name)?;
        open_with_default_app(&path)
    }

    pub fn show_data_file_in_folder(&self, kind: &str, name: &str) -> Result<(), String> {
        let path = self.resolve_existing_data_file(kind, name)?;
        show_in_folder(&path)
    }

    // ---------- Backup / restore / reset ----------

    fn resolve_data_file(&self, subdir: &str, filename: &str) -> Result<PathBuf, String> {
        let trimmed = filename.trim();
        if trimmed.is_empty() {
            return Err("File name must not be empty".to_string());
        }
        let candidate = Path::new(trimmed);
        let mut components = candidate.components();
        let first = components.next();
        let single = match first {
            Some(std::path::Component::Normal(_)) => components.next().is_none(),
            _ => false,
        };
        if !single {
            return Err("File name must not contain path separators".to_string());
        }
        let dir = self.data_dir.join(subdir);
        fs::create_dir_all(&dir).map_err(|e| e.to_string())?;
        Ok(dir.join(trimmed))
    }

    pub fn read_data_file_bytes(&self, kind: &str, name: &str) -> Result<Vec<u8>, String> {
        let path = self.resolve_existing_data_file(kind, name)?;
        fs::read(&path).map_err(|e| e.to_string())
    }

    pub fn list_backups(&self) -> Result<Vec<String>, String> {
        let dir = self.data_dir.join("backups");
        if !dir.exists() {
            return Ok(Vec::new());
        }
        let mut names = Vec::new();
        for entry in fs::read_dir(&dir).map_err(|e| e.to_string())? {
            let entry = entry.map_err(|e| e.to_string())?;
            let path = entry.path();
            if path.is_file() {
                if let Some(name) = path.file_name().and_then(|n| n.to_str()) {
                    names.push(name.to_string());
                }
            }
        }
        names.sort();
        Ok(names)
    }

    pub fn backup_database(&self, filename: &str) -> Result<String, String> {
        let path = self.resolve_data_file("backups", filename)?;
        if path.exists() {
            fs::remove_file(&path).map_err(|e| e.to_string())?;
        }
        let mut dst = Connection::open(&path).map_err(|e| e.to_string())?;
        {
            let backup = rusqlite::backup::Backup::new(&self.conn, &mut dst)
                .map_err(|e| e.to_string())?;
            backup
                .run_to_completion(100, Duration::from_millis(0), None)
                .map_err(|e| e.to_string())?;
        }
        Ok(path.to_string_lossy().to_string())
    }

    pub fn restore_database(&mut self, filename: &str) -> Result<(), String> {
        let path = self.resolve_data_file("backups", filename)?;
        if !path.exists() {
            return Err(format!("Backup file {} not found", filename));
        }
        let src = Connection::open(&path).map_err(|e| e.to_string())?;
        {
            let backup = rusqlite::backup::Backup::new(&src, &mut self.conn)
                .map_err(|e| e.to_string())?;
            backup
                .run_to_completion(100, Duration::from_millis(0), None)
                .map_err(|e| e.to_string())?;
        }
        self.init()
    }

    pub fn reset_database(&self) -> Result<(), String> {
        self.conn
            .execute_batch(
                "BEGIN;
                 DELETE FROM entry_tags;
                 DELETE FROM entries;
                 DELETE FROM project_activities;
                 DELETE FROM activities;
                 DELETE FROM projects;
                 DELETE FROM clients;
                 DELETE FROM tags;
                 DELETE FROM settings WHERE key IN ('active_timer', 'selection', 'selection_memory', 'log_filter');
                 DELETE FROM sqlite_sequence
                    WHERE name IN ('clients', 'projects', 'activities', 'entries', 'tags');
                 COMMIT;",
            )
            .map_err(|e| e.to_string())
    }
}

fn truncate_chars(s: &str, max: usize) -> String {
    if s.chars().count() <= max {
        return s.to_string();
    }
    if max <= 2 {
        return s.chars().take(max).collect();
    }
    let mut out: String = s.chars().take(max - 2).collect();
    out.push_str("..");
    out
}

fn pdf_escape(s: &str) -> Vec<u8> {
    let mut out = Vec::new();
    for ch in s.chars() {
        let code = ch as u32;
        let c: u8 = if code <= 255 { code as u8 } else { b'?' };
        match c {
            b'(' => out.extend_from_slice(b"\\("),
            b')' => out.extend_from_slice(b"\\)"),
            b'\\' => out.extend_from_slice(b"\\\\"),
            _ => {
                if c < 32 || (127..160).contains(&c) {
                    out.push(b' ');
                } else {
                    out.push(c);
                }
            }
        }
    }
    out
}

fn pdf_text(stream: &mut Vec<u8>, x: f64, y: f64, size: f64, bold: bool, text: &str) {
    let font = if bold { "F2" } else { "F1" };
    stream.extend_from_slice(
        format!("BT /{} {:.2} Tf {:.2} {:.2} Td (", font, size, x, y).as_bytes(),
    );
    stream.extend_from_slice(&pdf_escape(text));
    stream.extend_from_slice(b") Tj ET\n");
}

fn build_pdf(
    title: &str,
    headers: &[String],
    rows: &[Vec<String>],
    paper_size: &str,
    orientation: &str,
    combine_lines: &[String],
) -> Vec<u8> {
    let (mut width, mut height) = if paper_size.eq_ignore_ascii_case("letter") {
        (612.0, 792.0)
    } else {
        (595.0, 842.0)
    };
    if orientation.eq_ignore_ascii_case("landscape") {
        std::mem::swap(&mut width, &mut height);
    }
    let margin = 28.0;
    let usable_w = width - margin * 2.0;
    let ncols = headers.len().max(1);
    let font_size = if ncols > 9 {
        6.0
    } else if ncols > 6 {
        7.0
    } else {
        8.0
    };
    let line_h = font_size + 3.0;
    let col_w = usable_w / ncols as f64;
    let max_chars = ((col_w / (font_size * 0.52)).floor() as usize)
        .max(3)
        .saturating_sub(1);

    let draw_row = |stream: &mut Vec<u8>,
                    y: f64,
                    cells: &[String],
                    bold: bool| {
        for (i, cell) in cells.iter().enumerate() {
            let text = truncate_chars(cell, max_chars);
            pdf_text(
                stream,
                margin + i as f64 * col_w,
                y,
                font_size,
                bold,
                &text,
            );
        }
    };
    let draw_header = |stream: &mut Vec<u8>, y: f64| {
        for (i, head) in headers.iter().enumerate() {
            let text = truncate_chars(head, max_chars);
            pdf_text(
                stream,
                margin + i as f64 * col_w,
                y,
                font_size,
                true,
                &text,
            );
        }
        let line_y = y - 3.5;
        stream.extend_from_slice(
            format!(
                "0.5 w {:.2} {:.2} m {:.2} {:.2} l S\n",
                margin,
                line_y,
                margin + usable_w,
                line_y
            )
            .as_bytes(),
        );
    };

    let mut pages: Vec<Vec<u8>> = Vec::new();
    let mut stream: Vec<u8> = Vec::new();
    let mut y = height - margin - 10.0;

    if !title.trim().is_empty() {
        pdf_text(&mut stream, margin, y, 13.0, true, title.trim());
        y -= 20.0;
    }
    if !combine_lines.is_empty() {
        pdf_text(&mut stream, margin, y, 8.5, true, "Combined");
        y -= 12.0;
        for line in combine_lines {
            if y < margin + 20.0 {
                pages.push(std::mem::take(&mut stream));
                y = height - margin - 10.0;
            }
            pdf_text(&mut stream, margin, y, 7.0, false, line);
            y -= 10.0;
        }
        y -= 6.0;
    }
    if !headers.is_empty() {
        if y < margin + 30.0 {
            pages.push(std::mem::take(&mut stream));
            y = height - margin - 10.0;
        }
        draw_header(&mut stream, y);
        y -= line_h + 2.0;
    }
    for row in rows {
        if y < margin + 10.0 {
            pages.push(std::mem::take(&mut stream));
            y = height - margin - 10.0;
            if !headers.is_empty() {
                draw_header(&mut stream, y);
                y -= line_h + 2.0;
            }
        }
        draw_row(&mut stream, y, row, false);
        y -= line_h;
    }
    pages.push(stream);

    let num_pages = pages.len();
    let first_page_obj = 5usize;
    let total_objects = 4 + num_pages * 2;
    let mut buf: Vec<u8> = Vec::new();
    buf.extend_from_slice(b"%PDF-1.4\n%\xE2\xE3\xCF\xD3\n");
    let mut offsets: Vec<usize> = vec![0; total_objects + 1];

    fn write_obj(buf: &mut Vec<u8>, offsets: &mut [usize], num: usize, body: &[u8]) {
        offsets[num] = buf.len();
        buf.extend_from_slice(format!("{} 0 obj\n", num).as_bytes());
        buf.extend_from_slice(body);
        buf.extend_from_slice(b"\nendobj\n");
    }

    write_obj(
        &mut buf,
        &mut offsets,
        1,
        b"<< /Type /Catalog /Pages 2 0 R >>",
    );
    let kids: Vec<String> = (0..num_pages)
        .map(|i| format!("{} 0 R", first_page_obj + i * 2))
        .collect();
    write_obj(
        &mut buf,
        &mut offsets,
        2,
        format!(
            "<< /Type /Pages /Kids [{}] /Count {} >>",
            kids.join(" "),
            num_pages
        )
        .as_bytes(),
    );
    write_obj(
        &mut buf,
        &mut offsets,
        3,
        b"<< /Type /Font /Subtype /Type1 /BaseFont /Helvetica /Encoding /WinAnsiEncoding >>",
    );
    write_obj(
        &mut buf,
        &mut offsets,
        4,
        b"<< /Type /Font /Subtype /Type1 /BaseFont /Helvetica-Bold /Encoding /WinAnsiEncoding >>",
    );

    for (i, page_stream) in pages.iter().enumerate() {
        let page_obj = first_page_obj + i * 2;
        let content_obj = page_obj + 1;
        write_obj(
            &mut buf,
            &mut offsets,
            page_obj,
            format!(
                "<< /Type /Page /Parent 2 0 R /MediaBox [0 0 {:.2} {:.2}] /Resources << /Font << /F1 3 0 R /F2 4 0 R >> >> /Contents {} 0 R >>",
                width, height, content_obj
            )
            .as_bytes(),
        );
        let mut content = Vec::new();
        content.extend_from_slice(
            format!("<< /Length {} >>\nstream\n", page_stream.len()).as_bytes(),
        );
        content.extend_from_slice(page_stream);
        content.extend_from_slice(b"\nendstream");
        write_obj(&mut buf, &mut offsets, content_obj, &content);
    }

    let xref_pos = buf.len();
    buf.extend_from_slice(format!("xref\n0 {}\n", total_objects + 1).as_bytes());
    buf.extend_from_slice(b"0000000000 65535 f \n");
    for n in 1..=total_objects {
        buf.extend_from_slice(format!("{:010} 00000 n \n", offsets[n]).as_bytes());
    }
    buf.extend_from_slice(
        format!(
            "trailer\n<< /Size {} /Root 1 0 R >>\nstartxref\n{}\n%%EOF\n",
            total_objects + 1,
            xref_pos
        )
        .as_bytes(),
    );
    buf
}

#[cfg(windows)]
fn open_with_default_app(path: &Path) -> Result<(), String> {
    std::process::Command::new("explorer")
        .arg(path)
        .spawn()
        .map(|_| ())
        .map_err(|e| e.to_string())
}

#[cfg(not(windows))]
fn open_with_default_app(_path: &Path) -> Result<(), String> {
    Err("Opening files is only supported on Windows".to_string())
}

#[cfg(windows)]
fn show_in_folder(path: &Path) -> Result<(), String> {
    let arg = format!("/select,{}", path.to_string_lossy());
    std::process::Command::new("explorer")
        .arg(arg)
        .spawn()
        .map(|_| ())
        .map_err(|e| e.to_string())
}

#[cfg(not(windows))]
fn show_in_folder(_path: &Path) -> Result<(), String> {
    Err("Showing files in folder is only supported on Windows".to_string())
}

#[cfg(test)]
mod tests {
    use super::*;

    fn temp_dir(name: &str) -> PathBuf {
        let dir = std::env::temp_dir().join(format!(
            "timelog-test-{name}-{}-{}",
            std::process::id(),
            now_ms()
        ));
        fs::create_dir_all(&dir).unwrap();
        dir
    }

    fn seed_project(storage: &Storage) -> (Client, Project, Activity) {
        let client = storage
            .save_client(ClientInput {
                id: None,
                name: "  Is3d ".to_string(),
            })
            .unwrap();
        let project = storage
            .save_project(ProjectInput {
                id: None,
                client_id: client.id,
                name: "XA3 TimeLog".to_string(),
                hourly_rate_cents: Some(8550),
            })
            .unwrap();
        let activity = storage
            .save_activity(ActivityInput {
                id: None,
                project_id: project.id,
                name: "Vorbereitung".to_string(),
            })
            .unwrap();
        (client, project, activity)
    }

    #[test]
    fn crud_lists_and_archive() {
        let dir = temp_dir("crud");
        let storage = Storage::open_in_memory(&dir).unwrap();
        let (client, project, activity) = seed_project(&storage);
        assert_eq!(client.name, "Is3d");
        assert_eq!(project.hourly_rate_cents, Some(8550));
        assert_eq!(activity.name, "Vorbereitung");

        let archived = storage.set_client_archived(client.id, true).unwrap();
        assert!(archived.archived);
        assert_eq!(storage.list_clients(false).unwrap().len(), 0);
        assert_eq!(storage.list_clients(true).unwrap().len(), 1);

        let p_arch = storage.set_project_archived(project.id, true).unwrap();
        assert!(p_arch.archived);
        assert_eq!(storage.list_projects(client.id, false).unwrap().len(), 0);
        assert_eq!(storage.list_projects(client.id, true).unwrap().len(), 1);

        let renamed = storage
            .save_client(ClientInput {
                id: Some(client.id),
                name: "Is3d GmbH".to_string(),
            })
            .unwrap();
        assert_eq!(renamed.name, "Is3d GmbH");
        assert!(renamed.archived);
        fs::remove_dir_all(dir).ok();
    }

    #[test]
    fn validation_errors() {
        let dir = temp_dir("validation");
        let storage = Storage::open_in_memory(&dir).unwrap();
        assert!(storage
            .save_client(ClientInput {
                id: None,
                name: "   ".to_string()
            })
            .is_err());
        let (_, project, _) = seed_project(&storage);
        assert!(storage
            .save_project(ProjectInput {
                id: None,
                client_id: 999,
                name: "X".to_string(),
                hourly_rate_cents: None
            })
            .is_err());
        assert!(storage
            .save_project(ProjectInput {
                id: None,
                client_id: project.client_id,
                name: "X".to_string(),
                hourly_rate_cents: Some(-1)
            })
            .is_err());
        fs::remove_dir_all(dir).ok();
    }

    #[test]
    fn entries_tags_and_cascades() {
        let dir = temp_dir("entries");
        let storage = Storage::open_in_memory(&dir).unwrap();
        let (client, project, activity) = seed_project(&storage);
        let tag_a = storage
            .save_tag(TagInput {
                id: None,
                name: "billing".to_string(),
            })
            .unwrap();
        let tag_b = storage
            .save_tag(TagInput {
                id: None,
                name: "urgent".to_string(),
            })
            .unwrap();

        let entry = storage
            .save_entry(EntryInput {
                id: None,
                project_id: project.id,
                activity_id: activity.id,
                start_ms: 1_000,
                end_ms: 61_000,
                notes: " first ".to_string(),
                is_pause: false,
                tag_ids: vec![tag_a.id, tag_b.id, tag_a.id],
            })
            .unwrap();
        assert_eq!(entry.notes, "first");
        assert_eq!(entry.client_name, "Is3d");
        assert_eq!(entry.project_name, "XA3 TimeLog");
        assert_eq!(entry.activity_name, "Vorbereitung");
        assert_eq!(entry.hourly_rate_cents, Some(8550));
        assert_eq!(entry.tags.len(), 2);

        let updated = storage
            .save_entry(EntryInput {
                id: Some(entry.id),
                project_id: project.id,
                activity_id: activity.id,
                start_ms: 1_000,
                end_ms: 121_000,
                notes: "updated".to_string(),
                is_pause: true,
                tag_ids: vec![tag_b.id],
            })
            .unwrap();
        assert_eq!(updated.notes, "updated");
        assert!(updated.is_pause);
        assert_eq!(updated.tags.len(), 1);
        assert_eq!(updated.tags[0].id, tag_b.id);

        assert!(storage
            .save_entry(EntryInput {
                id: None,
                project_id: project.id,
                activity_id: activity.id,
                start_ms: 5_000,
                end_ms: 1_000,
                notes: String::new(),
                is_pause: false,
                tag_ids: vec![]
            })
            .is_err());

        let other_project = storage
            .save_project(ProjectInput {
                id: None,
                client_id: client.id,
                name: "Other".to_string(),
                hourly_rate_cents: None,
            })
            .unwrap();
        assert!(storage
            .save_entry(EntryInput {
                id: None,
                project_id: other_project.id,
                activity_id: activity.id,
                start_ms: 0,
                end_ms: 1000,
                notes: String::new(),
                is_pause: false,
                tag_ids: vec![]
            })
            .is_err());

        storage.delete_tag(tag_b.id).unwrap();
        let after_tag_delete = storage.get_entry(entry.id).unwrap();
        assert!(after_tag_delete.tags.is_empty());

        storage.delete_client(client.id).unwrap();
        assert!(storage.list_projects(client.id, true).unwrap().is_empty());
        assert!(storage.list_activities(project.id).unwrap().is_empty());
        assert!(storage.list_entries().unwrap().is_empty());
        fs::remove_dir_all(dir).ok();
    }

    #[test]
    fn delete_entries_batch() {
        let dir = temp_dir("batch");
        let mut storage = Storage::open_in_memory(&dir).unwrap();
        let (_, project, activity) = seed_project(&storage);
        let a = storage
            .save_entry(EntryInput {
                id: None,
                project_id: project.id,
                activity_id: activity.id,
                start_ms: 0,
                end_ms: 1000,
                notes: String::new(),
                is_pause: false,
                tag_ids: vec![],
            })
            .unwrap();
        let b = storage
            .save_entry(EntryInput {
                id: None,
                project_id: project.id,
                activity_id: activity.id,
                start_ms: 2000,
                end_ms: 3000,
                notes: String::new(),
                is_pause: false,
                tag_ids: vec![],
            })
            .unwrap();
        assert_eq!(storage.delete_entries(&[a.id, b.id, 999]).unwrap(), 2);
        assert!(storage.list_entries().unwrap().is_empty());
        fs::remove_dir_all(dir).ok();
    }

    #[test]
    fn settings_defaults_and_roundtrip() {
        let dir = temp_dir("settings");
        let storage = Storage::open_in_memory(&dir).unwrap();
        let defaults = storage.get_settings().unwrap();
        assert_eq!(defaults, Settings::default());

        let mut changed = defaults.clone();
        changed.background = Background::Dark;
        changed.button_color = ButtonColor::Red;
        changed.show_archive = true;
        changed.first_day_of_week = Weekday::Sunday;
        changed.wifi_port = 9000;
        storage.save_settings(changed.clone()).unwrap();
        assert_eq!(storage.get_settings().unwrap(), changed);

        let mut invalid = changed;
        invalid.wifi_port = 80;
        assert!(storage.save_settings(invalid).is_err());
        fs::remove_dir_all(dir).ok();
    }

    #[test]
    fn activities_are_shared_across_projects() {
        let dir = temp_dir("shared");
        let storage = Storage::open_in_memory(&dir).unwrap();
        let (client, project1, activity) = seed_project(&storage);
        let project2 = storage
            .save_project(ProjectInput {
                id: None,
                client_id: client.id,
                name: "Second".to_string(),
                hourly_rate_cents: None,
            })
            .unwrap();

        // Creating an activity with an existing name reuses and links it.
        let reused = storage
            .save_activity(ActivityInput {
                id: None,
                project_id: project2.id,
                name: "vorbereitung".to_string(),
            })
            .unwrap();
        assert_eq!(reused.id, activity.id);
        assert_eq!(storage.list_all_activities().unwrap().len(), 1);
        assert_eq!(storage.list_activities(project2.id).unwrap().len(), 1);

        let debugging = storage
            .save_activity(ActivityInput {
                id: None,
                project_id: project1.id,
                name: "Debugging".to_string(),
            })
            .unwrap();
        let linked = storage
            .add_project_activity(project2.id, debugging.id)
            .unwrap();
        assert_eq!(linked.id, debugging.id);
        assert_eq!(storage.list_activities(project2.id).unwrap().len(), 2);

        let e1 = storage
            .save_entry(EntryInput {
                id: None,
                project_id: project1.id,
                activity_id: activity.id,
                start_ms: 0,
                end_ms: 1000,
                notes: String::new(),
                is_pause: false,
                tag_ids: vec![],
            })
            .unwrap();
        let e2 = storage
            .save_entry(EntryInput {
                id: None,
                project_id: project2.id,
                activity_id: activity.id,
                start_ms: 2000,
                end_ms: 3000,
                notes: String::new(),
                is_pause: false,
                tag_ids: vec![],
            })
            .unwrap();

        // Removing from project 1 leaves the shared activity for project 2.
        storage.delete_activity(project1.id, activity.id).unwrap();
        assert_eq!(storage.list_activities(project1.id).unwrap().len(), 1);
        assert_eq!(storage.list_activities(project2.id).unwrap().len(), 2);
        let entries = storage.list_entries().unwrap();
        assert!(entries.iter().all(|e| e.id != e1.id));
        assert!(entries.iter().any(|e| e.id == e2.id));

        // Deleting project 2 removes the now unshared activity as well.
        storage.delete_project(project2.id).unwrap();
        let remaining_all = storage.list_all_activities().unwrap();
        assert_eq!(remaining_all.len(), 1);
        assert_eq!(remaining_all[0].id, debugging.id);
        assert!(storage.list_entries().unwrap().is_empty());
        fs::remove_dir_all(dir).ok();
    }

    #[test]
    fn duplicate_client_and_project_names_are_prevented() {
        let dir = temp_dir("dedupe-create");
        let storage = Storage::open_in_memory(&dir).unwrap();
        let client = storage
            .save_client(ClientInput {
                id: None,
                name: "CodinGame".to_string(),
            })
            .unwrap();
        let reused = storage
            .save_client(ClientInput {
                id: None,
                name: " codinGame ".to_string(),
            })
            .unwrap();
        assert_eq!(reused.id, client.id);
        assert_eq!(storage.list_clients(true).unwrap().len(), 1);

        let other = storage
            .save_client(ClientInput {
                id: None,
                name: "Other".to_string(),
            })
            .unwrap();
        assert!(storage
            .save_client(ClientInput {
                id: Some(other.id),
                name: "CODINGAME".to_string(),
            })
            .is_err());

        let project = storage
            .save_project(ProjectInput {
                id: None,
                client_id: client.id,
                name: "Task".to_string(),
                hourly_rate_cents: None,
            })
            .unwrap();
        let reused_project = storage
            .save_project(ProjectInput {
                id: None,
                client_id: client.id,
                name: " task ".to_string(),
                hourly_rate_cents: None,
            })
            .unwrap();
        assert_eq!(reused_project.id, project.id);
        assert_eq!(storage.list_projects(client.id, true).unwrap().len(), 1);

        let other_project = storage
            .save_project(ProjectInput {
                id: None,
                client_id: client.id,
                name: "Other".to_string(),
                hourly_rate_cents: None,
            })
            .unwrap();
        assert!(storage
            .save_project(ProjectInput {
                id: Some(other_project.id),
                client_id: client.id,
                name: "TASK".to_string(),
                hourly_rate_cents: None,
            })
            .is_err());
        fs::remove_dir_all(dir).ok();
    }

    #[test]
    fn migrates_v2_database_merging_duplicate_names() {
        let dir = temp_dir("dedupe-migrate");
        let db_path = dir.join("v2.db");
        let storage = Storage::open(&db_path).unwrap();
        storage
            .conn
            .execute_batch(
                r#"INSERT INTO clients (id, name, archived, created_at) VALUES
                        (10, 'CodinGame', 1, 1),
                        (11, ' codinGame ', 0, 2),
                        (12, 'Other', 0, 3);
                    INSERT INTO projects (id, client_id, name, hourly_rate_cents, archived, created_at) VALUES
                        (100, 10, 'Same', NULL, 1, 1),
                        (101, 11, ' same ', 500, 0, 2),
                        (102, 11, 'Unique', NULL, 0, 3);
                    INSERT INTO activities (id, name, created_at) VALUES (200, 'Work', 1);
                    INSERT INTO project_activities (project_id, activity_id) VALUES
                        (100, 200), (101, 200), (102, 200);
                    INSERT INTO entries (id, project_id, activity_id, start_ms, end_ms, notes, is_pause, created_at)
                        VALUES (300, 101, 200, 1000, 2000, 'keep', 0, 1);
                    INSERT INTO settings (key, value) VALUES
                        ('selection', '{"clientId":11,"projectId":101,"activityId":200}'),
                        ('active_timer', '{"clientId":11,"projectId":101,"activityId":200,"startMs":1000,"tagIds":[],"notes":"","isPause":false,"pausedActivityId":null,"pausedTagIds":[],"pausedNotes":""}'),
                        ('selection_memory', '{"projects":{"11":101},"activities":{"101":200}}'),
                        ('log_filter', '{"clientIds":[11],"projectIds":[101,102],"activityIds":[200],"tagIds":[],"fromMs":null,"toMs":null}');
                    PRAGMA user_version = 2;"#,
            )
            .unwrap();
        drop(storage);

        let storage = Storage::open(&db_path).unwrap();
        let clients = storage.list_clients(true).unwrap();
        assert_eq!(clients.len(), 2);
        let codin = clients.iter().find(|c| c.id == 10).unwrap();
        assert_eq!(codin.name, "CodinGame");
        assert!(!codin.archived);
        assert!(clients.iter().all(|c| c.id != 11));

        let projects = storage.list_projects(10, true).unwrap();
        assert_eq!(projects.len(), 2);
        let same = projects.iter().find(|p| p.id == 100).unwrap();
        assert_eq!(same.name, "Same");
        assert_eq!(same.hourly_rate_cents, Some(500));
        assert!(!same.archived);
        assert!(projects.iter().any(|p| p.name == "Unique"));
        assert!(projects.iter().all(|p| p.id != 101));

        let entries = storage.list_entries().unwrap();
        assert_eq!(entries.len(), 1);
        assert_eq!(entries[0].project_id, 100);
        assert_eq!(entries[0].client_id, 10);
        assert_eq!(entries[0].notes, "keep");
        let linked = storage.list_activities(100).unwrap();
        assert_eq!(linked.len(), 1);
        assert_eq!(linked[0].id, 200);

        let selection = storage.get_selection().unwrap();
        assert_eq!(selection.client_id, Some(10));
        assert_eq!(selection.project_id, Some(100));
        assert_eq!(selection.activity_id, Some(200));
        let timer = storage.get_active_timer().unwrap().unwrap();
        assert_eq!(timer.client_id, 10);
        assert_eq!(timer.project_id, 100);
        let memory = storage.get_selection_memory().unwrap();
        assert_eq!(memory.projects.get(&10), Some(&100));
        assert_eq!(memory.activities.get(&100), Some(&200));
        let filter = storage.get_log_filter().unwrap();
        assert_eq!(filter.client_ids, vec![10]);
        assert_eq!(filter.project_ids, vec![100, 102]);
        fs::remove_dir_all(dir).ok();
    }

    #[test]
    fn migrates_v1_database_to_shared_activities() {
        let dir = temp_dir("migrate");
        let db_path = dir.join("v1.db");
        {
            let conn = Connection::open(&db_path).unwrap();
            conn.execute_batch(
                "CREATE TABLE clients (
                    id INTEGER PRIMARY KEY AUTOINCREMENT,
                    name TEXT NOT NULL,
                    archived INTEGER NOT NULL DEFAULT 0,
                    created_at INTEGER NOT NULL
                );
                CREATE TABLE projects (
                    id INTEGER PRIMARY KEY AUTOINCREMENT,
                    client_id INTEGER NOT NULL REFERENCES clients(id) ON DELETE CASCADE,
                    name TEXT NOT NULL,
                    hourly_rate_cents INTEGER,
                    archived INTEGER NOT NULL DEFAULT 0,
                    created_at INTEGER NOT NULL
                );
                CREATE TABLE activities (
                    id INTEGER PRIMARY KEY AUTOINCREMENT,
                    project_id INTEGER NOT NULL REFERENCES projects(id) ON DELETE CASCADE,
                    name TEXT NOT NULL,
                    created_at INTEGER NOT NULL
                );
                CREATE TABLE entries (
                    id INTEGER PRIMARY KEY AUTOINCREMENT,
                    project_id INTEGER NOT NULL REFERENCES projects(id) ON DELETE CASCADE,
                    activity_id INTEGER NOT NULL REFERENCES activities(id) ON DELETE CASCADE,
                    start_ms INTEGER NOT NULL,
                    end_ms INTEGER NOT NULL,
                    notes TEXT NOT NULL DEFAULT '',
                    is_pause INTEGER NOT NULL DEFAULT 0,
                    created_at INTEGER NOT NULL
                );
                CREATE TABLE tags (
                    id INTEGER PRIMARY KEY AUTOINCREMENT,
                    name TEXT NOT NULL,
                    created_at INTEGER NOT NULL
                );
                CREATE TABLE entry_tags (
                    entry_id INTEGER NOT NULL REFERENCES entries(id) ON DELETE CASCADE,
                    tag_id INTEGER NOT NULL REFERENCES tags(id) ON DELETE CASCADE,
                    PRIMARY KEY (entry_id, tag_id)
                );
                CREATE TABLE settings (key TEXT PRIMARY KEY, value TEXT NOT NULL);
                PRAGMA user_version = 1;
                INSERT INTO clients (id, name, created_at) VALUES (1, 'Client', 1);
                INSERT INTO projects (id, client_id, name, created_at) VALUES (1, 1, 'Project', 1);
                INSERT INTO activities (id, project_id, name, created_at) VALUES (1, 1, 'Vorbereitung', 1);
                INSERT INTO entries (id, project_id, activity_id, start_ms, end_ms, created_at)
                    VALUES (1, 1, 1, 1000, 2000, 1);",
            )
            .unwrap();
        }
        let storage = Storage::open(&db_path).unwrap();
        let activities = storage.list_activities(1).unwrap();
        assert_eq!(activities.len(), 1);
        assert_eq!(activities[0].name, "Vorbereitung");
        let entries = storage.list_entries().unwrap();
        assert_eq!(entries.len(), 1);
        assert_eq!(entries[0].activity_name, "Vorbereitung");

        let second = storage
            .save_project(ProjectInput {
                id: None,
                client_id: 1,
                name: "Second".to_string(),
                hourly_rate_cents: None,
            })
            .unwrap();
        storage
            .add_project_activity(second.id, activities[0].id)
            .unwrap();
        assert_eq!(storage.list_activities(second.id).unwrap().len(), 1);
        assert_eq!(storage.list_all_activities().unwrap().len(), 1);
        fs::remove_dir_all(dir).ok();
    }

    #[test]
    fn active_timer_roundtrip() {
        let dir = temp_dir("timer");
        let storage = Storage::open_in_memory(&dir).unwrap();
        let (client, project, activity) = seed_project(&storage);
        assert!(storage.get_active_timer().unwrap().is_none());

        let tag = storage
            .save_tag(TagInput {
                id: None,
                name: "focus".to_string(),
            })
            .unwrap();
        let timer = ActiveTimer {
            client_id: client.id,
            project_id: project.id,
            activity_id: activity.id,
            start_ms: 1_700_000_000_000,
            tag_ids: vec![tag.id],
            notes: "working".to_string(),
            is_pause: false,
            paused_activity_id: None,
            paused_tag_ids: vec![],
            paused_notes: String::new(),
        };
        storage.save_active_timer(timer.clone()).unwrap();
        assert_eq!(storage.get_active_timer().unwrap(), Some(timer.clone()));

        assert!(storage
            .save_active_timer(ActiveTimer {
                client_id: client.id + 99,
                ..timer.clone()
            })
            .is_err());

        storage.clear_active_timer().unwrap();
        assert!(storage.get_active_timer().unwrap().is_none());
        fs::remove_dir_all(dir).ok();
    }

    #[test]
    fn selection_roundtrip() {
        let dir = temp_dir("selection");
        let storage = Storage::open_in_memory(&dir).unwrap();
        assert_eq!(storage.get_selection().unwrap(), Selection::default());
        let selection = Selection {
            client_id: Some(3),
            project_id: Some(7),
            activity_id: None,
        };
        storage.save_selection(selection.clone()).unwrap();
        assert_eq!(storage.get_selection().unwrap(), selection);
        fs::remove_dir_all(dir).ok();
    }

    #[test]
    fn selection_remembers_last_project_and_activity() {
        let dir = temp_dir("selection-memory");
        let storage = Storage::open_in_memory(&dir).unwrap();
        let client_a = storage
            .save_client(ClientInput {
                id: None,
                name: "A".to_string(),
            })
            .unwrap();
        let client_b = storage
            .save_client(ClientInput {
                id: None,
                name: "B".to_string(),
            })
            .unwrap();
        let project_a1 = storage
            .save_project(ProjectInput {
                id: None,
                client_id: client_a.id,
                name: "A1".to_string(),
                hourly_rate_cents: None,
            })
            .unwrap();
        let project_a2 = storage
            .save_project(ProjectInput {
                id: None,
                client_id: client_a.id,
                name: "A2".to_string(),
                hourly_rate_cents: None,
            })
            .unwrap();
        let project_b1 = storage
            .save_project(ProjectInput {
                id: None,
                client_id: client_b.id,
                name: "B1".to_string(),
                hourly_rate_cents: None,
            })
            .unwrap();
        let act_a1 = storage
            .save_activity(ActivityInput {
                id: None,
                project_id: project_a1.id,
                name: "Act A1".to_string(),
            })
            .unwrap();
        let act_a2 = storage
            .save_activity(ActivityInput {
                id: None,
                project_id: project_a2.id,
                name: "Act A2".to_string(),
            })
            .unwrap();
        let act_b1 = storage
            .save_activity(ActivityInput {
                id: None,
                project_id: project_b1.id,
                name: "Act B1".to_string(),
            })
            .unwrap();

        storage
            .save_selection(Selection {
                client_id: Some(client_a.id),
                project_id: Some(project_a1.id),
                activity_id: Some(act_a1.id),
            })
            .unwrap();
        storage
            .save_selection(Selection {
                client_id: Some(client_a.id),
                project_id: Some(project_a2.id),
                activity_id: Some(act_a2.id),
            })
            .unwrap();
        storage
            .save_selection(Selection {
                client_id: Some(client_b.id),
                project_id: Some(project_b1.id),
                activity_id: Some(act_b1.id),
            })
            .unwrap();

        let memory = storage.get_selection_memory().unwrap();
        assert_eq!(memory.projects.get(&client_a.id), Some(&project_a2.id));
        assert_eq!(memory.projects.get(&client_b.id), Some(&project_b1.id));
        assert_eq!(memory.activities.get(&project_a1.id), Some(&act_a1.id));
        assert_eq!(memory.activities.get(&project_a2.id), Some(&act_a2.id));
        assert_eq!(memory.activities.get(&project_b1.id), Some(&act_b1.id));

        storage.delete_project(project_a2.id).unwrap();
        let memory = storage.get_selection_memory().unwrap();
        assert!(memory.projects.get(&client_a.id).is_none());
        assert!(memory.activities.get(&project_a2.id).is_none());
        fs::remove_dir_all(dir).ok();
    }

    #[test]
    fn log_filter_roundtrip_cleans_stale_ids() {
        let dir = temp_dir("log-filter");
        let storage = Storage::open_in_memory(&dir).unwrap();
        let (client, project, activity) = seed_project(&storage);
        let tag = storage
            .save_tag(TagInput {
                id: None,
                name: "focus".to_string(),
            })
            .unwrap();
        assert_eq!(storage.get_log_filter().unwrap(), LogFilter::default());
        let filter = LogFilter {
            client_ids: vec![client.id, 999],
            project_ids: vec![project.id],
            activity_ids: vec![activity.id],
            tag_ids: vec![tag.id, 888],
            from_ms: Some(1000),
            to_ms: Some(2000),
        };
        storage.save_log_filter(filter).unwrap();
        let loaded = storage.get_log_filter().unwrap();
        assert_eq!(loaded.client_ids, vec![client.id]);
        assert_eq!(loaded.project_ids, vec![project.id]);
        assert_eq!(loaded.activity_ids, vec![activity.id]);
        assert_eq!(loaded.tag_ids, vec![tag.id]);
        assert_eq!(loaded.from_ms, Some(1000));
        assert_eq!(loaded.to_ms, Some(2000));
        fs::remove_dir_all(dir).ok();
    }

    #[test]
    fn export_files_pdf_and_file_manager() {
        let dir = temp_dir("files");
        let storage = Storage::open_in_memory(&dir).unwrap();
        storage.save_export("test.csv", "a,b\n1,2\n").unwrap();
        let request = PdfExportRequest {
            filename: "out.pdf".to_string(),
            title: "Time recording".to_string(),
            headers: vec!["A".to_string(), "B".to_string()],
            rows: vec![vec!["1".to_string(), "2".to_string()]],
            paper_size: "a4".to_string(),
            orientation: "portrait".to_string(),
            combine_lines: vec!["Combined line".to_string()],
        };
        let pdf_path = storage.save_pdf_export(request).unwrap();
        let bytes = fs::read(&pdf_path).unwrap();
        assert!(bytes.starts_with(b"%PDF-1.4"));
        assert!(bytes.windows(6).any(|w| w == b"%%EOF\n"));

        let files = storage.list_data_files().unwrap();
        assert_eq!(files.len(), 2);
        assert_eq!(storage.read_data_file("export", "test.csv").unwrap(), "a,b\n1,2\n");
        storage.rename_data_file("export", "test.csv", "renamed.csv").unwrap();
        assert!(storage.read_data_file("export", "test.csv").is_err());
        assert_eq!(
            storage.read_data_file("export", "renamed.csv").unwrap(),
            "a,b\n1,2\n"
        );
        storage.delete_data_file("export", "renamed.csv").unwrap();
        assert!(storage.delete_data_file("backup", "out.pdf").is_err());
        fs::remove_dir_all(dir).ok();
    }

    #[test]
    fn relocates_data_directory() {
        let dir = temp_dir("relocate");
        let old_dir = dir.join("old");
        let new_dir = dir.join("new");
        fs::create_dir_all(&old_dir).unwrap();
        let mut storage = Storage::open(&old_dir.join("timelog.db")).unwrap();
        let (client, project, activity) = seed_project(&storage);
        let _ = (client, project, activity);
        storage.save_export("sample.csv", "a,b\n1,2\n").unwrap();
        storage.backup_database("sample-backup.db").unwrap();

        let new_path = storage.relocate_data_directory(&new_dir).unwrap();
        assert_eq!(PathBuf::from(new_path), new_dir);
        assert_eq!(storage.data_dir(), new_dir);
        assert!(new_dir.join("timelog.db").exists());
        assert!(new_dir.join("exports").join("sample.csv").exists());
        assert!(new_dir.join("backups").join("sample-backup.db").exists());
        assert_eq!(storage.list_clients(true).unwrap().len(), 1);
        assert_eq!(
            storage.read_data_file("export", "sample.csv").unwrap(),
            "a,b\n1,2\n"
        );
        let config = fs::read_to_string(old_dir.join("config.json")).unwrap();
        assert!(config.contains("dataDir"));
        assert!(config.contains("new"));
        fs::remove_dir_all(dir).ok();
    }

    #[test]
    fn backup_restore_and_reset() {
        let dir = temp_dir("backup");
        let db_path = dir.join("timelog.db");
        let mut storage = Storage::open(&db_path).unwrap();
        let (_client, project, activity) = seed_project(&storage);
        storage
            .save_entry(EntryInput {
                id: None,
                project_id: project.id,
                activity_id: activity.id,
                start_ms: 0,
                end_ms: 60000,
                notes: "keep".to_string(),
                is_pause: false,
                tag_ids: vec![],
            })
            .unwrap();

        let backup_path = storage.backup_database("unit-test.db").unwrap();
        assert!(Path::new(&backup_path).exists());
        assert_eq!(
            storage.list_backups().unwrap(),
            vec!["unit-test.db".to_string()]
        );
        assert!(storage.backup_database("../evil.db").is_err());

        storage.reset_database().unwrap();
        assert!(storage.list_clients(true).unwrap().is_empty());
        assert!(storage.list_entries().unwrap().is_empty());

        storage.restore_database("unit-test.db").unwrap();
        assert_eq!(storage.list_clients(true).unwrap().len(), 1);
        assert_eq!(storage.list_entries().unwrap().len(), 1);
        assert_eq!(storage.list_entries().unwrap()[0].notes, "keep");

        fs::remove_dir_all(dir).ok();
    }
}
