package tickbit.screens;

import tauri.Bridge;
import tickbit.App;
import tickbit.data.Api;
import tickbit.model.Models.DataFile;
import tickbit.ui.Action;
import tickbit.ui.Components;
import tickbit.ui.Dom;
import tickbit.ui.Icons;
import tickbit.ui.ScreenView;
using StringTools;

class FilemanagerScreen {

	public static function build(app:App):ScreenView {
		var content = Dom.div("");
		var load:Void->Void = null;

		function showError(err:Dynamic):Void {
			app.toast(app.t("settings.errorPrefix") + Std.string(err));
		}

		function showFile(file:DataFile):Void {
			Api.readDataFile(file.kind, file.name).then(function(text) {
				var pre = Dom.el("pre", "file-preview", text);
				var wrap = Dom.div("");
				wrap.appendChild(pre);
				Components.showDialog(app, file.name, wrap, [
					{ label: app.t("common.close"), onClick: function() {} }
				]);
			}).catchError(showError);
		}

		function openFile(file:DataFile):Void {
			Api.openDataFile(file.kind, file.name).catchError(showError);
		}

		function showInFolder(file:DataFile):Void {
			Api.showDataFileInFolder(file.kind, file.name).catchError(showError);
		}

		function copyPath(file:DataFile):Void {
			js.Syntax.code("(function(p){ if (navigator.clipboard && navigator.clipboard.writeText) { navigator.clipboard.writeText(p); } })({0})", file.path);
			app.toast(app.t("filemanager.copied"));
		}

		function sendFile(file:DataFile):Void {
			Components.menuSheet(app, file.name, [
				{ label: app.t("filemanager.open"), onClick: function() openFile(file) },
				{ label: app.t("filemanager.showInFolder"), onClick: function() showInFolder(file) },
				{ label: app.t("filemanager.copyPath"), onClick: function() copyPath(file) }
			]);
		}

		function renameFile(file:DataFile):Void {
			Components.inputDialog(app, app.t("filemanager.renameTitle"), file.name, function(text) {
				var trimmed = text.trim();
				if (trimmed == "" || trimmed == file.name) {
					return;
				}
				Api.renameDataFile(file.kind, file.name, trimmed).then(function(_) {
					load();
				}).catchError(showError);
			});
		}

		function deleteFile(file:DataFile):Void {
			var message = app.t("filemanager.deleteConfirm").split("{name}").join(file.name);
			Components.confirmDialog(app, app.t("common.delete"), message, app.t("common.delete"), function() {
				Api.deleteDataFile(file.kind, file.name).then(function(_) {
					app.toast(app.t("lists.deleted"));
					load();
				}).catchError(showError);
			});
		}

		function openRowMenu(px:Float, py:Float, file:DataFile):Void {
			var items:Array<tickbit.ui.Components.MenuEntry> = [];
			var lower = file.name.toLowerCase();
			var canShow = file.kind == "export" && (lower.endsWith(".csv") || lower.endsWith(".html") || lower.endsWith(".htm"));
			if (canShow) {
				items.push({ label: app.t("filemanager.show"), onClick: function() showFile(file) });
			}
			items.push({ label: app.t("filemanager.send"), onClick: function() sendFile(file) });
			items.push({ label: app.t("filemanager.rename"), onClick: function() renameFile(file) });
			items.push({ label: app.t("common.delete"), onClick: function() deleteFile(file) });
			Components.contextMenu(app, px, py, items);
		}

		function renderFiles(files:Array<DataFile>):Void {
			Dom.clear(content);
			if (files.length == 0) {
				content.appendChild(Dom.div("empty-list", app.t("filemanager.empty")));
				return;
			}
			for (f in files) {
				var item = f;
				var row = Dom.div("list-row");
				var textWrap = Dom.div("file-row-text");
				textWrap.appendChild(Dom.span(null, item.name));
				var kindLabel = item.kind == "backup" ? app.t("filemanager.backupKind") : app.t("filemanager.exportKind");
				textWrap.appendChild(Dom.span("file-row-sub", kindLabel));
				row.appendChild(textWrap);
				Dom.onLongPress(row, function(px, py) openRowMenu(px, py, item), function() sendFile(item));
				content.appendChild(row);
			}
		}

		load = function():Void {
			Dom.clear(content);
			if (!Bridge.isAvailable()) {
				content.appendChild(Dom.div("empty-list", app.t("main.noBackend")));
				return;
			}
			content.appendChild(Dom.div("empty-list", app.t("lists.loading")));
			Api.listDataFiles().then(function(files) {
				renderFiles(files);
			}).catchError(function(err) {
				showError(err);
				Dom.clear(content);
				content.appendChild(Dom.div("empty-list", app.t("filemanager.empty")));
			});
		};

		var actions:Array<Action> = [];
		load();
		return new ScreenView(app.t("screen.filemanager"), content, actions, true);
	}
}
