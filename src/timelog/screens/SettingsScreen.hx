package timelog.screens;

import timelog.ui.Action;

import js.Browser;
import timelog.App;
import timelog.model.Models.Settings;
import tauri.Bridge;
import timelog.data.Api;
import timelog.ui.Components;
import timelog.ui.Components.ChoiceOption;
import timelog.ui.Dom;
import timelog.ui.ScreenView;
using StringTools;

class SettingsScreen {

	static function copySettings(s:Settings):Settings {
		return cast Reflect.copy(s);
	}

	static function dateStamp():String {
		var d = new js.lib.Date();
		function pad(n:Int):String return n < 10 ? "0" + n : Std.string(n);
		return "backup-" + d.getFullYear() + pad(d.getMonth() + 1) + pad(d.getDate()) + "-" + pad(d.getHours()) + pad(d.getMinutes()) + pad(d.getSeconds()) + ".db";
	}

	public static function build(app:App):ScreenView {
		var content = Dom.div("screen-pad");
		var firstGroup = true;

		function groupTitle(key:String):Void {
			if (!firstGroup) {
				content.appendChild(Dom.div("settings-divider"));
			}
			firstGroup = false;
			content.appendChild(Dom.div("settings-group-title", app.t(key)));
		}

		function valueRow(labelKey:String, value:String, onClick:Void->Void):Void {
			var row = Dom.div("settings-row");
			row.appendChild(Dom.div("settings-row-label", app.t(labelKey)));
			row.appendChild(Dom.div("settings-row-value", value));
			row.addEventListener("click", function(e) onClick());
			content.appendChild(row);
		}

		function toggleRow(labelKey:String, descKey:String, value:Bool, onChange:Bool->Void):Void {
			var row = Dom.div("settings-row with-toggle");
			var text = Dom.div("");
			text.appendChild(Dom.div("settings-row-label", app.t(labelKey)));
			text.appendChild(Dom.div("settings-row-value", app.t(descKey)));
			row.appendChild(text);
			row.appendChild(Components.switchEl(value, onChange));
			content.appendChild(row);
		}

		function choiceRow(labelKey:String, currentValue:String, options:Array<ChoiceOption>, onSelect:String->Void):Void {
			valueRow(labelKey, app.t("opt." + currentValue), function() {
				Components.choiceDialog(app, app.t(labelKey), options, currentValue, onSelect);
			});
		}

		function opts(values:Array<String>):Array<ChoiceOption> {
			return [for (v in values) { label: app.t("opt." + v), value: v }];
		}

		function setField(field:String, value:Dynamic):Void {
			var next = copySettings(app.settings);
			Reflect.setField(next, field, value);
			app.updateSettings(next);
		}

		groupTitle("settings.general");
		choiceRow("settings.background", app.settings.background, opts(["light", "dark", "system"]), function(v) setField("background", v));
		choiceRow("settings.buttonColor", app.settings.buttonColor, opts(["blue", "red", "gray"]), function(v) setField("buttonColor", v));
		choiceRow("settings.language", app.settings.language, opts(["default", "de", "en"]), function(v) setField("language", v));
		toggleRow("settings.autostart", "settings.autostartDesc", app.settings.autostart, function(v) setField("autostart", v));
		toggleRow("settings.autostartMinimized", "settings.autostartMinimizedDesc", app.settings.autostartMinimized, function(v) setField("autostartMinimized", v));
		choiceRow("settings.recordingBelow2Min", app.settings.recordingBelowTwoMinutes, opts(["ask", "enter", "ignore"]), function(v) setField("recordingBelowTwoMinutes", v));
		choiceRow("settings.timeCorrection", app.settings.timeCorrection, opts(["ask", "adapt", "ignore"]), function(v) setField("timeCorrection", v));

		groupTitle("settings.show");
		toggleRow("settings.showArchive", "settings.showArchiveDesc", app.settings.showArchive, function(v) setField("showArchive", v));
		toggleRow("settings.showTags", "settings.showTagsDesc", app.settings.showTags, function(v) setField("showTags", v));
		toggleRow("settings.showNotes", "settings.showNotesDesc", app.settings.showNotes, function(v) setField("showNotes", v));
		toggleRow("settings.markOverlaps", "settings.markOverlapsDesc", app.settings.markOverlaps, function(v) setField("markOverlaps", v));

		groupTitle("settings.format");
		choiceRow("settings.date", app.settings.dateFormat, opts(["short", "extended"]), function(v) setField("dateFormat", v));
		choiceRow("settings.dateSeparator", app.settings.dateSeparator, opts(["dot", "hyphen", "slash"]), function(v) setField("dateSeparator", v));
		choiceRow("settings.durationFormat", app.settings.durationFormat, opts(["hoursMinutes", "decimalHours"]), function(v) setField("durationFormat", v));
		choiceRow("settings.timeFormat", app.settings.timeFormat, opts(["h12", "h24"]), function(v) setField("timeFormat", v));
		choiceRow("settings.decimalSeparator", app.settings.decimalSeparator, opts(["comma", "point"]), function(v) setField("decimalSeparator", v));
		choiceRow("settings.firstDayOfWeek", app.settings.firstDayOfWeek, opts(["monday", "tuesday", "wednesday", "thursday", "friday", "saturday", "sunday"]), function(v) setField("firstDayOfWeek", v));

		groupTitle("settings.export");
		valueRow("settings.exportDate", app.settings.exportDateFormat, function() {
			var dateOpts:Array<ChoiceOption> = [
				for (v in ["dd.MM.yyyy", "yyyy-MM-dd", "dd/MM/yyyy", "MM/dd/yyyy"]) { label: v, value: v }
			];
			Components.choiceDialog(app, app.t("settings.exportDate"), dateOpts, app.settings.exportDateFormat, function(v) setField("exportDateFormat", v));
		});
		choiceRow("settings.exportSort", app.settings.exportSort, opts(["ascending", "descending"]), function(v) setField("exportSort", v));
		toggleRow("settings.combinePdf", "settings.combinePdfDesc", app.settings.pdfCombine, function(v) setField("pdfCombine", v));
		valueRow("settings.pdfPaperFormat", app.t("opt." + app.settings.pdfPaperSize) + " " + app.t("opt." + app.settings.pdfOrientation), function() {
			var combined = [
				{ label: app.t("opt.a4") + " " + app.t("opt.portrait"), value: "a4|portrait" },
				{ label: app.t("opt.a4") + " " + app.t("opt.landscape"), value: "a4|landscape" },
				{ label: app.t("opt.letter") + " " + app.t("opt.portrait"), value: "letter|portrait" },
				{ label: app.t("opt.letter") + " " + app.t("opt.landscape"), value: "letter|landscape" }
			];
			var current = app.settings.pdfPaperSize + "|" + app.settings.pdfOrientation;
			Components.choiceDialog(app, app.t("settings.pdfPaperFormat"), combined, current, function(v) {
				var parts = v.split("|");
				var next = copySettings(app.settings);
				next.pdfPaperSize = parts[0];
				next.pdfOrientation = parts[1];
				app.updateSettings(next);
			});
		});
		valueRow("settings.pdfTitle", app.settings.pdfTitle, function() {
			Components.inputDialog(app, app.t("settings.pdfTitleDialog"), app.settings.pdfTitle, function(v) setField("pdfTitle", v));
		});

		groupTitle("settings.api");
		toggleRow("settings.apiEnabled", "settings.apiEnabledDesc", app.settings.apiEnabled, function(v) setField("apiEnabled", v));
		valueRow("settings.apiPort", Std.string(app.settings.apiPort), function() {
			Components.inputDialog(app, app.t("settings.apiPort"), Std.string(app.settings.apiPort), function(v) {
				var port = Std.parseInt(v.trim());
				if (port == null || port < 1000 || port > 65535) {
					app.error(app.t("settings.apiPortInvalid"));
					return;
				}
				setField("apiPort", port);
			});
		});
		valueRow("settings.apiToken", app.settings.apiToken == null || app.settings.apiToken == "" ? app.t("settings.apiTokenEmpty") : "********", function() {
			Components.inputDialog(app, app.t("settings.apiToken"), app.settings.apiToken == null ? "" : app.settings.apiToken, function(v) {
				setField("apiToken", v.trim());
			});
		});
		toggleRow("settings.apiLan", "settings.apiLanDesc", app.settings.apiLan, function(v) setField("apiLan", v));
		toggleRow("settings.apiCors", "settings.apiCorsDesc", app.settings.apiCors, function(v) setField("apiCors", v));

		groupTitle("settings.database");

		var dataDirPath = "";
		var dataDirRow = Dom.div("settings-row");
		dataDirRow.appendChild(Dom.div("settings-row-label", app.t("settings.dataDir")));
		var dataDirValue = Dom.div("settings-row-value", "");
		dataDirRow.appendChild(dataDirValue);
		dataDirRow.addEventListener("click", function(e) {
			Components.inputDialog(app, app.t("settings.dataDir"), dataDirPath, function(text) {
				var trimmed = text.trim();
				if (trimmed == "" || trimmed == dataDirPath) {
					return;
				}
				Components.confirmDialog(app, app.t("settings.dataDir"), app.t("settings.dataDirConfirm"), app.t("common.ok"), function() {
					if (!Bridge.isAvailable()) {
						app.error(app.t("settings.tauriUnavailable"));
						return;
					}
					Api.setDataDirectory(trimmed).then(function(newPath) {
						app.reloadFromDatabase();
						app.toast(app.t("settings.dataDirChanged") + newPath);
					}).catchError(function(err) {
						app.error(app.t("settings.errorPrefix") + Std.string(err));
					});
				});
			});
		});
		content.appendChild(dataDirRow);
		if (Bridge.isAvailable()) {
			Api.getDataDirectory().then(function(path) {
				dataDirPath = path;
				dataDirValue.textContent = path;
			}).catchError(function(err) {
				var message = app.t("settings.errorPrefix") + Std.string(err);
				app.logError(message);
				dataDirValue.textContent = message;
			});
		} else {
			var message = app.t("settings.tauriUnavailable");
			app.logError(message);
			dataDirValue.textContent = message;
		}

		valueRow("settings.backup", app.t("settings.backupDesc"), function() {
			Components.inputDialog(app, app.t("settings.backupTitle"), dateStamp(), function(name) {
				if (!Bridge.isAvailable()) {
					app.error(app.t("settings.tauriUnavailable"));
					return;
				}
				Api.backupDatabase(name).then(function(path) {
					app.toast(app.t("settings.backupCreated") + path);
				}).catchError(function(err) {
					app.error(app.t("settings.errorPrefix") + Std.string(err));
				});
			});
		});
		valueRow("settings.restore", app.t("settings.restoreDesc"), function() {
			if (!Bridge.isAvailable()) {
				app.error(app.t("settings.tauriUnavailable"));
				return;
			}
			Api.listBackups().then(function(names) {
				if (names.length == 0) {
					app.error(app.t("settings.noBackups"));
					return;
				}
				var items = [for (i in 0...names.length) { id: i, label: names[i] }];
				Components.pickList(app, app.t("settings.restore"), items, null, function(picked) {
					var name = names[picked.id];
					Components.confirmDialog(app, app.t("settings.restore"), app.t("settings.restoreConfirm"), app.t("common.ok"), function() {
						Api.restoreDatabase(name).then(function(_) {
							app.reloadFromDatabase();
							app.toast(app.t("settings.restored"));
						}).catchError(function(err) {
							app.error(app.t("settings.errorPrefix") + Std.string(err));
						});
					});
				});
			}).catchError(function(err) {
				app.error(app.t("settings.errorPrefix") + Std.string(err));
			});
		});
		valueRow("settings.reset", app.t("settings.resetDesc"), function() {
			Components.confirmDialog(app, app.t("settings.reset"), app.t("settings.resetConfirm"), app.t("common.ok"), function() {
				if (!Bridge.isAvailable()) {
					app.error(app.t("settings.tauriUnavailable"));
					return;
				}
				Api.resetDatabase().then(function(_) {
					app.reloadFromDatabase();
					app.toast(app.t("settings.resetDone"));
				}).catchError(function(err) {
					app.error(app.t("settings.errorPrefix") + Std.string(err));
				});
			});
		});

		var actions:Array<Action> = [
			{ icon: "help", title: app.t("screen.help"), onClick: function() app.navigate("help", { section: "settings" }) }
		];

		return new ScreenView(app.t("screen.settings"), content, actions, true);
	}
}
