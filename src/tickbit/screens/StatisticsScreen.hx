package tickbit.screens;

import js.html.Element;
import tauri.Bridge;
import timelog.App;
import timelog.data.Api;
import timelog.model.Models.Entry;
import timelog.ui.Action;
import timelog.ui.Components;
import timelog.ui.Dom;
import timelog.ui.ScreenView;
import timelog.util.Format;
import timelog.util.LogCalc;

class StatisticsScreen {

	public static function build(app:App):ScreenView {
		var content = Dom.div("stats-wrap");
		var year = app.statsYear;

		function showError(err:Dynamic):Void {
			app.toast(app.t("settings.errorPrefix") + Std.string(err));
		}

		function renderStats(entries:Array<Entry>):Void {
			Dom.clear(content);

			var filtered = LogCalc.applyFilter(entries, app.logFilter);

			var totalMs = [for (i in 0...12) 0.0];
			var pauseMs = [for (i in 0...12) 0.0];
			var turnoverCents = [for (i in 0...12) 0.0];

			for (e in filtered) {
				var d = new js.lib.Date(e.startMs);
				if (d.getFullYear() != year) {
					continue;
				}
				var m = d.getMonth();
				var dur = LogCalc.durationMs(e, 0);
				totalMs[m] += dur;
				if (e.isPause) {
					pauseMs[m] += dur;
				}
				if (e.hourlyRateCents != null && !e.isPause) {
					turnoverCents[m] += LogCalc.turnoverCents(e, 0);
				}
			}

			var yearTotal:Float = 0;
			var yearPause:Float = 0;
			var yearTurnover:Float = 0;
			var hasPauses = false;
			for (i in 0...12) {
				yearTotal += totalMs[i];
				yearPause += pauseMs[i];
				yearTurnover += turnoverCents[i];
				if (pauseMs[i] > 0) {
					hasPauses = true;
				}
			}
			var yearNet = yearTotal - yearPause;
			if (yearNet < 0) {
				yearNet = 0;
			}

			if (app.hasLogFilter()) {
				content.appendChild(Dom.div("stats-filter-note", app.t("log.filterActive")));
			}

			var table = Dom.el("table", "stats-table" + (hasPauses ? " cols-5" : ""));
			var thead = Dom.el("thead", "");
			var headRow = Dom.el("tr", "");
			headRow.appendChild(Dom.el("th", "", ""));
			headRow.appendChild(Dom.el("th", "", app.t("log.duration")));
			if (hasPauses) {
				headRow.appendChild(Dom.el("th", "", app.t("log.pauses")));
				headRow.appendChild(Dom.el("th", "", app.t("log.net")));
			}
			headRow.appendChild(Dom.el("th", "", app.t("log.turnover")));
			thead.appendChild(headRow);
			table.appendChild(thead);

			var tbody = Dom.el("tbody", "");

			function addRow(label:String, duration:Float, pauses:Float, net:Float, turnover:Float, rowClass:String):Void {
				var tr = Dom.el("tr", rowClass);
				tr.appendChild(Dom.el("td", "month", label));
				tr.appendChild(Dom.el("td", "", Format.duration(duration, app.settings)));
				if (hasPauses) {
					tr.appendChild(Dom.el("td", "", Format.duration(pauses, app.settings)));
					tr.appendChild(Dom.el("td", "", Format.duration(net, app.settings)));
				}
				tr.appendChild(Dom.el("td", "", Format.money(turnover, app.settings)));
				tbody.appendChild(tr);
			}

			for (i in 0...12) {
				var net = totalMs[i] - pauseMs[i];
				if (net < 0) {
					net = 0;
				}
				addRow(app.t("month." + (i + 1)), totalMs[i], pauseMs[i], net, turnoverCents[i], "");
			}

			addRow(app.t("statistics.year"), yearTotal, yearPause, yearNet, yearTurnover, "totals-row");
			addRow(
				app.t("statistics.avgPerMonth"),
				yearTotal / 12.0,
				yearPause / 12.0,
				yearNet / 12.0,
				yearTurnover / 12.0,
				"totals-row avg-row"
			);

			table.appendChild(tbody);
			content.appendChild(table);
		}

		function load():Void {
			Dom.clear(content);
			if (!Bridge.isAvailable()) {
				content.appendChild(Dom.div("placeholder-note", app.t("main.noBackend")));
				return;
			}
			content.appendChild(Dom.div("empty-list", app.t("lists.loading")));
			Api.listEntries().then(function(entries) {
				renderStats(entries);
			}).catchError(function(err) {
				showError(err);
				Dom.clear(content);
				content.appendChild(Dom.div("placeholder-note", app.t("common.noEntries")));
			});
		}

		var footer = Dom.div("stats-footer");
		footer.appendChild(Dom.button("stats-nav", "−", function() {
			app.statsYear = app.statsYear - 1;
			app.render();
		}));
		footer.appendChild(Dom.div("year", Std.string(year)));
		footer.appendChild(Dom.button("stats-nav", "+", function() {
			app.statsYear = app.statsYear + 1;
			app.render();
		}));

		var actions:Array<Action> = [
			{ icon: "filter", title: app.t("log.filter"), onClick: function() app.navigate("filter") },
			{ icon: "help", title: app.t("screen.help"), onClick: function() app.navigate("help", { section: "statistics" }) }
		];

		load();
		return new ScreenView(app.t("screen.statistics"), content, actions, true, footer);
	}
}
