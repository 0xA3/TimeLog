use serde::{Deserialize, Serialize};
use std::collections::HashMap;

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
#[serde(rename_all = "camelCase")]
pub struct Client {
    pub id: i64,
    pub name: String,
    pub archived: bool,
    pub created_at: i64,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ClientInput {
    pub id: Option<i64>,
    pub name: String,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
#[serde(rename_all = "camelCase")]
pub struct Project {
    pub id: i64,
    pub client_id: i64,
    pub name: String,
    pub hourly_rate_cents: Option<i64>,
    pub archived: bool,
    pub created_at: i64,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ProjectInput {
    pub id: Option<i64>,
    pub client_id: i64,
    pub name: String,
    pub hourly_rate_cents: Option<i64>,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
#[serde(rename_all = "camelCase")]
pub struct Activity {
    pub id: i64,
    pub name: String,
    pub created_at: i64,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ActivityInput {
    pub id: Option<i64>,
    pub project_id: i64,
    pub name: String,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
#[serde(rename_all = "camelCase")]
pub struct Tag {
    pub id: i64,
    pub name: String,
    pub created_at: i64,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct TagInput {
    pub id: Option<i64>,
    pub name: String,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
#[serde(rename_all = "camelCase")]
pub struct Entry {
    pub id: i64,
    pub client_id: i64,
    pub client_name: String,
    pub project_id: i64,
    pub project_name: String,
    pub activity_id: i64,
    pub activity_name: String,
    pub start_ms: i64,
    pub end_ms: i64,
    pub notes: String,
    pub is_pause: bool,
    pub hourly_rate_cents: Option<i64>,
    pub tags: Vec<Tag>,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
#[serde(rename_all = "camelCase")]
pub struct TrayClient {
    pub id: i64,
    pub name: String,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
#[serde(rename_all = "camelCase")]
pub struct TrayProject {
    pub id: i64,
    pub name: String,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
#[serde(rename_all = "camelCase")]
pub struct TrayActivity {
    pub id: i64,
    pub name: String,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
#[serde(rename_all = "camelCase", default)]
pub struct TrayState {
    pub client_id: Option<i64>,
    pub client_name: Option<String>,
    pub clients: Vec<TrayClient>,
    pub projects: Vec<TrayProject>,
    pub project_id: Option<i64>,
    pub project_name: Option<String>,
    pub activities: Vec<TrayActivity>,
    pub current_activity_id: Option<i64>,
    pub current_activity_name: Option<String>,
    pub timer_status: String,
    pub language: Option<String>,
}

impl Default for TrayState {
    fn default() -> Self {
        Self {
            client_id: None,
            client_name: None,
            clients: Vec::new(),
            projects: Vec::new(),
            project_id: None,
            project_name: None,
            activities: Vec::new(),
            current_activity_id: None,
            current_activity_name: None,
            timer_status: "idle".to_string(),
            language: None,
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct WifiInfo {
    pub running: bool,
    pub port: u16,
    pub url: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ApiInfo {
    pub running: bool,
    pub port: u16,
    pub url: String,
    pub lan: bool,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct DataFile {
    pub name: String,
    pub kind: String,
    pub size: u64,
    pub modified_ms: i64,
    pub path: String,
}

#[derive(Debug, Clone, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct PdfExportRequest {
    pub filename: String,
    #[serde(default)]
    pub title: String,
    pub headers: Vec<String>,
    pub rows: Vec<Vec<String>>,
    #[serde(default)]
    pub paper_size: String,
    #[serde(default)]
    pub orientation: String,
    #[serde(default)]
    pub combine_lines: Vec<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Default)]
#[serde(rename_all = "camelCase", default)]
pub struct Selection {
    pub client_id: Option<i64>,
    pub project_id: Option<i64>,
    pub activity_id: Option<i64>,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Default)]
#[serde(rename_all = "camelCase", default)]
pub struct SelectionMemory {
    pub projects: HashMap<i64, i64>,
    pub activities: HashMap<i64, i64>,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Default)]
#[serde(rename_all = "camelCase", default)]
pub struct LogFilter {
    pub client_ids: Vec<i64>,
    pub project_ids: Vec<i64>,
    pub activity_ids: Vec<i64>,
    pub tag_ids: Vec<i64>,
    pub from_ms: Option<i64>,
    pub to_ms: Option<i64>,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
#[serde(rename_all = "camelCase")]
pub struct ActiveTimer {
    pub client_id: i64,
    pub project_id: i64,
    pub activity_id: i64,
    pub start_ms: i64,
    #[serde(default)]
    pub tag_ids: Vec<i64>,
    #[serde(default)]
    pub notes: String,
    #[serde(default)]
    pub is_pause: bool,
    #[serde(default)]
    pub paused_activity_id: Option<i64>,
    #[serde(default)]
    pub paused_tag_ids: Vec<i64>,
    #[serde(default)]
    pub paused_notes: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct EntryInput {
    pub id: Option<i64>,
    pub project_id: i64,
    pub activity_id: i64,
    pub start_ms: i64,
    pub end_ms: i64,
    #[serde(default)]
    pub notes: String,
    #[serde(default)]
    pub is_pause: bool,
    #[serde(default)]
    pub tag_ids: Vec<i64>,
}

#[derive(Debug, Clone, Copy, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "camelCase")]
pub enum Background {
    Light,
    Dark,
    System,
}

#[derive(Debug, Clone, Copy, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "camelCase")]
pub enum ButtonColor {
    Blue,
    Red,
    Gray,
}

#[derive(Debug, Clone, Copy, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "camelCase")]
pub enum Language {
    Default,
    De,
    En,
}

#[derive(Debug, Clone, Copy, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "camelCase")]
pub enum RecordingBehavior {
    Ask,
    Enter,
    Ignore,
}

#[derive(Debug, Clone, Copy, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "camelCase")]
pub enum TimeCorrection {
    Ask,
    Adapt,
    Ignore,
}

#[derive(Debug, Clone, Copy, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "camelCase")]
pub enum DateFormat {
    Short,
    Extended,
}

#[derive(Debug, Clone, Copy, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "camelCase")]
pub enum DateSeparator {
    Dot,
    Hyphen,
    Slash,
}

#[derive(Debug, Clone, Copy, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "camelCase")]
pub enum DurationFormat {
    HoursMinutes,
    DecimalHours,
}

#[derive(Debug, Clone, Copy, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "camelCase")]
pub enum TimeFormat {
    H12,
    H24,
}

#[derive(Debug, Clone, Copy, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "camelCase")]
pub enum DecimalSeparator {
    Comma,
    Point,
}

#[derive(Debug, Clone, Copy, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "camelCase")]
pub enum Weekday {
    Monday,
    Tuesday,
    Wednesday,
    Thursday,
    Friday,
    Saturday,
    Sunday,
}

#[derive(Debug, Clone, Copy, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "camelCase")]
pub enum ExportSort {
    Ascending,
    Descending,
}

#[derive(Debug, Clone, Copy, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "camelCase")]
pub enum PdfPaperSize {
    A4,
    Letter,
}

#[derive(Debug, Clone, Copy, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "camelCase")]
pub enum PdfOrientation {
    Portrait,
    Landscape,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
#[serde(default, rename_all = "camelCase")]
pub struct Settings {
    pub background: Background,
    pub button_color: ButtonColor,
    pub language: Language,
    pub autostart: bool,
    pub autostart_minimized: bool,
    pub recording_below_two_minutes: RecordingBehavior,
    pub time_correction: TimeCorrection,
    pub show_archive: bool,
    pub show_tags: bool,
    pub show_notes: bool,
    pub mark_overlaps: bool,
    pub date_format: DateFormat,
    pub date_separator: DateSeparator,
    pub duration_format: DurationFormat,
    pub time_format: TimeFormat,
    pub decimal_separator: DecimalSeparator,
    pub first_day_of_week: Weekday,
    pub export_date_format: String,
    pub export_sort: ExportSort,
    pub pdf_combine: bool,
    pub pdf_paper_size: PdfPaperSize,
    pub pdf_orientation: PdfOrientation,
    pub pdf_title: String,
    pub wifi_port: u16,
    pub wifi_password: String,
    pub api_enabled: bool,
    pub api_port: u16,
    pub api_token: String,
    pub api_lan: bool,
    pub api_cors: bool,
}

impl Default for Settings {
    fn default() -> Self {
        Self {
            background: Background::Light,
            button_color: ButtonColor::Blue,
            language: Language::Default,
            autostart: false,
            autostart_minimized: false,
            recording_below_two_minutes: RecordingBehavior::Ask,
            time_correction: TimeCorrection::Ask,
            show_archive: false,
            show_tags: true,
            show_notes: true,
            mark_overlaps: true,
            date_format: DateFormat::Short,
            date_separator: DateSeparator::Dot,
            duration_format: DurationFormat::HoursMinutes,
            time_format: TimeFormat::H24,
            decimal_separator: DecimalSeparator::Point,
            first_day_of_week: Weekday::Monday,
            export_date_format: "dd.MM.yyyy".to_string(),
            export_sort: ExportSort::Ascending,
            pdf_combine: false,
            pdf_paper_size: PdfPaperSize::A4,
            pdf_orientation: PdfOrientation::Portrait,
            pdf_title: String::new(),
            wifi_port: 8080,
            wifi_password: String::new(),
            api_enabled: false,
            api_port: 8090,
            api_token: String::new(),
            api_lan: false,
            api_cors: false,
        }
    }
}
