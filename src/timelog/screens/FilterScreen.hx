package timelog.screens;

import js.html.InputElement;
import tauri.Bridge;
import timelog.App;
import timelog.data.Api;
import timelog.ui.Action;
import timelog.ui.Components;
import timelog.ui.Components.PickItem;
import timelog.ui.Dom;
import timelog.ui.Icons;
import timelog.ui.ScreenView;
import timelog.util.Format;
import timelog.util.LogCalc;
using StringTools;

class FilterScreen {

	public static function build(app:App):ScreenView {
		var content = Dom.div("screen-pad");

		function showError(err:Dynamic):Void {
			app.error(app.t("settings.errorPrefix") + Std.string(err));
		}

		function selectedLabel(ids:Array<Int>):String {
			if (ids.length == 0) {
				return "";
			}
			return app.t("filter.selectedCount").split("{n}").join(Std.string(ids.length));
		}

		function pickMulti(title:String, items:Array<PickItem>, selectedIds:Array<Int>, onDone:Array<Int>->Void):Void {
			var sel = selectedIds.copy();
			var body = Dom.div("picker-list");
			var renderRows:Void->Void = null;
			renderRows = function():Void {
				Dom.clear(body);
				if (items.length == 0) {
					body.appendChild(Dom.div("empty-list", app.t("common.noEntries")));
				}
				for (it in items) {
					var item = it;
					var isSel = sel.indexOf(item.id) >= 0;
					var row = Dom.div("picker-item" + (isSel ? " selected" : ""));
					row.appendChild(Dom.span(null, item.label));
					if (isSel) {
						var chk = Dom.span("row-check");
						chk.appendChild(Icons.node("check"));
						row.appendChild(chk);
					}
					row.addEventListener("click", function(e) {
						var idx = sel.indexOf(item.id);
						if (idx >= 0) {
							sel.splice(idx, 1);
						} else {
							sel.push(item.id);
						}
						renderRows();
					});
					body.appendChild(row);
				}
			};
			renderRows();
			Components.showDialog(app, title, body, [
				{ label: app.t("common.cancel"), onClick: function() {} },
				{
					label: app.t("common.ok"),
					onClick: function() {
						onDone(sel.copy());
					}
				}
			]);
		}

		function chooseClients():Void {
			if (!Bridge.isAvailable()) {
				app.error(app.t("main.noBackend"));
				return;
			}
			Api.listClients(true).then(function(clients) {
				var items = [for (c in clients) { id: c.id, label: c.name }];
				pickMulti(app.t("filter.selectClients"), items, app.logFilter.clientIds, function(ids) {
					app.logFilter.clientIds = ids;
					app.saveLogFilter();
					app.render();
				});
			}).catchError(showError);
		}

		function chooseProjects():Void {
			if (!Bridge.isAvailable()) {
				app.error(app.t("main.noBackend"));
				return;
			}
			Api.listAllProjects(true).then(function(projects) {
				var items = [for (p in projects) { id: p.id, label: p.name }];
				pickMulti(app.t("filter.selectProjects"), items, app.logFilter.projectIds, function(ids) {
					app.logFilter.projectIds = ids;
					app.saveLogFilter();
					app.render();
				});
			}).catchError(showError);
		}

		function chooseActivities():Void {
			if (!Bridge.isAvailable()) {
				app.error(app.t("main.noBackend"));
				return;
			}
			Api.listAllActivities().then(function(activities) {
				var items = [for (a in activities) { id: a.id, label: a.name }];
				pickMulti(app.t("filter.selectActivities"), items, app.logFilter.activityIds, function(ids) {
					app.logFilter.activityIds = ids;
					app.saveLogFilter();
					app.render();
				});
			}).catchError(showError);
		}

		function chooseTags():Void {
			if (!Bridge.isAvailable()) {
				app.error(app.t("main.noBackend"));
				return;
			}
			Api.listTags().then(function(tags) {
				var items = [for (t in tags) { id: t.id, label: t.name }];
				pickMulti(app.t("filter.selectTags"), items, app.logFilter.tagIds, function(ids) {
					app.logFilter.tagIds = ids;
					app.saveLogFilter();
					app.render();
				});
			}).catchError(showError);
		}

		function openDatePicker(title:String, isFrom:Bool):Void {
			var now = Format.nowMs();
			var current:Null<Float> = isFrom ? app.logFilter.fromMs : app.logFilter.toMs;
			var input = cast(Dom.el("input", "text-input"), InputElement);
			input.type = "date";
			input.value = Format.dateInputValue(current != null ? current : now);
			var wrap = Dom.div("");
			wrap.appendChild(input);
			Components.showDialog(app, title, wrap, [
				{ label: app.t("common.cancel"), onClick: function() {} },
				{
					label: app.t("common.ok"),
					onClick: function() {
						var parsed = Format.parseDateInput(input.value, current != null ? current : now);
						if (parsed == null) {
							return;
						}
						if (isFrom) {
							app.logFilter.fromMs = LogCalc.startOfDay(parsed);
						} else {
							app.logFilter.toMs = LogCalc.endOfDay(parsed);
						}
						app.saveLogFilter();
						app.render();
					}
				}
			]);
			input.focus();
		}

		function addIconRow(labelKey:String, icon:String, valueText:String, onClick:Void->Void, onClear:Void->Void):Void {
			content.appendChild(Dom.div("field-label", app.t(labelKey)));
			var row = Dom.div("filter-row");
			var box = Dom.div("entry-box with-icon");
			box.appendChild(Icons.node(icon));
			if (valueText != "") {
				box.appendChild(Dom.span(null, valueText));
			}
			box.addEventListener("click", function(e) onClick());
			row.appendChild(box);
			var clear = Dom.button("filter-clear", null, function() onClear());
			clear.title = app.t("common.reset");
			clear.appendChild(Icons.node("close"));
			row.appendChild(clear);
			content.appendChild(row);
		}

		function addDateRow(labelKey:String, isFrom:Bool):Void {
			content.appendChild(Dom.div("field-label", app.t(labelKey)));
			var row = Dom.div("filter-row");
			var value:Null<Float> = isFrom ? app.logFilter.fromMs : app.logFilter.toMs;
			var box = Dom.div("entry-box", value != null ? Format.date(value, app.settings) : "--.--.----");
			box.addEventListener("click", function(e) openDatePicker(app.t(labelKey), isFrom));
			row.appendChild(box);
			var clear = Dom.button("filter-clear", null, function() {
				if (isFrom) app.logFilter.fromMs = null; else app.logFilter.toMs = null;
				app.saveLogFilter();
				app.render();
			});
			clear.title = app.t("common.reset");
			clear.appendChild(Icons.node("close"));
			row.appendChild(clear);
			content.appendChild(row);
		}

		addIconRow("main.client", "person", selectedLabel(app.logFilter.clientIds), chooseClients,
			function() { app.logFilter.clientIds = []; app.saveLogFilter(); app.render(); });
		addIconRow("main.project", "folder", selectedLabel(app.logFilter.projectIds), chooseProjects,
			function() { app.logFilter.projectIds = []; app.saveLogFilter(); app.render(); });
		addIconRow("main.activity", "edit", selectedLabel(app.logFilter.activityIds), chooseActivities,
			function() { app.logFilter.activityIds = []; app.saveLogFilter(); app.render(); });
		addDateRow("main.from", true);
		addDateRow("main.to", false);
		addIconRow("main.tags", "check", selectedLabel(app.logFilter.tagIds), chooseTags,
			function() { app.logFilter.tagIds = []; app.saveLogFilter(); app.render(); });

		function setRange(fromMs:Float, toMs:Float):Void {
			app.logFilter.fromMs = fromMs;
			app.logFilter.toMs = toMs;
			app.saveLogFilter();
			app.render();
		}

		function setToday():Void {
			var now = Format.nowMs();
			setRange(LogCalc.startOfDay(now), LogCalc.endOfDay(now));
		}

		function firstDayJsIndex():Int {
			return switch (app.settings.firstDayOfWeek) {
				case "tuesday": 2;
				case "wednesday": 3;
				case "thursday": 4;
				case "friday": 5;
				case "saturday": 6;
				case "sunday": 0;
				default: 1;
			};
		}

		function setThisWeek():Void {
			var now = new js.lib.Date();
			var todayJs = now.getDay();
			var diff = (todayJs - firstDayJsIndex() + 7) % 7;
			var startDate = new js.lib.Date(now.getFullYear(), now.getMonth(), now.getDate() - diff);
			var endDate = new js.lib.Date(now.getFullYear(), now.getMonth(), now.getDate() - diff + 6);
			setRange(LogCalc.startOfDay(startDate.getTime()), LogCalc.endOfDay(endDate.getTime()));
		}

		function setThisMonth():Void {
			var now = new js.lib.Date();
			var startDate = new js.lib.Date(now.getFullYear(), now.getMonth(), 1);
			var endDate = new js.lib.Date(now.getFullYear(), now.getMonth() + 1, 0);
			setRange(LogCalc.startOfDay(startDate.getTime()), LogCalc.endOfDay(endDate.getTime()));
		}

		function setThisYear():Void {
			var now = new js.lib.Date();
			var startDate = new js.lib.Date(now.getFullYear(), 0, 1);
			var endDate = new js.lib.Date(now.getFullYear(), 11, 31);
			setRange(LogCalc.startOfDay(startDate.getTime()), LogCalc.endOfDay(endDate.getTime()));
		}

		function applyAndBack():Void {
			app.back();
		}

		function resetFilter():Void {
			app.clearLogFilter();
			app.saveLogFilter();
			app.back();
		}

		var actions:Array<Action> = [
			{ icon: "check", title: app.t("filter.ok"), onClick: applyAndBack },
			{
				icon: "more",
				title: app.t("screen.filter"),
				onClick: function() {
					Components.topRightMenu(app, [
						{ icon: "close", label: app.t("filter.reset"), onClick: resetFilter },
						{ icon: "calendar_today", label: app.t("filter.today"), onClick: setToday },
						{ icon: "calendar_week", label: app.t("filter.thisWeek"), onClick: setThisWeek },
						{ icon: "calendar_month", label: app.t("filter.thisMonth"), onClick: setThisMonth },
						{ icon: "calendar_year", label: app.t("filter.thisYear"), onClick: setThisYear },
						{ icon: "help", label: app.t("menu.help"), onClick: function() app.navigate("help") }
					]);
				}
			}
		];

		return new ScreenView(app.t("screen.filter"), content, actions, true);
	}
}
