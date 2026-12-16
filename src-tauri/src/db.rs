use crate::models::*;
use rusqlite::{params, Connection, OptionalExtension};
use std::fs;
use std::path::{Path, PathBuf};
use std::time::{Duration, SystemTime, UNIX_EPOCH};

const SCHEMA_VERSION: i64 = 1;
const SETTINGS_KEY: &str = "settings";
const ACTIVE_TIMER_KEY: &str = "active_timer";

pub struct Storage {
    conn: Connection,
    data_dir: PathBuf,
}

fn now_ms() -> i64 {
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|d| d.as_millis() as i64)
        .unwrap_or(0)
}

fn map_row_bool(v: i64) -> bool {
    v != 0
}

impl Storage {
    pub fn open(path: &Path) -> Result<Self, String> {
        if let Some(parent) = path.parent() {
            if !parent.as_os_str().is_empty() {
                fs::create_dir_all(parent).map_err(|e| e.to_string())?;
            }
        }
        let conn = Connection::open(path).map_err(|e| e.to_string())?;
        let data_dir = path
            .parent()
            .map(|p| p.to_path_buf())
            .unwrap_or_else(|| PathBuf::from("."));
        let storage = Self { conn, data_dir };
        storage.init()?;
        Ok(storage)
    }

    #[cfg(test)]
    pub fn open_in_memory(data_dir: &Path) -> Result<Self, String> {
        let conn = Connection::open_in_memory().map_err(|e| e.to_string())?;
        let storage = Self {
            conn,
            data_dir: data_dir.to_path_buf(),
        };
        storage.init()?;
        Ok(storage)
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
        if version < SCHEMA_VERSION {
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
                        project_id INTEGER NOT NULL REFERENCES projects(id) ON DELETE CASCADE,
                        name TEXT NOT NULL,
                        created_at INTEGER NOT NULL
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
                    CREATE INDEX IF NOT EXISTS idx_activities_project ON activities(project_id);
                    CREATE INDEX IF NOT EXISTS idx_entries_project ON entries(project_id);
                    CREATE INDEX IF NOT EXISTS idx_entries_start ON entries(start_ms);
                    CREATE INDEX IF NOT EXISTS idx_entry_tags_tag ON entry_tags(tag_id);",
                )
                .map_err(|e| e.to_string())?;
            self.conn
                .pragma_update(None, "user_version", SCHEMA_VERSION)
                .map_err(|e| e.to_string())?;
        }
        Ok(())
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

    fn get_client(&self, id: i64) -> Result<Client, String> {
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

    pub fn save_client(&self, input: ClientInput) -> Result<Client, String> {
        let name = Self::validate_name(&input.name, "Client")?;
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

    fn get_project(&self, id: i64) -> Result<Project, String> {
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

    pub fn list_activities(&self, project_id: i64) -> Result<Vec<Activity>, String> {
        let mut stmt = self
            .conn
            .prepare(
                "SELECT id, project_id, name, created_at
                 FROM activities
                 WHERE project_id = ?1
                 ORDER BY name COLLATE NOCASE, id",
            )
            .map_err(|e| e.to_string())?;
        let rows = stmt
            .query_map(params![project_id], |row| {
                Ok(Activity {
                    id: row.get(0)?,
                    project_id: row.get(1)?,
                    name: row.get(2)?,
                    created_at: row.get(3)?,
                })
            })
            .map_err(|e| e.to_string())?;
        rows.collect::<Result<Vec<_>, _>>().map_err(|e| e.to_string())
    }

    fn get_activity(&self, id: i64) -> Result<Activity, String> {
        self.conn
            .query_row(
                "SELECT id, project_id, name, created_at FROM activities WHERE id = ?1",
                params![id],
                |row| {
                    Ok(Activity {
                        id: row.get(0)?,
                        project_id: row.get(1)?,
                        name: row.get(2)?,
                        created_at: row.get(3)?,
                    })
                },
            )
            .optional()
            .map_err(|e| e.to_string())?
            .ok_or_else(|| format!("Activity {id} not found"))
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
                        "UPDATE activities SET project_id = ?1, name = ?2 WHERE id = ?3",
                        params![input.project_id, name, id],
                    )
                    .map_err(|e| e.to_string())?;
                if changed == 0 {
                    return Err(format!("Activity {id} not found"));
                }
                self.get_activity(id)
            }
            None => {
                self.conn
                    .execute(
                        "INSERT INTO activities (project_id, name, created_at) VALUES (?1, ?2, ?3)",
                        params![input.project_id, name, now_ms()],
                    )
                    .map_err(|e| e.to_string())?;
                self.get_activity(self.conn.last_insert_rowid())
            }
        }
    }

    pub fn delete_activity(&self, id: i64) -> Result<(), String> {
        let changed = self
            .conn
            .execute("DELETE FROM activities WHERE id = ?1", params![id])
            .map_err(|e| e.to_string())?;
        if changed == 0 {
            return Err(format!("Activity {id} not found"));
        }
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

    fn get_tag(&self, id: i64) -> Result<Tag, String> {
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

    fn validate_entry_refs(&self, project_id: i64, activity_id: i64) -> Result<(), String> {
        if !self.project_exists(project_id)? {
            return Err(format!("Project {project_id} not found"));
        }
        let activity_project: Option<i64> = self
            .conn
            .query_row(
                "SELECT project_id FROM activities WHERE id = ?1",
                params![activity_id],
                |row| row.get(0),
            )
            .optional()
            .map_err(|e| e.to_string())?;
        match activity_project {
            None => Err(format!("Activity {activity_id} not found")),
            Some(pid) if pid != project_id => Err(format!(
                "Activity {activity_id} does not belong to project {project_id}"
            )),
            Some(_) => Ok(()),
        }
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
                 DELETE FROM activities;
                 DELETE FROM projects;
                 DELETE FROM clients;
                 DELETE FROM tags;
                 DELETE FROM sqlite_sequence
                    WHERE name IN ('clients', 'projects', 'activities', 'entries', 'tags');
                 COMMIT;",
            )
            .map_err(|e| e.to_string())
    }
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
                name: "TimeLog".to_string(),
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
        assert_eq!(activity.project_id, project.id);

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
        assert_eq!(entry.project_name, "TimeLog");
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
