package timelog.screens;

import js.Browser;
import js.html.Element;
import js.html.InputElement;
import tauri.Bridge;
import timelog.App;
import timelog.data.Api;
import timelog.model.Models.Entry;
import timelog.ui.Action;
import timelog.ui.Components;
import timelog.ui.Dom;
import timelog.ui.Icons;
import timelog.ui.ScreenView;
import timelog.util.CsvImport;
import timelog.util.Format;
import timelog.util.LogCalc;
using StringTools;

class LogScreen {

	public static function build(app:App):ScreenView {
		var content = Dom.div("");
		var footer = Dom.div("log-footer");
		var entries:Array<Entry> = [];
		var displayed:Array<Entry> = [];
		var footerPage:Int = 0;
		var hasMore:Bool = false;
		var load:Void->Void = null;

		function showError(err:Dynamic):Void {
			app.error(app.t("settings.errorPrefix") + Std.string(err));
		}

		function overlapStart(e:Entry):Float {
			return LogCalc.truncateMinute(LogCalc.effectiveStart(e, app.logRoundMinutes));
		}

		function overlapEnd(e:Entry):Float {
			return LogCalc.truncateMinute(LogCalc.effectiveEnd(e, app.logRoundMinutes));
		}

		function overlapRanges(e:Entry, dayList:Array<Entry>):Array<{ startMs:Float, endMs:Float }> {
			if (!app.settings.markOverlaps) {
				return [];
			}
			var s = overlapStart(e);
			var en = overlapEnd(e);
			if (en <= s) {
				return [];
			}
			var ranges:Array<{ startMs:Float, endMs:Float }> = [];
			for (o in dayList) {
				if (o.id == e.id) {
					continue;
				}
				var os = overlapStart(o);
				var oe = overlapEnd(o);
				var startMs = s > os ? s : os;
				var endMs = en < oe ? en : oe;
				if (startMs < endMs) {
					ranges.push({ startMs: startMs, endMs: endMs });
				}
			}
			ranges.sort(function(a, b) {
				if (a.startMs < b.startMs) {
					return -1;
				}
				if (a.startMs > b.startMs) {
					return 1;
				}
				if (a.endMs < b.endMs) {
					return -1;
				}
				if (a.endMs > b.endMs) {
					return 1;
				}
				return 0;
			});
			var merged:Array<{ startMs:Float, endMs:Float }> = [];
			for (r in ranges) {
				if (merged.length > 0 && r.startMs <= merged[merged.length - 1].endMs) {
					if (r.endMs > merged[merged.length - 1].endMs) {
						merged[merged.length - 1].endMs = r.endMs;
					}
				} else {
					merged.push({ startMs: r.startMs, endMs: r.endMs });
				}
			}
			return merged;
		}

		function overlapBackground(e:Entry, dayList:Array<Entry>):String {
			var ranges = overlapRanges(e, dayList);
			if (ranges.length == 0) {
				return "";
			}
			var s = overlapStart(e);
			var en = overlapEnd(e);
			var d = en - s;
			if (d <= 0) {
				return "";
			}
			function pct(ms:Float):String {
				var v = (ms - s) / d * 100;
				if (v < 0) {
					v = 0;
				}
				if (v > 100) {
					v = 100;
				}
				return Std.string(Math.round(v * 100) / 100) + "%";
			}
			var stops:Array<String> = ["transparent 0%"];
			for (r in ranges) {
				var top = pct(r.startMs);
				var bottom = pct(r.endMs);
				stops.push("transparent " + top);
				stops.push("#d9534f " + top);
				stops.push("#d9534f " + bottom);
				stops.push("transparent " + bottom);
			}
			stops.push("transparent 100%");
			return "linear-gradient(to bottom, " + stops.join(", ") + ")";
		}

		function renderFooter():Void {
			Dom.clear(footer);
			var totalMs:Float = 0;
			var pausesMs:Float = 0;
			var turnoverCents:Float = 0;
			var hasTurnover = false;
			for (e in displayed) {
				var d = LogCalc.durationMs(e, app.logRoundMinutes);
				totalMs += d;
				if (e.isPause) {
					pausesMs += d;
				}
				if (e.hourlyRateCents != null && !e.isPause) {
					hasTurnover = true;
					turnoverCents += LogCalc.turnoverCents(e, app.logRoundMinutes);
				}
			}
			var netMs = totalMs - pausesMs;
			if (netMs < 0) {
				netMs = 0;
			}
			hasMore = hasTurnover || pausesMs > 0;

			if (app.hasLogFilter()) {
				footer.appendChild(Dom.div("log-footer-title", app.t("log.filterActive")));
			}
			if (footerPage == 1 && pausesMs > 0) {
				footer.appendChild(Dom.div("log-footer-title", app.t("log.pauses") + ": " + Format.duration(pausesMs, app.settings)));
			}

			var cols = Dom.div("log-footer-cols");

			function addCell(label:String, value:String):Void {
				var cell = Dom.div("log-footer-cell");
				cell.appendChild(Dom.div("label", label));
				cell.appendChild(Dom.div("value", value));
				cols.appendChild(cell);
			}

			if (footerPage == 0) {
				addCell(app.t("log.entries"), Std.string(displayed.length));
				addCell(app.t("log.duration"), Format.duration(totalMs, app.settings));
			} else {
				addCell(app.t("log.turnover"), Format.money(turnoverCents, app.settings));
				addCell(app.t("log.net"), Format.duration(netMs, app.settings));
			}
			footer.appendChild(cols);

			if (hasMore) {
				var arrow = Dom.span("footer-arrow");
				arrow.appendChild(Icons.node("chevron_right"));
				footer.appendChild(arrow);
			}
		}

		footer.addEventListener("click", function(e) {
			if (hasMore) {
				footerPage = 1 - footerPage;
				renderFooter();
			}
		});

		function confirmDeleteEntry(e:Entry):Void {
			Components.confirmDialog(app, app.t("common.delete"), app.t("log.deleteConfirm"), app.t("common.delete"), function() {
				if (!Bridge.isAvailable()) {
					app.error(app.t("main.noBackend"));
					return;
				}
				Api.deleteEntry(e.id).then(function(_) {
					app.toast(app.t("lists.deleted"));
					load();
				}).catchError(showError);
			});
		}

		function continueEntry(e:Entry):Void {
			if (!Bridge.isAvailable()) {
				app.error(app.t("main.noBackend"));
				return;
			}
			Api.deleteEntry(e.id).then(function(_) {
				app.setSelectionFromEntry(e);
				app.lastEntry = null;
				app.activeTimer = {
					clientId: e.clientId,
					projectId: e.projectId,
					activityId: e.activityId,
					startMs: e.startMs,
					tagIds: [for (t in e.tags) t.id],
					notes: e.notes,
					isPause: e.isPause,
					pausedActivityId: null,
					pausedTagIds: [],
					pausedNotes: ""
				};
				app.saveTimer();
				app.goHome();
			}).catchError(showError);
		}

		function adoptEntry(e:Entry):Void {
			app.setSelectionFromEntry(e);
			app.goHome();
		}

		function filterFromEntry(e:Entry):Void {
			app.logFilter = {
				clientIds: [e.clientId],
				projectIds: [e.projectId],
				activityIds: [e.activityId],
				tagIds: [],
				fromMs: null,
				toMs: null
			};
			app.saveLogFilter();
			app.navigate("filter");
		}

		function openEntryMenu(px:Float, py:Float, e:Entry):Void {
			Components.contextMenu(app, px, py, [
				{ label: app.t("common.edit"), onClick: function() app.editEntry(e) },
				{ label: app.t("common.delete"), onClick: function() confirmDeleteEntry(e) },
				{ label: app.t("log.filter"), onClick: function() filterFromEntry(e) },
				{ label: app.t("log.continue"), onClick: function() continueEntry(e) },
				{ label: app.t("log.adopt"), onClick: function() adoptEntry(e) }
			]);
		}

		function buildEntryRow(e:Entry, dayList:Array<Entry>):Element {
			var startMs = LogCalc.effectiveStart(e, app.logRoundMinutes);
			var endMs = LogCalc.effectiveEnd(e, app.logRoundMinutes);
			var durMs = LogCalc.durationMs(e, app.logRoundMinutes);

			var row = Dom.div("log-entry" + (e.isPause ? " pause" : ""));
			var overlapBg = overlapBackground(e, dayList);
			if (overlapBg.length > 0) {
				row.classList.add("overlap");
				row.style.backgroundImage = overlapBg;
			}

			var top = Dom.div("log-entry-top");
			top.appendChild(Dom.span(null, Format.time(startMs, app.settings) + " - " + Format.time(endMs, app.settings)));
			top.appendChild(Dom.span(null, Format.duration(durMs, app.settings)));
			row.appendChild(top);

			row.appendChild(Dom.div("log-entry-activity", e.activityName));

			var bottom = Dom.div("log-entry-bottom");
			bottom.appendChild(Dom.span(null, e.projectName));
			bottom.appendChild(Dom.span(null, e.clientName));
			row.appendChild(bottom);

			if (app.settings.showTags && e.tags.length > 0) {
				var tagNames = [for (t in e.tags) t.name];
				row.appendChild(Dom.div("log-entry-extra", tagNames.join(", ")));
			}
			if (app.settings.showNotes && e.notes.trim().length > 0) {
				row.appendChild(Dom.div("log-entry-extra", e.notes));
			}

			Dom.onLongPress(row, function(px, py) openEntryMenu(px, py, e), function() app.editEntry(e));
			return row;
		}

		function renderList():Void {
			Dom.clear(content);
			displayed = LogCalc.applyFilter(entries, app.logFilter);

			var sorted = displayed.copy();
			sorted.sort(function(a, b) {
				var sa = LogCalc.effectiveStart(a, app.logRoundMinutes);
				var sb = LogCalc.effectiveStart(b, app.logRoundMinutes);
				if (sa < sb) {
					return app.logSortDescending ? 1 : -1;
				}
				if (sa > sb) {
					return app.logSortDescending ? -1 : 1;
				}
				return app.logSortDescending ? b.id - a.id : a.id - b.id;
			});

			var days:Array<{ key:String, dayMs:Float, list:Array<Entry>, totalMs:Float, pauseMs:Float }> = [];
			for (e in sorted) {
				var startMs = LogCalc.effectiveStart(e, app.logRoundMinutes);
				var key = LogCalc.dayKey(startMs);
				var day:Null<{ key:String, dayMs:Float, list:Array<Entry>, totalMs:Float, pauseMs:Float }> = null;
				for (d in days) {
					if (d.key == key) {
						day = d;
						break;
					}
				}
				if (day == null) {
					day = {
						key: key,
						dayMs: LogCalc.startOfDay(startMs),
						list: [],
						totalMs: 0,
						pauseMs: 0
					};
					days.push(day);
				}
				day.list.push(e);
				var dur = LogCalc.durationMs(e, app.logRoundMinutes);
				day.totalMs += dur;
				if (e.isPause) {
					day.pauseMs += dur;
				}
			}

			if (sorted.length == 0) {
				content.appendChild(Dom.div("empty-list", app.t("common.noEntries")));
			}

			for (day in days) {
				var head = Dom.div("log-day-head");
				var header = Dom.div("log-day-header");
				header.appendChild(Dom.span(null, Format.date(day.dayMs, app.settings)));
				header.appendChild(Dom.span(null, Format.duration(day.totalMs, app.settings)));
				head.appendChild(header);
				if (day.pauseMs > 0) {
					var netMs = day.totalMs - day.pauseMs;
					if (netMs < 0) {
						netMs = 0;
					}
					var netRow = Dom.div("log-day-net");
					netRow.appendChild(Dom.span(null, app.t("log.pauses") + ": " + Format.duration(day.pauseMs, app.settings)));
					netRow.appendChild(Dom.span(null, app.t("log.net") + ": " + Format.duration(netMs, app.settings)));
					head.appendChild(netRow);
				}
				content.appendChild(head);
				for (e in day.list) {
					content.appendChild(buildEntryRow(e, day.list));
				}
			}

			renderFooter();
		}

		load = function():Void {
			Dom.clear(content);
			if (!Bridge.isAvailable()) {
				content.appendChild(Dom.div("empty-list", app.t("main.noBackend")));
				return;
			}
			content.appendChild(Dom.div("empty-list", app.t("lists.loading")));
			Api.listEntries().then(function(list) {
				entries = list;
				renderList();
			}).catchError(function(err) {
				showError(err);
				Dom.clear(content);
				content.appendChild(Dom.div("empty-list", app.t("common.noEntries")));
			});
		};

		function sortDialog():Void {
			Components.choiceDialog(app, app.t("log.sort"), [
				{ label: app.t("opt.ascending"), value: "ascending" },
				{ label: app.t("opt.descending"), value: "descending" }
			], app.logSortDescending ? "descending" : "ascending", function(v) {
				app.logSortDescending = v == "descending";
				app.render();
			});
		}

		function roundDialog():Void {
			var options = [{ label: app.t("log.roundOff"), value: "0" }];
			for (min in [5, 6, 10, 15, 30]) {
				options.push({ label: min + " " + app.t("log.minutes"), value: Std.string(min) });
			}
			Components.choiceDialog(app, app.t("log.round"), options, Std.string(app.logRoundMinutes), function(v) {
				var parsed = Std.parseInt(v);
				app.logRoundMinutes = parsed != null ? parsed : 0;
				app.render();
			});
		}

		function deleteAllDisplayed():Void {
			if (displayed.length == 0) {
				return;
			}
			var count = displayed.length;
			var ids = [for (e in displayed) e.id];
			var message = app.t("log.deleteAllConfirm").split("{n}").join(Std.string(count));
			Components.confirmDialog(app, app.t("log.deleteAll"), message, app.t("common.delete"), function() {
				if (!Bridge.isAvailable()) {
					app.error(app.t("main.noBackend"));
					return;
				}
				Api.deleteEntries(ids).then(function(_) {
					app.toast(app.t("log.deleted"));
					load();
				}).catchError(showError);
			});
		}

		function triggerImport():Void {
			if (!Bridge.isAvailable()) {
				app.error(app.t("main.noBackend"));
				return;
			}
			var input = cast(Dom.el("input", ""), InputElement);
			input.type = "file";
			input.accept = ".csv,text/csv";
			input.style.display = "none";
			Browser.document.body.appendChild(input);
			input.addEventListener("change", function(e) {
				var files = input.files;
				if (files == null || files.length == 0) {
					if (input.parentNode != null) {
						input.parentNode.removeChild(input);
					}
					return;
				}
				var file = files.item(0);
				var reader = new js.html.FileReader();
				reader.onload = function(ev) {
					var text:String = cast reader.result;
					if (input.parentNode != null) {
						input.parentNode.removeChild(input);
					}
					CsvImport.importCsv(app, text, function(imported, skipped) {
						app.toast(app.t("log.imported").split("{imported}").join(Std.string(imported)).split("{skipped}").join(Std.string(skipped)));
						app.updateTrayMenu();
						load();
					}, function(errMsg) {
						app.error(app.t("settings.errorPrefix") + errMsg);
					});
				};
				reader.readAsText(file);
			});
			input.click();
		}

		var actions:Array<Action> = [
			{
				icon: "add",
				title: app.t("log.add"),
				onClick: function() app.startNewEntry(true)
			},
			{
				icon: "more",
				title: app.t("screen.log"),
				onClick: function() {
					Components.topRightMenu(app, [
						{ icon: "filter", label: app.t("log.filter"), onClick: function() app.navigate("filter") },
						{ icon: "statistics", label: app.t("log.statistics"), onClick: function() app.navigate("statistics") },
						{ icon: "sort", label: app.t("log.sort"), onClick: sortDialog },
						{ icon: "round", label: app.t("log.round"), onClick: roundDialog },
						{ icon: "import", label: app.t("log.import"), onClick: triggerImport },
						{ icon: "export", label: app.t("log.export"), onClick: function() app.navigate("export") },
						{ icon: "close", label: app.t("log.deleteAll"), onClick: deleteAllDisplayed },
						{ icon: "help", label: app.t("menu.help"), onClick: function() app.navigate("help") }
					]);
				}
			}
		];

		load();
		return new ScreenView(app.t("screen.log"), content, actions, true, footer);
	}
}
