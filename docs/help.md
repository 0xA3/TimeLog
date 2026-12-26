# XA3 TimeLog — Help

Transcription of `screenshots_documentation/Screenshot_20261216-*.png`.

## Index

- Short description
- Main page
  - Client / Project / Activity
  - Log
  - Add / Edit
  - Filter
  - Export
  - Statistics
  - Filemanager
  - WLAN transfer
- Settings
- Frequently asked questions - FAQ

---

## Short description

XA3 TimeLog is a program for quick and easy time recording. The recording can be done during an activity or added or changed manually later.

Each time recording entry is assigned to a client, project and activity, as well as the start and end in the form of date and time. The time is recorded per minute. An hourly rate is optional for each project. It is possible to add tags and notes to each entry.

All entries are displayed on the log. The log can be customized by individual filters and other tools. Total sums of all shown entries are displayed in the footer. This is very useful for quick evaluation.

---

## Main page

On the main page the time of the current activity can be recorded with only a few inputs. Manual entries are possible in the log (see log).

### Client / Project / Activity

Opens the corresponding list where an entry can be selected. If there are no entries an entry needs to be created (see client / project / activity). The three buttons are interdependent from each other. First, there must be a client then a project and finally an activity. As soon as all three buttons contain an entry, the time recording can be started. During time recording only the activity can be changed.

### Duration

Displays the elapsed time of a time recording in hours and minutes.

### From

Displays the start time of a time recording.

### To

Displays the current time during an active time recording. After stopping time recording the end time of the last entry is shown.

### Start time

Opens a dialog box where the start time can be changed manually during a time recording. If the start time is set before the current time 24 hours will be deducted.

### Tags

Opens a dialog box where tags can be selected during a time recording. Tags can also be selected or changed afterwards (see edit).

### Pause

Interrupts current time recording and creates a new entry with the activity "Pause" along with the selected client and project. The pause recording can be finished with the buttons Continue or Stop.

### Continue

Continues the time recording with the selected client, project and activity.

### Notes

Opens a dialog box where notes can be added during a time recording. Notes can also be added or changed afterwards (see edit).

### Start

Begins a new time recording with previously selected client, project and activity.

### Stop

Stops the current time recording and creates a new entry in the log (see log).

### Log

Opens the log of all time records (see log).

---

## Menu

### Settings

Opens the settings page where various program settings can be made (see settings).

### File manager

Opens the file manager where files can be sent, renamed and deleted from the import, export and database backups (see file manager).

### WiFi transfer


Opens the WiFi transfer page for easy transfer of files to other devices (see WiFi transfer).

### Info

Opens a dialog box with program information and the version history.

---

## Client / Project / Activity

This page displays the corresponding list where client, projects or activities can be created, selected and edited.

### Context menu

#### Edit

Opens a dialog box to edit the selected entry.

#### Delete

Deletes the selected entry and all associated entries from the log permanently. If a client is deleted all related projects and activities will also be deleted. If a project is deleted all related activities will also be deleted.

#### Archive / Reactivate

Archives or reactivates the selected entry at client or project without deleting. The visibility of the archived entries can be managed in the settings (see settings).

### Menu

#### Add

Opens a dialog box to create a client, a project or an activity.

#### Search

Filters the display of entries.

---

## Tags

This page displays the list where tags can be created, selected and edited.

### Context menu

#### Edit

Opens a dialog box to edit the selected tag.

#### Delete

Deletes the selected tag (also from all existing entries in the log).

### Menu

#### OK

Confirms the selection of tags.

#### Add

Opens a dialog box to create a tag.

#### Search

Filters the display of tags.

#### Select all

Select all entries.

#### Deselect all

Deselect all selections (if set).

---

## Log

This page displays the log of all entries of time recordings. On this page entries can be created, edited and deleted.

The total sums of duration and turnover (if hourly rate is entered) for all entries of one day are displayed in the corresponding date header. If pauses entries exist they are displayed in total along with a second row which shows the net time (duration without pauses).

The total sum of entries, duration and turnover (if hourly rate is entered) are displayed in the footer. If pauses and net time sums exist they are displayed here as well. A small arrow showing to the right appears. Clicking the footer will switch from sum to sum.

A customized log can be created using the tools for sorting, rounding and the filter (see filter).

### Context menu

#### Edit

Opens the editing page where all data of the selected entry can be changed (see edit).

#### Delete

Deletes the selected entry.

#### Filter

Opens the page to filter and transmit data of the selected entry (see filter).

#### Continue

Adopts the data of the selected entry and continues the time recording on the main page. The entry is removed from the log and will be re-entered updated at the end of time recording.

#### Adopt

Adopts client, project and activity of the selected entry for a new time recording on the main page.

### Menu

#### Add

Opens the adding page where manually new entries can be created (see add).

#### Filter

Opens the page to filter where a filter for a customized log view can be defined (see filter). Entries will not be deleted.

#### Statistics

Opens the page of statistics where the monthly and annual totals as well as the monthly average are displayed (see statistics).

#### Sort

Opens a dialog box where the sorting of the log can be set in ascending or descending chronological order.

#### Round

Opens a dialog box where the time rounding can be set for 5, 6, 10, 15 and 30 minutes. Rounding up or down will always be to the nearest value (e.g. the 15-minutes rounding will change 11:07 = 11:00 and 11:08 = 11:15). Internally, the times will not be changed. When editing an entry the original times are displayed.

#### Import

Opens the file browser where a CSV file for importing can be selected. After a successful test the data is entered in the log. If needed new entries for clients, projects and activities will be created. Existing entries will not be imported. Overlapping entries will be imported untested. For a successful import at least the following data columns must be present: "Date from", "Time from", "Time to", "Pause", "Hourly rate", "Client", "Project", "Activity". The columns "Date to", "Duration", "Turnover", "Notes" and "Keywords" are optional. If "Date to" is missing, "Date from" is used (or the following day if the end time is earlier than the start time). "Duration" and "Turnover" are calculated from the dates, times and hourly rate. The columns "Pause" and "Hourly rate" can be without content.

#### Export

Opens the page for export where the export formats CSV, HTML or PDF can be selected. CSV and HTML files can be opened in spreadsheet programs for further processing. When exporting the currently displayed log will be exported when adjusted filtered and / or rounded. If the CSV file is to be imported again all fields must be activated under "Data". The fields "Notes" and "Keywords" are optional (see export).

#### Delete

Permanently deletes all displayed entries in the log. The entries in the lists of clients, projects and activities will remain.

---

## Add / Edit

On this page all data for a new entry can be compiled or the selected entry can be edited.

### Client / Project / Activity

Opens the page with the corresponding list of clients, projects or activities where an entry can be selected.

### From / To

Opens a dialog box for the date or time where the beginning and the end can be changed. The duration is recalculated after a change.

### Duration

Opens a dialog box where the duration can be set. By changing the duration the end will be moved. The beginning remains unchanged.

### Hourly rate

Opens a dialog box where the hourly rate can be changed of the above selected project. All entries will be changed which are related to the same client and the same project.

### Turnover

Displays the calculated turnover of duration and hourly rate (not at pauses).

### Tags

Opens a dialog box where tags can be created, selected and edited.

### Notes

In this input field notes can be added or changed.

### Menu

#### OK

Saves the entry.

---

## Filter

On this page entries in any combination can be compiled by a filter to display the desired entries in the log only.

Using the crosses the selected entries can be reset. The "Reset" button resets the entire filter.

### Client / Project / Activity

Opens the page with the corresponding list where one or more clients, projects or activities can be selected.

### From / To

Opens a dialog box where a date can be set.

### Tags

Opens a dialog box where tags can be selected.

### X (crosses)

Resets the previous entry.

### Menu

#### OK

Applies the filter to the log.

#### Reset

Resets all entries and displays the log without filter.

#### Today

Sets the current date into the buttons "From" and "To".

#### This week

Sets the current week into the buttons "From" and "To".

#### This month

Sets the current month into the buttons "From" and "To".

#### This year

Sets the current year into the buttons "From" and "To".

---

## Export

On this page log entries can be exported. Only the entries that are currently displayed in the log are exported when adjusted, filtered and / or rounded.

### Filename

In this input field a file name for export can be entered.

### Date

Adds the current date as a prefix to the file name.

### Filter Settings

Adds the active filter settings (clients, projects, activities, tags and date range) as a suffix to the file name.

### Preview

Shows the resulting file name including date, filter settings and file extension.

### Data

Opens a dialog box where data columns for the export can be selected.

### Format

Opens a list where the export format can be selected.

### Action

Defines whether the export should be sent directly.

### Menu

#### OK

Starts export.

---

## Statistics

This page displays the monthly and annual totals and (if existing) the pauses, the net time and the turnover as well as the monthly average for the year. If a filter was set, only the corresponding values will be displayed.

### - (Minus) / + (Plus)

Shows previous or next year.

### Menu

#### Filter

Opens the page to filter (see filter).

---

## Filemanager

This page displays a simple file manager. The exported CSV and HTML files and the database backups can be displayed, send, renamed and deleted permanently.

### Context menu

#### Show

(only CSV and HTML files)

Opens a dialog box where the content of the selected file will be displayed.

#### Send

Opens a selection of sending options.

#### Rename

Opens a dialog box to rename the selected file.

#### Delete

Deletes the selected file permanently.

---

## WiFi transfer


On this page WiFi transfer settings can be set. It is used to easily transfer files (exports or backups) to other devices.

The WiFi transfer must be started for transmission. Then other devices (computers, tablets, smartphones) can access the files of the TimeLog app through internet browsers. This is only possible if both devices have access to the same internal network.

### Password (optional)

In this input field a password can be entered to protect the access.

### Port

In this input field a different port can be entered. It must be a 4 or 5 digit natural number.

### URL

This field show the URL that has to be entered into the internet browser from the other device after the WiFi tranfer is activated.

### Share

Opens a selection of sending options to easily share the URL.

### Menu

#### Connect / Disconnect

Enables or disables the WiFi transfer.

#### Reset

Resets all entries to the default settings.

---

## Settings

### General

#### Background

Opens a dialog box where the background color of the user interface can be set (light, dark or system settings).

#### Button color

Opens a dialog box where the color of the buttons can be set (blue / red / gray).

#### Language

Opens a dialog box where the language for the program interface can be set (default, German or English).

#### Recording < 2 min.

Opens a dialog box where the editing of recordings below two minutes can be handled. (ask, enter or ignore).

#### Time correction

Opens a dialog box in which it is possible to decide if / how the ending time should be corrected at a revised start time (ask, adapt or ignore).

### Show

#### Show Archive

Defines whether archived entries are shown in all lists.

#### Show tags

Defines whether tags are shown in the log.

#### Show notes

Defines whether notes are shown in the log.

#### Mark overlaps

Defines whether overlapping entries in the log should be marked. The overlapping time portion of each entry is highlighted in red, proportional to the entry's duration.

### Format

#### Date

Opens a dialog box where the date format for the log view can be set (short or extended format).

#### Date separator

Opens a dialog box where the date separator can be set (dot, hyphen or slash). This affects the short date format only.

#### Duration

Opens a dialog box where the duration format can be set (hours and minutes or hours as decimal).

#### Time

Opens a dialog box where the time format can be set (12 or 24 hours).

#### Decimal separator

Opens a dialog box where the decimal separator can be set (comma or point).

#### First day of week

Opens a dialog box where the first day of the week can be set (all weekdays).

### Export

#### Date

Opens a dialog box where the date format for export can be set (short formats).

#### Sort

Opens a dialog box where the sort for export can be set (ascending or descending).

#### Combine (PDF only)


Defines whether columns with the same content should be grouped together and displayed in the upper part of the PDF file.

#### PDF paper format


Opens a dialog box where the paper size for PDF export can be set (DIN A4 or Letter, portrait or landscape).

#### PDF title


Opens a dialog box where a title for the PDF file can be entered.

### API

#### Enable API

Starts a local HTTP JSON API (default port 8090) for automation and integrations. It listens on localhost only unless "Allow LAN access" is enabled.

#### API port

Port of the local API server. It must be a 4 or 5 digit number (1000-65535).

#### API token

Bearer token required for every API request (Authorization: Bearer token or X-API-Key header). If left empty, a token is generated automatically when the API is enabled.

#### Allow LAN access

Listen on all network interfaces instead of localhost only.

#### Enable CORS

Adds CORS headers so browser-based clients from other origins can call the API.

The API documentation (OpenAPI) is available at `/api/v1/openapi.json`.

### Database

#### Backup

Opens a dialog box where a file name for the backup can be entered. After confirmation the backup copy will be created.

#### Restore

Opens the file browser where a backup can be selected. After confirmation the backup is restored and permanently erases all existing data in the log and in all lists.

#### Reset

Cleans the database and permanently erases all existing data in the log and in all lists.

---

## Frequently Asked Questions - FAQ

### Why does the time recording cannot start?

To start the time recording the buttons client, project and activity must contain entries.

### Why is the log empty although entries exist?

This could be due to the filter. If a filter combination was chosen that applies to no entry the log is empty.

### How can the data be transferred from the Free to the Pro version?

A transfer works as follows:

- start Free version
- open settings (gear in the title bar)
- select "Backup" function
- enter file name and confirm
- start Pro version
- reopen settings
- select "Restore" function
- select the previously created file and confirm

Caution: All existing entries are overwritten by a restore!
