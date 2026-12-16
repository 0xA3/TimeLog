package tickbit.screens;

import js.html.InputElement;
import js.html.TextAreaElement;
import tauri.Bridge;
import tickbit.App;
import tickbit.data.Api;
import tickbit.data.Api.EntryInput;
import tickbit.model.Models.EntryDraft;
import tickbit.model.Models.Settings;
import tickbit.ui.Action;
import tickbit.ui.Components;
import tickbit.ui.Dom;
import tickbit.ui.ScreenView;
import tickbit.util.Format;
using StringTools;

class EntryScreen {

	public static function build(app:App, ?params:Dynamic):ScreenView {
		if (app.entryDraft == null) {
			var now = Format.nowMs();
			app.entryDraft = {
				id: null,
				client: null,
				project: null,
				activity: null,
				startMs: now,
				endMs: now,
				tagIds: [],
				notes: "",
				isPause: false
			};
		}
		var draft = app.entryDraft;
		var content = Dom.div("screen-pad");

		function showError(err:Dynamic):Void {
			app.toast(app.t("settings.errorPrefix") + Std.string(err));
		}

		function chooseClient():Void {
			if (!Bridge.isAvailable()) {
				app.toast(app.t("main.noBackend"));
				return;
			}
			Api.listClients(app.settings.showArchive).then(function(clients) {
				var items = [for (c in clients) { id: c.id, label: c.name }];
				Components.pickList(app, app.t("screen.client"), items, draft.client != null ? draft.client.id : null, function(picked) {
					for (c in clients) {
						if (c.id == picked.id) {
							if (draft.client == null || draft.client.id != c.id) {
								draft.project = null;
								draft.activity = null;
							}
							draft.client = c;
						}
					}
					app.render();
				});
			}).catchError(showError);
		}

		function chooseProject():Void {
			if (draft.client == null) {
				app.toast(app.t("main.selectClientFirst"));
				return;
			}
			if (!Bridge.isAvailable()) {
				app.toast(app.t("main.noBackend"));
				return;
			}
			var clientId = draft.client.id;
			Api.listProjects(clientId, app.settings.showArchive).then(function(projects) {
				var items = [for (p in projects) { id: p.id, label: p.name }];
				Components.pickList(app, app.t("screen.project"), items, draft.project != null ? draft.project.id : null, function(picked) {
					for (p in projects) {
						if (p.id == picked.id) {
							if (draft.project == null || draft.project.id != p.id) {
								draft.activity = null;
							}
							draft.project = p;
						}
					}
					app.render();
				});
			}).catchError(showError);
		}

		function chooseActivity():Void {
			if (draft.project == null) {
				app.toast(app.t("main.selectProjectFirst"));
				return;
			}
			if (!Bridge.isAvailable()) {
				app.toast(app.t("main.noBackend"));
				return;
			}
			var projectId = draft.project.id;
			Api.listActivities(projectId).then(function(activities) {
				var items = [for (a in activities) { id: a.id, label: a.name }];
				Components.pickList(app, app.t("screen.activity"), items, draft.activity != null ? draft.activity.id : null, function(picked) {
					for (a in activities) {
						if (a.id == picked.id) {
							draft.activity = a;
							draft.isPause = a.name.toLowerCase() == "pause";
						}
					}
					app.render();
				});
			}).catchError(showError);
		}

		function addButtonField(labelKey:String, icon:String, value:String, onClick:Void->Void):Void {
			content.appendChild(Dom.div("field-label", app.t(labelKey)));
			content.appendChild(Components.primaryButton(icon, value, onClick));
		}

		addButtonField("main.client", "person",
			draft.client != null ? draft.client.name : app.t("main.selectClient"),
			chooseClient);
		addButtonField("main.project", "folder",
			draft.project != null ? draft.project.name : app.t("main.selectProject"),
			chooseProject);
		addButtonField("main.activity", "edit",
			draft.activity != null ? draft.activity.name : app.t("main.selectActivity"),
			chooseActivity);

		function openDateDialog(ms:Float, title:String, onPicked:Float->Void):Void {
			var input = cast(Dom.el("input", "text-input"), InputElement);
			input.type = "date";
			input.value = Format.dateInputValue(ms);
			var wrap = Dom.div("");
			wrap.appendChild(input);
			Components.showDialog(app, title, wrap, [
				{ label: app.t("common.cancel"), onClick: function() {} },
				{
					label: app.t("common.ok"),
					onClick: function() {
						var parsed = Format.parseDateInput(input.value, ms);
						if (parsed == null) {
							return;
						}
						onPicked(parsed);
					}
				}
			]);
			input.focus();
		}

		function openTimeDialog(ms:Float, title:String, onPicked:Float->Void):Void {
			var input = cast(Dom.el("input", "text-input"), InputElement);
			input.type = "time";
			input.value = Format.timeInputValue(ms);
			var wrap = Dom.div("");
			wrap.appendChild(input);
			Components.showDialog(app, title, wrap, [
				{ label: app.t("common.cancel"), onClick: function() {} },
				{
					label: app.t("common.ok"),
					onClick: function() {
						var parsed = Format.applyTimeInput(ms, input.value);
						if (parsed == null) {
							return;
						}
						onPicked(parsed);
					}
				}
			]);
			input.focus();
		}

		function applyStartChange(oldStart:Float, newStart:Float):Void {
			var delta = newStart - oldStart;
			draft.startMs = newStart;
			var mode = app.settings.timeCorrection;
			if (mode == "adapt") {
				draft.endMs = draft.endMs + delta;
				app.render();
			} else if (mode == "ignore") {
				app.render();
			} else {
				app.render();
				Components.showDialog(app, app.t("settings.timeCorrection"), Dom.div(null, app.t("entry.timeCorrectionMessage")), [
					{ label: app.t("entry.keepEnd"), onClick: function() app.render() },
					{
						label: app.t("entry.adaptEnd"),
						onClick: function() {
							if (app.entryDraft != null) {
								app.entryDraft.endMs = app.entryDraft.endMs + delta;
							}
							app.render();
						}
					}
				]);
			}
		}

		function changeStartTime(oldStart:Float, newStart:Float):Void {
			applyStartChange(oldStart, newStart);
		}

		function addDateTimeRow(labelKey:String, isStart:Bool):Void {
			content.appendChild(Dom.div("field-label", app.t(labelKey)));
			var ms = isStart ? draft.startMs : draft.endMs;
			var grid = Dom.div("entry-grid-2");
			var dateBox = Dom.div("entry-box", Format.date(ms, app.settings));
			dateBox.addEventListener("click", function(e) {
				openDateDialog(ms, app.t(labelKey), function(v) {
					if (isStart) changeStartTime(ms, v); else { draft.endMs = v; app.render(); }
				});
			});
			var timeBox = Dom.div("entry-box", Format.time(ms, app.settings));
			timeBox.addEventListener("click", function(e) {
				openTimeDialog(ms, app.t(labelKey), function(v) {
					if (isStart) changeStartTime(ms, v); else { draft.endMs = v; app.render(); }
				});
			});
			grid.appendChild(dateBox);
			grid.appendChild(timeBox);
			content.appendChild(grid);
		}

		addDateTimeRow("main.from", true);
		addDateTimeRow("main.to", false);

		var grid3 = Dom.div("entry-grid-3");
		grid3.style.marginTop = "10px";

		function smallField(labelKey:String, value:String, readonly:Bool, onClick:Void->Void):Void {
			var cell = Dom.div("");
			cell.appendChild(Dom.div("field-label", app.t(labelKey)));
			var box = Dom.div("entry-box" + (readonly ? " readonly" : ""), value);
			if (!readonly) {
				box.addEventListener("click", function(e) onClick());
			}
			cell.appendChild(box);
			grid3.appendChild(cell);
		}

		var durationMs = draft.endMs - draft.startMs;
		if (durationMs < 0) {
			durationMs = 0;
		}

		smallField("main.duration", Format.duration(durationMs, app.settings), false, function() {
			var input = cast(Dom.el("input", "text-input"), InputElement);
			input.type = "text";
			input.value = Format.durationInput(durationMs, app.settings);
			var wrap = Dom.div("");
			wrap.appendChild(input);
			Components.showDialog(app, app.t("main.duration"), wrap, [
				{ label: app.t("common.cancel"), onClick: function() {} },
				{
					label: app.t("common.ok"),
					onClick: function() {
						var ms = Format.parseDurationMs(input.value, app.settings);
						if (ms < 0) {
							app.toast(app.t("entry.invalidDuration"));
							return;
						}
						if (app.entryDraft != null) {
							app.entryDraft.endMs = app.entryDraft.startMs + ms;
						}
						app.render();
					}
				}
			]);
			input.focus();
		});

		smallField("main.hourlyRate",
			draft.project != null ? Format.rateInput(draft.project.hourlyRateCents, app.settings) : "",
			false,
			function() {
				if (draft.project == null) {
					app.toast(app.t("main.selectProjectFirst"));
					return;
				}
				if (!Bridge.isAvailable()) {
					app.toast(app.t("main.noBackend"));
					return;
				}
				var proj = draft.project;
				Components.inputDialog(app, app.t("main.hourlyRate"), Format.rateInput(proj.hourlyRateCents, app.settings), function(text) {
					var rate = Format.parseRateCents(text);
					if (rate == -1) {
						app.toast(app.t("lists.invalidRate"));
						return;
					}
					Api.saveProject({
						id: proj.id,
						clientId: proj.clientId,
						name: proj.name,
						hourlyRateCents: rate
					}).then(function(updated) {
						if (app.entryDraft != null) {
							app.entryDraft.project = updated;
						}
						app.render();
					}).catchError(showError);
				});
			});

		var turnoverText = "";
		if (draft.project != null && draft.project.hourlyRateCents != null && !draft.isPause) {
			var cents = draft.project.hourlyRateCents * durationMs / 3600000.0;
			turnoverText = Format.money(cents, app.settings);
		}
		smallField("main.turnover", turnoverText, true, function() {});

		content.appendChild(grid3);

		content.appendChild(Dom.div("field-label", app.t("main.tags")));
		var tagsBox = Dom.div("entry-box", draft.tagIds.length > 0 ? app.t("filter.selectedCount").split("{n}").join(Std.string(draft.tagIds.length)) : app.t("entry.tagsPlaceholder"));
		tagsBox.addEventListener("click", function(e) {
			var current = draft.tagIds.copy();
			app.openTags(function(ids) {
				if (app.entryDraft != null) {
					app.entryDraft.tagIds = ids.copy();
				}
			}, current);
		});
		content.appendChild(tagsBox);

		if (draft.tagIds.length > 0 && Bridge.isAvailable()) {
			var wantedIds = draft.tagIds.copy();
			Api.listTags().then(function(tags) {
				var names = [for (t in tags) if (wantedIds.indexOf(t.id) >= 0) t.name];
				if (names.length > 0) {
					tagsBox.textContent = names.join(", ");
				}
			}).catchError(function(err) {});
		}

		content.appendChild(Dom.div("field-label", app.t("main.notes")));
		var notes = cast(Dom.el("textarea", "entry-notes"), TextAreaElement);
		notes.value = draft.notes;
		notes.addEventListener("input", function(e) {
			if (app.entryDraft != null) {
				app.entryDraft.notes = notes.value;
			}
		});
		content.appendChild(notes);

		function save():Void {
			if (draft.client == null || draft.project == null || draft.activity == null) {
				app.toast(app.t("main.selectAll"));
				return;
			}
			if (draft.endMs < draft.startMs) {
				app.toast(app.t("entry.invalidRange"));
				return;
			}
			if (!Bridge.isAvailable()) {
				app.toast(app.t("main.noBackend"));
				return;
			}
			var input:EntryInput = {
				id: draft.id,
				projectId: draft.project.id,
				activityId: draft.activity.id,
				startMs: draft.startMs,
				endMs: draft.endMs,
				notes: draft.notes,
				isPause: draft.isPause,
				tagIds: draft.tagIds.copy()
			};
			Api.saveEntry(input).then(function(entry) {
				app.entryDraft = null;
				app.back();
			}).catchError(showError);
		}

		var actions:Array<Action> = [
			{ icon: "check", title: app.t("common.ok"), onClick: save },
			{ icon: "help", title: app.t("screen.help"), onClick: function() app.navigate("help", { section: "add-edit" }) }
		];

		return new ScreenView(app.t(draft.id != null ? "screen.entryEdit" : "screen.entry"), content, actions, true);
	}
}
