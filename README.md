# XA3 TimeLog

XA3 TimeLog is a desktop time-tracking application for Windows, built with **Haxe** (frontend/UI) and **Tauri v2 + Rust** (desktop shell, storage, system integration and background services). It is a desktop recreation of the MPS TimeLog mobile app.

## Features

- **Timer page**: select client / project / activity and start, pause, resume or stop recordings; live duration, start/end time display; manually correct start time, tags and notes.
- **Persistent state**: last selected client, project and activity, settings and an active recording survive application restarts.
- **Shared activities**: activities are global and can be reused/linked across clients and projects.
- **Lists**: clients, projects and activities with add, rename/edit, delete (cascading), archive/reactivate, search and long-press/right-click context menus. Projects support an optional hourly rate.
- **Tags**: create, rename, delete, search, select all / deselect all; selectable while recording and from the entry editor.
- **Log**: entries grouped by day with day totals, pause/net-time row, overlap marking (overlapping time portions highlighted in red, proportional to the entry duration), tags/notes display, footer totals switching between Entries/Duration and Turnover/Net, sort, rounding (5/6/10/15/30 minutes), filter, delete all displayed, add/edit/delete entries, Continue and Adopt actions.
- **Entry editor**: client/project/activity pickers, date and time dialogs, duration editing, hourly rate editing, computed turnover, tags and notes.
- **Filter**: multi-select clients, projects, activities and tags; date range with today/this week/this month/this year shortcuts; applied to Log, Statistics and Export.
- **Statistics**: monthly and annual duration, pauses, net time and turnover, plus monthly averages, with year navigation and filter support.
- **Settings**: background (light/dark/system), button color, language (EN/DE), short-recording behavior, time correction behavior, show flags, formats, export/PDF options, API settings (enable, port, token, LAN, CORS) and database actions (backup, restore, reset).
- **Export / Import**: CSV, HTML and PDF export with selectable columns, sorting, rounding and PDF options; CSV import with required-column validation, creation of missing clients/projects/activities/tags and duplicate skipping.
- **File manager**: browse exports and backups, show CSV/HTML content, open/show in folder/copy path, rename and delete files.
- **WiFi transfer**: local HTTP server to download exports/backups from other devices in the same network, optional password protection, configurable port and share/copy URL.
- **JSON API**: optional local HTTP API (`/api/v1`) with bearer-token auth for reading/writing clients, projects, activities, tags and entries, setting the selection, controlling the timer, querying summaries, downloading exports/backups and streaming state changes via SSE. Includes an OpenAPI document at `/api/v1/openapi.json`.
- **System tray**: Show window, Start/Pause/Stop timer, client/project/activity selection submenus and Quit. Closing the window hides it to the tray.
- **Help**: in-app documentation rendered from `docs/help.md`.

## Technology Stack

- **Haxe 4.3+** compiled to JavaScript (`js-es=6`)
- **Tauri v2** desktop shell (Rust 2021 edition)
- **SQLite** via `rusqlite` (bundled)
- **Tauri tray-icon / menu** features for the system tray
- Standard-library local HTTP server for WiFi transfer

## Project Structure

```text
app/
  build.hxml                  Haxe build configuration
  dist/
    index.html                Frontend host page
    app.js                    Generated Haxe JavaScript output
  docs/
    help.md                   Help documentation (embedded at compile time)
  src/
    tauri/Bridge.hx           Tauri JS API bridge (invoke, events, quit)
    timelog/
      Main.hx, App.hx         Bootstrap, app state, routing, tray sync
      Router.hx, Route.hx     Screen navigation stack
      data/                   Typed API wrappers and default settings
      i18n/                   English/German translations
      model/                  Haxe typedefs
      screens/                All application screens
      ui/                     DOM helpers, components, icons, theme CSS
      util/                   Formatting, log calculations, CSV import
      help/                   Markdown help parser
  src-tauri/
    Cargo.toml
    tauri.conf.json           App metadata, window and bundle config
    capabilities/default.json Tauri permissions
    icons/                    Application icons
    src/
      main.rs, lib.rs         Tauri entry point, setup, window/tray events
      commands.rs             Exposed Tauri commands (AppState)
      logger.rs               Error log writer (errors.log in data dir)
      models.rs               Rust data models
      db.rs                   SQLite storage, migrations, exports, PDF
      timer.rs                Shared timer state machine (UI and API)
      api.rs                  Local JSON HTTP API server
      tray.rs                 System tray icon and menu
      wifi.rs                 Local HTTP file transfer server
```

Source screenshots used for the documentation transcription live in the parent
project folder under `screenshots_documentation/`.

## Prerequisites

- **Haxe** 4.3 or newer with `haxelib`
- Required Haxe libraries:
  ```powershell
  haxelib install xa3.format
  haxelib install xa3.csv
  ```
- **Rust** toolchain (stable, `cargo`, `rustc`)
- **Windows**: MSVC build tools and WebView2 runtime (included with Windows 10/11)
- No Node.js is required.

## Build and Run

Run from the `app` directory unless noted.

1. Build the Haxe frontend:
   ```powershell
   haxe build.hxml
   ```
   This compiles `src/` to `dist/app.js` and embeds `docs/help.md`.

2. Build the Tauri/Rust application:
   ```powershell
   cargo build --manifest-path src-tauri/Cargo.toml
   ```
   Cargo is configured (`.cargo/config.toml`) to place build output in `app/target`.

3. Run the application:
   ```powershell
   .\target\debug\timelog.exe
   ```
   After changing Haxe code, re-run `haxe build.hxml` and then rebuild with Cargo (the frontend assets are embedded into the binary).

For a release build:

```powershell
cargo build --release --manifest-path src-tauri/Cargo.toml
```

## Data Storage

By default, application data is stored in:

```text
%APPDATA%\TimeLog\
  timelog.db        SQLite database
  exports\          Exported CSV/HTML/PDF files
  backups\          Database backup copies
  errors.log        Timestamped error log (backend and frontend errors)
  config.json       Stores a custom data directory if configured
```

The data directory can be changed in **Settings → Database → Data directory**. The setting applies to the database, exports and backups together. When switching to a new directory, existing data is copied there if the target does not already contain a database; `config.json` is kept in the default `%APPDATA%\TimeLog` directory so the chosen location is remembered on startup (environment variables such as `%APPDATA%` are expanded).

The SQLite schema is versioned and migrations run automatically on startup (including the v1-to-v2 shared-activities migration).

## Architecture Notes

- The Haxe frontend is a single-page application rendering DOM directly; `App` owns screen state, routing, settings and tray-state synchronization.
- Communication with Rust uses typed wrappers in `src/timelog/data/Api.hx` over `window.__TAURI__.core.invoke`.
- The Rust side exposes commands for CRUD, storage, backup/restore, export/PDF, file manager and WiFi transfer.
- The timer state machine lives in Rust (`timer.rs`) and is used by both the Tauri commands called from the UI and the optional JSON API (`api.rs`). API mutations emit `api-state-changed` events so the open UI rehydrates itself.
- The system tray menu is built in Rust and emits `tray-action` events to the frontend, which reuses the same timer commands as the UI.
- Window close is intercepted and hides the window to the tray; use the tray menu's **Quit** to exit completely.

## Tests

Run the Rust test suite (storage, migrations, shared activities, export/PDF, file manager, WiFi server, timer logic, JSON API, selection and timer persistence):

```powershell
cargo test --manifest-path src-tauri/Cargo.toml
```

There is currently no automated frontend test suite.

## License

MIT — see [LICENSE](LICENSE).
