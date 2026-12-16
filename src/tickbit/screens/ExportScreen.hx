package tickbit.screens;

import tauri.Bridge;
import tickbit.App;
import tickbit.data.Api;
import tickbit.model.Models.Entry;
import tickbit.model.Models.PdfExportRequest;
import tickbit.model.Models.Settings;
import tickbit.ui.Action;
import tickbit.ui.Components;
import tickbit.ui.Components.PickItem;
import tickbit.ui.Dom;
import tickbit.ui.Icons;
import tickbit.ui.ScreenView;
import tickbit.util.Format;
import tickbit.util.LogCalc;
using StringTools;

class ExportScreen {

	static var COLUMNS:Array<{ key:String, header:String }> = [
		{ key: "dateFrom", header: "Date from" },
		{ key: "timeFrom", header: "Time from" },
		{ key: "dateTo", header: "Date to" },
		{ key: "timeTo", header: "Time to" },
		{ key: "duration", header: "Duration" },
		{ key: "pause", header: "Pause" },
		{ key: "hourlyRate", header: "Hourly rate" },
		{ key: "turnover", header: "Turnover" },
		{ key: "client", header: "Client" },
		{ key: "project", header: "Project" },
		{ key: "activity", header: "Activity" },
		{ key: "notes", header: "Notes" },
		{ key: "keywords", header: "Keywords" }
	];

	public static function build(app:App):ScreenView {
		var content = Dom.div("screen-pad");

		function showError(err:Dynamic):Void {
			app.toast(app.t("settings.errorPrefix") + Std.string(err));
		}

		function addRow(labelKey:String, value:String, onClick:Void->Void):Void {
			var row = Dom.div("settings-row");
			row.appendChild(Dom.div("settings-row-label", app.t(labelKey)));
			row.appendChild(Dom.div("settings-row-value", value));
			row.addEventListener("click", function(e) onClick());
			content.appendChild(row);
		}

		addRow("export.filename", app.exportFilename, function() {
			Components.inputDialog(app, app.t("export.filename"), app.exportFilename, function(text) {
				var trimmed = text.trim();
				if (trimmed != "") {
					app.exportFilename = trimmed;
					app.render();
				}
			});
		});

		addRow("export.data", app.t("filter.selectedCount").split("{n}").join(Std.string(app.exportColumns.length)), function() {
			var sel = app.exportColumns.copy();
			var body = Dom.div("picker-list");
			var renderRows:Void->Void = null;
			renderRows = function():Void {
				Dom.clear(body);
				for (col in COLUMNS) {
					var key = col.key;
					var isSel = sel.indexOf(key) >= 0;
					var row = Dom.div("picker-item" + (isSel ? " selected" : ""));
					row.appendChild(Dom.span(null, col.header));
					if (isSel) {
						var chk = Dom.span("row-check");
						chk.appendChild(Icons.node("check"));
						row.appendChild(chk);
					}
					row.addEventListener("click", function(e) {
						var idx = sel.indexOf(key);
						if (idx >= 0) {
							sel.splice(idx, 1);
						} else {
							sel.push(key);
						}
						renderRows();
					});
					body.appendChild(row);
				}
			};
			renderRows();
			Components.showDialog(app, app.t("export.selectColumns"), body, [
				{ label: app.t("common.cancel"), onClick: function() {} },
				{
					label: app.t("common.ok"),
					onClick: function() {
						// keep canonical column order
						app.exportColumns = [for (c in COLUMNS) if (sel.indexOf(c.key) >= 0) c.key];
						app.render();
					}
				}
			]);
		});

		addRow("export.format", app.exportFormat.toUpperCase(), function() {
			Components.choiceDialog(app, app.t("export.format"), [
				{ label: "CSV", value: "csv" },
				{ label: "HTML", value: "html" },
				{ label: "PDF", value: "pdf" }
			], app.exportFormat, function(v) {
				app.exportFormat = v;
				app.render();
			});
		});

		addRow("export.action", app.exportAction == "send" ? app.t("export.actionSend") : app.t("export.actionSave"), function() {
			Components.choiceDialog(app, app.t("export.action"), [
				{ label: app.t("export.actionSave"), value: "save" },
				{ label: app.t("export.actionSend"), value: "send" }
			], app.exportAction, function(v) {
				app.exportAction = v;
				app.render();
			});
		});

		function buildRow(e:Entry, cols:Array<{ key:String, header:String }>, settings:Settings):Array<String> {
			var startMs = LogCalc.effectiveStart(e, app.logRoundMinutes);
			var endMs = LogCalc.effectiveEnd(e, app.logRoundMinutes);
			var dur = LogCalc.durationMs(e, app.logRoundMinutes);
			var map:Map<String, String> = [
				"dateFrom" => Format.exportDate(startMs, settings.exportDateFormat),
				"timeFrom" => Format.time24(startMs),
				"dateTo" => Format.exportDate(endMs, settings.exportDateFormat),
				"timeTo" => Format.time24(endMs),
				"duration" => Format.duration(dur, settings),
				"pause" => e.isPause ? "x" : "",
				"hourlyRate" => e.hourlyRateCents != null ? Format.rateInput(e.hourlyRateCents, settings) : "",
				"turnover" => (e.hourlyRateCents != null && !e.isPause) ? Format.moneyPlain(LogCalc.turnoverCents(e, app.logRoundMinutes), settings) : "",
				"client" => e.clientName,
				"project" => e.projectName,
				"activity" => e.activityName,
				"notes" => e.notes,
				"keywords" => [for (t in e.tags) t.name].join(", ")
			];
			return [for (c in cols) {
				var key = c.key;
				map.exists(key) ? map.get(key) : "";
			}];
		}

		function csvEscape(v:String):String {
			if (v.indexOf(",") >= 0 || v.indexOf('"') >= 0 || v.indexOf("\n") >= 0 || v.indexOf("\r") >= 0) {
				return '"' + v.split('"').join('""') + '"';
			}
			return v;
		}

		function buildCsv(headers:Array<String>, rows:Array<Array<String>>):String {
			var lines:Array<String> = [];
			lines.push([for (h in headers) csvEscape(h)].join(","));
			for (row in rows) {
				lines.push([for (cell in row) csvEscape(cell)].join(","));
			}
			return lines.join("\r\n") + "\r\n";
		}

		function htmlEscape(s:String):String {
			return s.split("&").join("&amp;").split("<").join("&lt;").split(">").join("&gt;");
		}

		function buildHtml(title:String, headers:Array<String>, rows:Array<Array<String>>):String {
			var t = title != null && title.trim() != "" ? title.trim() : app.exportFilename;
			var sb = new StringBuf();
			sb.add("<!DOCTYPE html><html><head><meta charset=\"utf-8\"><title>" + htmlEscape(t) + "</title>");
			sb.add("<style>body{font-family:Segoe UI,Arial,sans-serif;margin:24px;}table{border-collapse:collapse;width:100%;}th,td{border:1px solid #999;padding:4px 6px;font-size:13px;text-align:left;}th{background:#2f6690;color:#fff;}tr:nth-child(even) td{background:#f2f2f2;}</style></head><body>");
			sb.add("<h1>" + htmlEscape(t) + "</h1><table><thead><tr>");
			for (h in headers) {
				sb.add("<th>" + htmlEscape(h) + "</th>");
			}
			sb.add("</tr></thead><tbody>");
			for (row in rows) {
				sb.add("<tr>");
				for (cell in row) {
					sb.add("<td>" + htmlEscape(cell) + "</td>");
				}
				sb.add("</tr>");
			}
			sb.add("</tbody></table></body></html>");
			return sb.toString();
		}

		function buildCombineLines(list:Array<Entry>, settings:Settings):Array<String> {
			var groups:Array<{ key:String, label:String, ms:Float }> = [];
			for (e in list) {
				if (e.isPause) {
					continue;
				}
				var key = e.clientId + "|" + e.projectId + "|" + e.activityId;
				var found:Null<{ key:String, label:String, ms:Float }> = null;
				for (g in groups) {
					if (g.key == key) {
						found = g;
						break;
					}
				}
				if (found == null) {
					found = {
						key: key,
						label: e.clientName + " / " + e.projectName + " / " + e.activityName,
						ms: 0
					};
					groups.push(found);
				}
				found.ms += LogCalc.durationMs(e, app.logRoundMinutes);
			}
			return [for (g in groups) if (g.ms > 0) g.label + ": " + Format.duration(g.ms, settings)];
		}

		function finishExport(name:String, path:String):Void {
			app.toast(app.t("export.created") + path);
			if (app.exportAction == "send") {
				Api.openDataFile("export", name).catchError(function(err) {
					app.toast(app.t("settings.errorPrefix") + Std.string(err));
				});
			}
		}

		function performExport():Void {
			if (!Bridge.isAvailable()) {
				app.toast(app.t("main.noBackend"));
				return;
			}
			var rawName = app.exportFilename.trim();
			if (rawName == "") {
				app.toast(app.t("export.noFilename"));
				return;
			}
			var cols = [for (c in COLUMNS) if (app.exportColumns.indexOf(c.key) >= 0) c];
			if (cols.length == 0) {
				app.toast(app.t("export.noColumns"));
				return;
			}
			var format = app.exportFormat;
			var ext = format;
			var name = rawName;
			if (!name.toLowerCase().endsWith("." + ext)) {
				name = name + "." + ext;
			}
			var settings = app.settings;

			Api.listEntries().then(function(all) {
				var list = LogCalc.applyFilter(all, app.logFilter);
				list = list.copy();
				list.sort(function(a, b) {
					var sa = LogCalc.effectiveStart(a, app.logRoundMinutes);
					var sb = LogCalc.effectiveStart(b, app.logRoundMinutes);
					if (sa < sb) {
						return settings.exportSort == "descending" ? 1 : -1;
					}
					if (sa > sb) {
						return settings.exportSort == "descending" ? -1 : 1;
					}
					return settings.exportSort == "descending" ? b.id - a.id : a.id - b.id;
				});
				var headers = [for (c in cols) c.header];
				var rows:Array<Array<String>> = [];
				for (e in list) {
					rows.push(buildRow(e, cols, settings));
				}
				if (format == "pdf") {
					var combineLines = settings.pdfCombine ? buildCombineLines(list, settings) : [];
					var request:PdfExportRequest = {
						filename: name,
						title: settings.pdfTitle,
						headers: headers,
						rows: rows,
						paperSize: settings.pdfPaperSize,
						orientation: settings.pdfOrientation,
						combineLines: combineLines
					};
					Api.savePdfExport(request).then(function(path) {
						finishExport(name, path);
					}).catchError(showError);
				} else {
					var content = format == "html" ? buildHtml(settings.pdfTitle, headers, rows) : buildCsv(headers, rows);
					Api.saveExport(name, content).then(function(path) {
						finishExport(name, path);
					}).catchError(showError);
				}
			}).catchError(showError);
		}

		var actions:Array<Action> = [
			{ icon: "check", title: app.t("common.ok"), onClick: performExport },
			{ icon: "help", title: app.t("screen.help"), onClick: function() app.navigate("help", { section: "export" }) }
		];

		return new ScreenView(app.t("screen.export"), content, actions, true);
	}
}
