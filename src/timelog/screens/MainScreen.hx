package timelog.screens;

import js.Browser;
import js.html.InputElement;
import js.html.TextAreaElement;
import tauri.Bridge;
import timelog.App;
import timelog.data.Api;
import timelog.data.Api.EntryInput;
import timelog.model.Models.Activity;
import timelog.model.Models.ActiveTimer;
import timelog.ui.Action;
import timelog.ui.Components;
import timelog.ui.Dom;
import timelog.ui.ScreenView;
import timelog.util.Format;

class MainScreen {

	public static function build(app:App):ScreenView {
		var content = Dom.div("screen-pad");
		var timer = app.activeTimer;
		var isRecording = timer != null;
		var isPaused = timer != null && timer.isPause;

		function addSelection(labelKey:String, icon:String, value:String, enabled:Bool, onClick:Void->Void):Void {
			content.appendChild(Dom.div("field-label", app.t(labelKey)));
			var btn = Components.primaryButton(icon, value, onClick);
			if (!enabled) {
				btn.classList.add("disabled");
			}
			content.appendChild(btn);
		}

		var clientName = app.selectedClient != null ? app.selectedClient.name : app.t("main.selectClient");
		addSelection("main.client", "person", clientName, !isRecording, function() {
			if (app.activeTimer != null) {
				app.error(app.t("main.onlyActivity"));
				return;
			}
			app.navigate("clients", { mode: "main" });
		});

		var projectName = app.selectedProject != null ? app.selectedProject.name : app.t("main.selectProject");
		addSelection("main.project", "folder", projectName, !isRecording, function() {
			if (app.activeTimer != null) {
				app.error(app.t("main.onlyActivity"));
				return;
			}
			if (app.selectedClient == null) {
				app.error(app.t("main.selectClientFirst"));
				return;
			}
			app.navigate("projects", { mode: "main" });
		});

		var activityName = isPaused ? app.t("main.pause") : (app.selectedActivity != null ? app.selectedActivity.name : app.t("main.selectActivity"));
		addSelection("main.activity", "edit", activityName, !isPaused, function() {
			if (app.activeTimer != null) {
				if (app.activeTimer.isPause) {
					app.error(app.t("main.pausedNoActivity"));
					return;
				}
				app.navigate("activities", { mode: "main" });
				return;
			}
			if (app.selectedProject == null) {
				app.error(app.t("main.selectProjectFirst"));
				return;
			}
			app.navigate("activities", { mode: "main" });
		});

		content.appendChild(Dom.div("field-label", app.t("main.duration")));

		var durationEl = Dom.div("duration-time", "00:00");
		var fromValue = Dom.span("value", "--:--");
		var toValue = Dom.span("value", "--:--");

		function refresh():Void {
			var now = Format.nowMs();
			var startMs:Null<Float> = null;
			var endMs:Null<Float> = null;
			var running = false;
			if (app.activeTimer != null) {
				startMs = app.activeTimer.startMs;
				endMs = now;
				running = true;
			} else if (app.lastEntry != null) {
				startMs = app.lastEntry.startMs;
				endMs = app.lastEntry.endMs;
			}
			durationEl.textContent = (startMs != null && endMs != null) ? Format.duration(endMs - startMs, app.settings) : Format.duration(0, app.settings);
			fromValue.textContent = startMs != null ? Format.time(startMs, app.settings) : "--:--";
			toValue.textContent = endMs != null ? Format.time(running ? now : endMs, app.settings) : "--:--";
		}

		refresh();
		if (app.activeTimer != null) {
			app.timerInterval = Browser.window.setInterval(function() refresh(), 1000);
		}

		var duration = Dom.div("duration-panel");
		var top = Dom.div("duration-top");
		top.appendChild(Dom.div("duration-indicator" + (isRecording ? " recording" : "")));
		if (isRecording) {
			top.appendChild(Dom.span("duration-rec", app.t("main.rec")));
		}
		top.appendChild(durationEl);
		duration.appendChild(top);
		duration.appendChild(Dom.div("duration-divider"));
		var row = Dom.div("duration-row");

		var fromCell = Dom.div("duration-cell");
		fromCell.appendChild(Dom.span(null, app.t("main.from")));
		fromCell.appendChild(fromValue);
		row.appendChild(fromCell);

		var toCell = Dom.div("duration-cell");
		toCell.appendChild(Dom.span(null, app.t("main.to")));
		toCell.appendChild(toValue);
		row.appendChild(toCell);

		duration.appendChild(row);
		content.appendChild(duration);

		var grid = Dom.div("secondary-grid");

		var secondaryClass = isRecording ? "recording" : "";

		grid.appendChild(Components.secondaryButton(app.t("main.startTime"), function() {
			if (app.activeTimer == null) {
				app.error(app.t("main.startFirst"));
				return;
			}
			openStartTimeDialog(app);
		}, secondaryClass));

		grid.appendChild(Components.secondaryButton(app.t("main.tags"), function() {
			if (app.activeTimer == null) {
				app.error(app.t("main.startFirst"));
				return;
			}
			var currentTags = app.activeTimer.tagIds.copy();
			app.openTags(function(ids) {
				if (app.activeTimer != null) {
					app.activeTimer.tagIds = ids.copy();
					app.saveTimer();
				}
			}, currentTags);
		}, secondaryClass));

		var pauseLabel = isPaused ? app.t("main.continue") : app.t("main.pause");
		var pauseBtn = Components.secondaryButton(pauseLabel, function() {
			if (app.activeTimer == null) {
				app.error(app.t("main.startFirst"));
				return;
			}
			if (app.activeTimer.isPause) {
				continueTimer(app);
			} else {
				pauseTimer(app);
			}
		}, secondaryClass);
		if (!isRecording) {
			pauseBtn.classList.add("disabled");
		}
		grid.appendChild(pauseBtn);

		grid.appendChild(Components.secondaryButton(app.t("main.notes"), function() {
			if (app.activeTimer == null) {
				app.error(app.t("main.startFirst"));
				return;
			}
			openNotesDialog(app);
		}, secondaryClass));

		content.appendChild(grid);
		content.appendChild(Dom.div("placeholder-note", app.t("main.timerHint")));

		var footer = Dom.div("bottombar");
		if (isRecording) {
			footer.appendChild(Components.primaryButton("stop", app.t("main.stop"), function() stopTimer(app)));
		} else {
			footer.appendChild(Components.primaryButton("play", app.t("main.start"), function() startTimer(app)));
		}
		footer.appendChild(Components.primaryButton("log", app.t("main.log"), function() app.navigate("log")));

		var actions:Array<Action> = [
			{
				icon: "settings",
				title: app.t("menu.settings"),
				onClick: function() app.navigate("settings")
			},
			{
				icon: "more",
				title: app.t("menu.settings"),
				onClick: function() {
					Components.topRightMenu(app, [
						{ icon: "settings", label: app.t("menu.settings"), onClick: function() app.navigate("settings") },
						{ icon: "folder", label: app.t("menu.fileManager"), onClick: function() app.navigate("files") },
						{ icon: "wifi", label: app.t("menu.wifiTransfer"), onClick: function() app.navigate("wifi") },
						{
							icon: "info",
							label: app.t("menu.info"),
							onClick: function() {
								var body = Dom.div(null, app.t("menu.infoText") + "\n\n" + app.t("menu.versionHistory") + ":\n" + app.t("menu.versionHistoryText"));
								body.style.whiteSpace = "pre-line";
								Components.showDialog(app, app.t("menu.info"), body, [
									{ label: app.t("common.ok"), onClick: function() {} }
								]);
							}
						},
						{ icon: "help", label: app.t("menu.help"), onClick: function() app.navigate("help") }
					]);
				}
			}
		];

		return new ScreenView(app.t("screen.main"), content, actions, false, footer);
	}

	public static function startTimer(app:App):Void {
		if (app.selectedClient == null || app.selectedProject == null || app.selectedActivity == null) {
			app.error(app.t("main.selectAll"));
			return;
		}
		if (!Bridge.isAvailable()) {
			app.error(app.t("main.noBackend"));
			return;
		}
		app.lastEntry = null;
		app.activeTimer = {
			clientId: app.selectedClient.id,
			projectId: app.selectedProject.id,
			activityId: app.selectedActivity.id,
			startMs: Format.nowMs(),
			tagIds: [],
			notes: "",
			isPause: false,
			pausedActivityId: null,
			pausedTagIds: [],
			pausedNotes: ""
		};
		app.saveTimer();
		app.render();
	}

	static function discardTimer(app:App):Void {
		app.activeTimer = null;
		app.updateTrayMenu();
		if (Bridge.isAvailable()) {
			Api.clearActiveTimer().then(function(_) {
				app.render();
				app.toast(app.t("main.recordingDiscarded"));
			}).catchError(function(err) {
				app.render();
				app.toast(app.t("main.recordingDiscarded"));
			});
		} else {
			app.render();
			app.toast(app.t("main.recordingDiscarded"));
		}
	}

	static function saveStoppedTimer(app:App, timer:ActiveTimer, end:Float):Void {
		var input:EntryInput = {
			id: null,
			projectId: timer.projectId,
			activityId: timer.activityId,
			startMs: timer.startMs,
			endMs: end,
			notes: timer.notes,
			isPause: timer.isPause,
			tagIds: timer.tagIds.copy()
		};
		Api.saveEntry(input).then(function(entry) {
			app.lastEntry = entry;
			app.activeTimer = null;
			app.updateTrayMenu();
			Api.clearActiveTimer().then(function(_) {
				app.render();
				app.toast(app.t("main.entrySaved"));
			}).catchError(function(err) {
				app.render();
				app.toast(app.t("main.entrySaved"));
			});
		}).catchError(function(err) {
			app.error(app.t("settings.errorPrefix") + Std.string(err));
		});
	}

	public static function stopTimer(app:App):Void {
		var timer = app.activeTimer;
		if (timer == null) {
			return;
		}
		if (!Bridge.isAvailable()) {
			app.error(app.t("main.noBackend"));
			return;
		}
		var end = Format.nowMs();
		var duration = end - timer.startMs;
		if (!timer.isPause && duration < 2 * 60 * 1000) {
			var behavior = app.settings.recordingBelowTwoMinutes;
			if (behavior == "ignore") {
				discardTimer(app);
				return;
			}
			if (behavior == "ask") {
				var body = Dom.div(null, app.t("main.shortRecordingMessage"));
				Components.showDialog(app, app.t("main.shortRecordingTitle"), body, [
					{ label: app.t("common.cancel"), onClick: function() {} },
					{ label: app.t("main.discard"), onClick: function() discardTimer(app) },
					{ label: app.t("common.save"), onClick: function() saveStoppedTimer(app, timer, end) }
				]);
				return;
			}
		}
		saveStoppedTimer(app, timer, end);
	}

	static function ensurePauseActivity(app:App, projectId:Int, cb:Activity->Void):Void {
		Api.listActivities(projectId).then(function(activities) {
			for (a in activities) {
				if (a.name.toLowerCase() == "pause") {
					cb(a);
					return;
				}
			}
			Api.saveActivity({ id: null, projectId: projectId, name: "Pause" }).then(function(a) {
				cb(a);
			}).catchError(function(err) {
				app.error(app.t("settings.errorPrefix") + Std.string(err));
			});
		}).catchError(function(err) {
			app.error(app.t("settings.errorPrefix") + Std.string(err));
		});
	}

	public static function pauseTimer(app:App):Void {
		var timer = app.activeTimer;
		if (timer == null || timer.isPause) {
			return;
		}
		if (!Bridge.isAvailable()) {
			app.error(app.t("main.noBackend"));
			return;
		}
		var now = Format.nowMs();
		var input:EntryInput = {
			id: null,
			projectId: timer.projectId,
			activityId: timer.activityId,
			startMs: timer.startMs,
			endMs: now,
			notes: timer.notes,
			isPause: false,
			tagIds: timer.tagIds.copy()
		};
		Api.saveEntry(input).then(function(saved) {
			app.lastEntry = saved;
			ensurePauseActivity(app, timer.projectId, function(pauseActivity) {
				app.activeTimer = {
					clientId: timer.clientId,
					projectId: timer.projectId,
					activityId: pauseActivity.id,
					startMs: now,
					tagIds: [],
					notes: "",
					isPause: true,
					pausedActivityId: timer.activityId,
					pausedTagIds: timer.tagIds.copy(),
					pausedNotes: timer.notes
				};
				app.saveTimer();
				app.render();
			});
		}).catchError(function(err) {
			app.error(app.t("settings.errorPrefix") + Std.string(err));
		});
	}

	public static function continueTimer(app:App):Void {
		var timer = app.activeTimer;
		if (timer == null || !timer.isPause) {
			return;
		}
		if (!Bridge.isAvailable()) {
			app.error(app.t("main.noBackend"));
			return;
		}
		var now = Format.nowMs();
		var pauseInput:EntryInput = {
			id: null,
			projectId: timer.projectId,
			activityId: timer.activityId,
			startMs: timer.startMs,
			endMs: now,
			notes: timer.notes,
			isPause: true,
			tagIds: timer.tagIds.copy()
		};
		Api.saveEntry(pauseInput).then(function(saved) {
			app.lastEntry = saved;
			var resumeId = timer.pausedActivityId != null ? timer.pausedActivityId : timer.activityId;
			app.activeTimer = {
				clientId: timer.clientId,
				projectId: timer.projectId,
				activityId: resumeId,
				startMs: now,
				tagIds: timer.pausedTagIds.copy(),
				notes: timer.pausedNotes,
				isPause: false,
				pausedActivityId: null,
				pausedTagIds: [],
				pausedNotes: ""
			};
			app.saveTimer();
			app.render();
		}).catchError(function(err) {
			app.error(app.t("settings.errorPrefix") + Std.string(err));
		});
	}

	static function openStartTimeDialog(app:App):Void {
		var timer = app.activeTimer;
		if (timer == null) {
			return;
		}
		var input = cast(Dom.el("input", "text-input"), InputElement);
		input.type = "time";
		input.step = "60";
		input.value = Format.timeInputValue(timer.startMs);
		var wrap = Dom.div("");
		wrap.appendChild(input);
		Components.showDialog(app, app.t("main.startTime"), wrap, [
			{ label: app.t("common.cancel"), onClick: function() {} },
			{
				label: app.t("common.ok"),
				onClick: function() {
					var parts = input.value.split(":");
					if (parts.length < 2) {
						return;
					}
					var hh = Std.parseInt(parts[0]);
					var mm = Std.parseInt(parts[1]);
					if (hh == null || mm == null) {
						return;
					}
					var d = new js.lib.Date();
					js.Syntax.code("{0}.setHours({1}, {2}, 0, 0)", d, hh, mm);
					var now = Format.nowMs();
					var ms = d.getTime();
					if (ms > now) {
						ms -= 24 * 60 * 60 * 1000;
					}
					if (app.activeTimer != null) {
						app.activeTimer.startMs = ms;
						app.saveTimer();
						app.render();
					}
				}
			}
		]);
		input.focus();
	}

	static function openNotesDialog(app:App):Void {
		var timer = app.activeTimer;
		if (timer == null) {
			return;
		}
		var ta = cast(Dom.el("textarea", "entry-notes"), TextAreaElement);
		ta.rows = 5;
		ta.value = timer.notes;
		var wrap = Dom.div("");
		wrap.appendChild(ta);
		Components.showDialog(app, app.t("main.notes"), wrap, [
			{ label: app.t("common.cancel"), onClick: function() {} },
			{
				label: app.t("common.ok"),
				onClick: function() {
					if (app.activeTimer != null) {
						app.activeTimer.notes = ta.value;
						app.saveTimer();
						app.render();
					}
				}
			}
		]);
		ta.focus();
	}
}
