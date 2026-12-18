package timelog.data;

import js.lib.Promise;
import tauri.Bridge;
import timelog.model.Models.ActiveTimer;
import timelog.model.Models.ApiInfo;
import timelog.model.Models.Activity;
import timelog.model.Models.Client;
import timelog.model.Models.DataFile;
import timelog.model.Models.Entry;
import timelog.model.Models.LogFilter;
import timelog.model.Models.PdfExportRequest;
import timelog.model.Models.Project;
import timelog.model.Models.Selection;
import timelog.model.Models.SelectionMemory;
import timelog.model.Models.Settings;
import timelog.model.Models.Tag;
import timelog.model.Models.TrayState;
import timelog.model.Models.WifiInfo;

typedef ClientInput = {
	var id:Null<Int>;
	var name:String;
}

typedef ProjectInput = {
	var id:Null<Int>;
	var clientId:Int;
	var name:String;
	var hourlyRateCents:Null<Int>;
}

typedef ActivityInput = {
	var id:Null<Int>;
	var projectId:Int;
	var name:String;
}

typedef TagInput = {
	var id:Null<Int>;
	var name:String;
}

typedef EntryInput = {
	var id:Null<Int>;
	var projectId:Int;
	var activityId:Int;
	var startMs:Float;
	var endMs:Float;
	var notes:String;
	var isPause:Bool;
	var tagIds:Array<Int>;
}

typedef TimerStopResult = {
	var saved:Bool;
	var entry:Null<Entry>;
}

/**
 * Typed wrappers around the Tauri commands defined in `src-tauri/src/commands.rs`.
 * All functions require the Tauri runtime (`Bridge.isAvailable()`).
 */
class Api {

	public static function listClients(includeArchived:Bool = false):Promise<Array<Client>> {
		return Bridge.invoke("list_clients", { includeArchived: includeArchived });
	}

	public static function saveClient(input:ClientInput):Promise<Client> {
		return Bridge.invoke("save_client", { input: input });
	}

	public static function deleteClient(id:Int):Promise<Bool> {
		return Bridge.invoke("delete_client", { id: id });
	}

	public static function setClientArchived(id:Int, archived:Bool):Promise<Client> {
		return Bridge.invoke("set_client_archived", { id: id, archived: archived });
	}

	public static function listProjects(clientId:Int, includeArchived:Bool = false):Promise<Array<Project>> {
		return Bridge.invoke("list_projects", { clientId: clientId, includeArchived: includeArchived });
	}

	public static function listAllProjects(includeArchived:Bool = false):Promise<Array<Project>> {
		return Bridge.invoke("list_all_projects", { includeArchived: includeArchived });
	}

	public static function saveProject(input:ProjectInput):Promise<Project> {
		return Bridge.invoke("save_project", { input: input });
	}

	public static function deleteProject(id:Int):Promise<Bool> {
		return Bridge.invoke("delete_project", { id: id });
	}

	public static function setProjectArchived(id:Int, archived:Bool):Promise<Project> {
		return Bridge.invoke("set_project_archived", { id: id, archived: archived });
	}

	public static function listActivities(projectId:Int):Promise<Array<Activity>> {
		return Bridge.invoke("list_activities", { projectId: projectId });
	}

	public static function listAllActivities():Promise<Array<Activity>> {
		return Bridge.invoke("list_all_activities");
	}

	public static function saveActivity(input:ActivityInput):Promise<Activity> {
		return Bridge.invoke("save_activity", { input: input });
	}

	public static function addProjectActivity(projectId:Int, activityId:Int):Promise<Activity> {
		return Bridge.invoke("add_project_activity", { projectId: projectId, activityId: activityId });
	}

	public static function deleteActivity(projectId:Int, activityId:Int):Promise<Dynamic> {
		return Bridge.invoke("delete_activity", { projectId: projectId, activityId: activityId });
	}

	public static function listTags():Promise<Array<Tag>> {
		return Bridge.invoke("list_tags");
	}

	public static function saveTag(input:TagInput):Promise<Tag> {
		return Bridge.invoke("save_tag", { input: input });
	}

	public static function deleteTag(id:Int):Promise<Bool> {
		return Bridge.invoke("delete_tag", { id: id });
	}

	public static function listEntries():Promise<Array<Entry>> {
		return Bridge.invoke("list_entries");
	}

	public static function saveEntry(input:EntryInput):Promise<Entry> {
		return Bridge.invoke("save_entry", { input: input });
	}

	public static function deleteEntry(id:Int):Promise<Bool> {
		return Bridge.invoke("delete_entry", { id: id });
	}

	public static function deleteEntries(ids:Array<Int>):Promise<Int> {
		return Bridge.invoke("delete_entries", { ids: ids });
	}

	public static function getSettings():Promise<Settings> {
		return Bridge.invoke("get_settings");
	}

	public static function saveSettings(settings:Settings):Promise<Settings> {
		return Bridge.invoke("save_settings", { settings: settings });
	}

	public static function getSelection():Promise<Selection> {
		return Bridge.invoke("get_selection");
	}

	public static function saveSelection(selection:Selection):Promise<Selection> {
		return Bridge.invoke("save_selection", { selection: selection });
	}

	public static function getSelectionMemory():Promise<SelectionMemory> {
		return Bridge.invoke("get_selection_memory");
	}

	public static function getLogFilter():Promise<LogFilter> {
		return Bridge.invoke("get_log_filter");
	}

	public static function saveLogFilter(filter:LogFilter):Promise<LogFilter> {
		return Bridge.invoke("save_log_filter", { filter: filter });
	}

	public static function getActiveTimer():Promise<Null<ActiveTimer>> {
		return Bridge.invoke("get_active_timer");
	}

	public static function saveActiveTimer(timer:ActiveTimer):Promise<ActiveTimer> {
		return Bridge.invoke("save_active_timer", { timer: timer });
	}

	public static function clearActiveTimer():Promise<Dynamic> {
		return Bridge.invoke("clear_active_timer");
	}

	public static function timerStart(options:Dynamic):Promise<ActiveTimer> {
		return Bridge.invoke("timer_start", { options: options });
	}

	public static function timerPause():Promise<ActiveTimer> {
		return Bridge.invoke("timer_pause");
	}

	public static function timerContinue():Promise<ActiveTimer> {
		return Bridge.invoke("timer_continue");
	}

	public static function timerPatch(patch:Dynamic):Promise<ActiveTimer> {
		return Bridge.invoke("timer_patch", { patch: patch });
	}

	public static function timerStop(behavior:Null<String>):Promise<TimerStopResult> {
		return Bridge.invoke("timer_stop", { behavior: behavior });
	}

	public static function getApiStatus():Promise<ApiInfo> {
		return Bridge.invoke("get_api_status");
	}

	public static function logError(message:String):Promise<Dynamic> {
		return Bridge.invoke("log_error", { message: message });
	}

	public static function getDataDirectory():Promise<String> {
		return Bridge.invoke("get_data_directory");
	}

	public static function setDataDirectory(path:String):Promise<String> {
		return Bridge.invoke("set_data_directory", { path: path });
	}

	public static function showMainWindow():Promise<Dynamic> {
		return Bridge.invoke("show_main_window");
	}

	public static function updateTrayMenu(tray:TrayState):Promise<Dynamic> {
		return Bridge.invoke("update_tray_menu", { tray: tray });
	}

	public static function startWifiTransfer(port:Int, password:String):Promise<WifiInfo> {
		return Bridge.invoke("start_wifi_transfer", { port: port, password: password });
	}

	public static function stopWifiTransfer():Promise<WifiInfo> {
		return Bridge.invoke("stop_wifi_transfer");
	}

	public static function getWifiStatus():Promise<WifiInfo> {
		return Bridge.invoke("get_wifi_status");
	}

	public static function saveExport(filename:String, content:String):Promise<String> {
		return Bridge.invoke("save_export", { filename: filename, content: content });
	}

	public static function savePdfExport(request:PdfExportRequest):Promise<String> {
		return Bridge.invoke("save_pdf_export", { request: request });
	}

	public static function listDataFiles():Promise<Array<DataFile>> {
		return Bridge.invoke("list_data_files");
	}

	public static function readDataFile(kind:String, name:String):Promise<String> {
		return Bridge.invoke("read_data_file", { kind: kind, name: name });
	}

	public static function renameDataFile(kind:String, oldName:String, newName:String):Promise<Dynamic> {
		return Bridge.invoke("rename_data_file", { kind: kind, oldName: oldName, newName: newName });
	}

	public static function deleteDataFile(kind:String, name:String):Promise<Dynamic> {
		return Bridge.invoke("delete_data_file", { kind: kind, name: name });
	}

	public static function openDataFile(kind:String, name:String):Promise<Dynamic> {
		return Bridge.invoke("open_data_file", { kind: kind, name: name });
	}

	public static function showDataFileInFolder(kind:String, name:String):Promise<Dynamic> {
		return Bridge.invoke("show_data_file_in_folder", { kind: kind, name: name });
	}

	public static function listBackups():Promise<Array<String>> {
		return Bridge.invoke("list_backups");
	}

	public static function backupDatabase(filename:String):Promise<String> {
		return Bridge.invoke("backup_database", { filename: filename });
	}

	public static function restoreDatabase(filename:String):Promise<Bool> {
		return Bridge.invoke("restore_database", { filename: filename });
	}

	public static function resetDatabase():Promise<Bool> {
		return Bridge.invoke("reset_database");
	}
}
