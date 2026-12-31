package timelog;

import js.Browser;
import js.html.Element;
import tauri.Bridge;
import timelog.data.Api;
import timelog.data.DefaultSettings;
import timelog.i18n.I18n;
import timelog.model.Models.ActiveTimer;
import timelog.model.Models.Activity;
import timelog.model.Models.Client;
import timelog.model.Models.Entry;
import timelog.model.Models.EntryDraft;
import timelog.model.Models.LogFilter;
import timelog.model.Models.Project;
import timelog.model.Models.Selection;
import timelog.model.Models.SelectionMemory;
import timelog.model.Models.Settings;
import timelog.model.Models.TrayActivity;
import timelog.model.Models.TrayClient;
import timelog.model.Models.TrayProject;
import timelog.model.Models.TrayState;
import timelog.ui.Components;
import timelog.ui.Dom;
import timelog.ui.ScreenView;
import timelog.ui.Theme;
import timelog.util.Format;
import timelog.screens.MainScreen;
import timelog.screens.LogScreen;
import timelog.screens.EntryScreen;
import timelog.screens.ListsScreen;
import timelog.screens.TagsScreen;
import timelog.screens.FilterScreen;
import timelog.screens.StatisticsScreen;
import timelog.screens.ExportScreen;
import timelog.screens.FilemanagerScreen;
import timelog.screens.WifiScreen;
import timelog.screens.SettingsScreen;
import timelog.screens.HelpScreen;

class App {

	public var root:Element;
	public var router:Router;
	public var settings:Settings;

	public var selectedClient:Null<Client> = null;
	public var selectedProject:Null<Project> = null;
	public var selectedActivity:Null<Activity> = null;
	public var selectionMemory:SelectionMemory = { projects: {}, activities: {} };
	public var activeTimer:Null<ActiveTimer> = null;
	public var lastEntry:Null<Entry> = null;

	public var tagsCallback:Null<Array<Int>->Void> = null;
	public var tagsInitial:Array<Int> = [];

	public var entryDraft:Null<EntryDraft> = null;
	public var logSortDescending:Bool = false;
	public var logRoundMinutes:Int = 0;
	public var statsYear:Int = new js.lib.Date().getFullYear();

	public var exportFilename:String = "export";
	public var exportIncludeDate:Bool = false;
	public var exportIncludeFilter:Bool = false;
	public var exportFormat:String = "csv";
	public var exportAction:String = "save";
	public var exportColumns:Array<String> = [
		"dateFrom",
		"timeFrom",
		"dateTo",
		"timeTo",
		"duration",
		"pause",
		"hourlyRate",
		"turnover",
		"client",
		"project",
		"activity",
		"notes",
		"keywords"
	];
	public var logFilter:LogFilter = {
		clientIds: [],
		projectIds: [],
		activityIds: [],
		tagIds: [],
		fromMs: null,
		toMs: null
	};

	public var timerInterval:Null<Int> = null;
	var trayUpdateSeq:Int = 0;

	var toastEl:Null<Element> = null;
	var toastTimer:Null<Int> = null;
	var resetScrollNext:Bool = false;

	public function new(root:Element) {
		this.root = root;
		this.router = new Router();
		this.settings = DefaultSettings.create();
	}

	public function start():Void {
		Theme.ensure();
		I18n.init();
		applySettings();
		render();
		if (Bridge.isAvailable()) {
			Bridge.listen("tray-action", function(payload) {
				handleTrayAction(payload);
			});
			Bridge.listen("api-state-changed", function(payload) {
				syncFromBackend();
			});
			Api.getSettings().then(function(s) {
				settings = s;
				applySettings();
				loadLogFilter(function() {
					loadSelectionMemory(function() {
						Api.getActiveTimer().then(function(t) {
							if (t != null) {
								activeTimer = t;
								hydrateSelection(function() {
									saveSelection();
									render();
								});
							} else {
								Api.getSelection().then(function(sel) {
									hydrateSavedSelection(sel, function() {
										saveSelection();
										render();
									});
								}).catchError(function(err) {
									render();
								});
							}
						}).catchError(function(err) {
							error(t("common.saveError") + Std.string(err));
							render();
						});
					});
				});
			}).catchError(function(err) {
				error(t("common.saveError") + Std.string(err));
			});
		}
	}

	function hydrateSelection(onDone:Void->Void):Void {
		if (activeTimer == null) {
			onDone();
			return;
		}
		var timer = activeTimer;
		Api.listClients(true).then(function(clients) {
			for (c in clients) {
				if (c.id == timer.clientId) {
					selectedClient = c;
				}
			}
			Api.listProjects(timer.clientId, true).then(function(projects) {
				for (p in projects) {
					if (p.id == timer.projectId) {
						selectedProject = p;
					}
				}
				Api.listActivities(timer.projectId).then(function(activities) {
					var targetId = timer.isPause && timer.pausedActivityId != null ? timer.pausedActivityId : timer.activityId;
					for (a in activities) {
						if (a.id == targetId) {
							selectedActivity = a;
						}
					}
					if (selectedActivity == null) {
						for (a in activities) {
							if (a.id == timer.activityId) {
								selectedActivity = a;
							}
						}
					}
					onDone();
				}).catchError(function(err) {
					onDone();
				});
			}).catchError(function(err) {
				onDone();
			});
		}).catchError(function(err) {
			onDone();
		});
	}

	function hydrateSavedSelection(sel:Selection, onDone:Void->Void):Void {
		selectedClient = null;
		selectedProject = null;
		selectedActivity = null;
		if (sel == null || sel.clientId == null) {
			onDone();
			return;
		}
		var clientId = sel.clientId;
		Api.listClients(true).then(function(clients) {
			for (c in clients) {
				if (c.id == clientId) {
					selectedClient = c;
				}
			}
			if (selectedClient == null) {
				onDone();
				return;
			}
			if (sel.projectId == null) {
				restoreRememberedForClient(selectedClient.id, onDone);
				return;
			}
			var projectId = sel.projectId;
			Api.listProjects(selectedClient.id, true).then(function(projects) {
				for (p in projects) {
					if (p.id == projectId) {
						selectedProject = p;
					}
				}
				if (selectedProject == null) {
					restoreRememberedForClient(selectedClient.id, onDone);
					return;
				}
				if (sel.activityId == null) {
					restoreRememberedActivity(selectedProject.id, onDone);
					return;
				}
				var activityId = sel.activityId;
				Api.listActivities(selectedProject.id).then(function(activities) {
					for (a in activities) {
						if (a.id == activityId) {
							selectedActivity = a;
						}
					}
					if (selectedActivity == null) {
						restoreRememberedActivity(selectedProject.id, onDone);
					} else {
						onDone();
					}
				}).catchError(function(err) {
					onDone();
				});
			}).catchError(function(err) {
				onDone();
			});
		}).catchError(function(err) {
			onDone();
		});
	}

	function loadSelectionMemory(onDone:Void->Void):Void {
		if (!Bridge.isAvailable()) {
			onDone();
			return;
		}
		Api.getSelectionMemory().then(function(mem) {
			selectionMemory = mem != null ? mem : { projects: {}, activities: {} };
			if (selectionMemory.projects == null) {
				selectionMemory.projects = {};
			}
			if (selectionMemory.activities == null) {
				selectionMemory.activities = {};
			}
			onDone();
		}).catchError(function(err) {
			onDone();
		});
	}

	static function memoryValue(map:Dynamic, key:Int):Null<Int> {
		if (map == null) {
			return null;
		}
		var raw:Dynamic = Reflect.field(map, Std.string(key));
		if (raw == null) {
			return null;
		}
		return Std.parseInt(Std.string(raw));
	}

	public function rememberedProjectId(clientId:Int):Null<Int> {
		return memoryValue(selectionMemory.projects, clientId);
	}

	public function rememberedActivityId(projectId:Int):Null<Int> {
		return memoryValue(selectionMemory.activities, projectId);
	}

	function rememberCurrentSelection():Void {
		if (selectionMemory == null) {
			selectionMemory = { projects: {}, activities: {} };
		}
		if (selectionMemory.projects == null) {
			selectionMemory.projects = {};
		}
		if (selectionMemory.activities == null) {
			selectionMemory.activities = {};
		}
		if (selectedClient != null && selectedProject != null) {
			Reflect.setField(selectionMemory.projects, Std.string(selectedClient.id), selectedProject.id);
		}
		if (selectedProject != null && selectedActivity != null) {
			Reflect.setField(selectionMemory.activities, Std.string(selectedProject.id), selectedActivity.id);
		}
	}

	public function restoreRememberedForClient(clientId:Int, onDone:Void->Void):Void {
		var projectId = rememberedProjectId(clientId);
		if (projectId == null || !Bridge.isAvailable()) {
			onDone();
			return;
		}
		Api.listProjects(clientId, true).then(function(projects) {
			for (p in projects) {
				if (p.id == projectId) {
					selectedProject = p;
					break;
				}
			}
			if (selectedProject == null || selectedProject.id != projectId) {
				onDone();
				return;
			}
			restoreRememberedActivity(projectId, onDone);
		}).catchError(function(err) {
			onDone();
		});
	}

	public function restoreRememberedActivity(projectId:Int, onDone:Void->Void):Void {
		var activityId = rememberedActivityId(projectId);
		if (activityId == null || !Bridge.isAvailable()) {
			onDone();
			return;
		}
		Api.listActivities(projectId).then(function(activities) {
			for (a in activities) {
				if (a.id == activityId) {
					selectedActivity = a;
					break;
				}
			}
			onDone();
		}).catchError(function(err) {
			onDone();
		});
	}

	public function saveSelection():Void {
		if (!Bridge.isAvailable()) {
			return;
		}
		rememberCurrentSelection();
		var selection:Selection = {
			clientId: selectedClient != null ? selectedClient.id : null,
			projectId: selectedProject != null ? selectedProject.id : null,
			activityId: selectedActivity != null ? selectedActivity.id : null
		};
		Api.saveSelection(selection).catchError(function(err) {});
		updateTrayMenu();
	}

	public function updateTrayMenu():Void {
		if (!Bridge.isAvailable()) {
			return;
		}
		trayUpdateSeq++;
		var seq = trayUpdateSeq;
		var clientId:Null<Int> = null;
		if (activeTimer != null) {
			clientId = activeTimer.clientId;
		} else if (selectedClient != null) {
			clientId = selectedClient.id;
		} else if (selectedProject != null) {
			clientId = selectedProject.clientId;
		}
		var projectId:Null<Int> = null;
		if (activeTimer != null) {
			projectId = activeTimer.projectId;
		} else if (selectedProject != null) {
			projectId = selectedProject.id;
		}
		var clientName:Null<String> = null;
		if (clientId != null && selectedClient != null && selectedClient.id == clientId) {
			clientName = selectedClient.name;
		}
		var projectName:Null<String> = null;
		if (projectId != null && selectedProject != null && selectedProject.id == projectId) {
			projectName = selectedProject.name;
		}
		var status = activeTimer == null ? "idle" : (activeTimer.isPause ? "paused" : "running");
		var currentActivityId:Null<Int> = null;
		if (activeTimer != null) {
			currentActivityId = activeTimer.isPause && activeTimer.pausedActivityId != null ? activeTimer.pausedActivityId : activeTimer.activityId;
		} else if (selectedActivity != null) {
			currentActivityId = selectedActivity.id;
		}
		var currentActivityName:Null<String> = null;
		if (currentActivityId != null && selectedActivity != null && selectedActivity.id == currentActivityId) {
			currentActivityName = selectedActivity.name;
		}
		var lang = I18n.language();

		function archivedLabel(name:String, archived:Bool):String {
			return archived ? name + " (" + t("lists.archivedLabel") + ")" : name;
		}

		function send(clientList:Array<TrayClient>, projectList:Array<TrayProject>, activities:Array<TrayActivity>, currentClientName:Null<String>, currentProjectName:Null<String>, currentActivityName:Null<String>):Void {
			if (seq != trayUpdateSeq) {
				return;
			}
			var trayState:TrayState = {
				clientId: clientId,
				clientName: currentClientName,
				clients: clientList,
				projects: projectList,
				projectId: projectId,
				projectName: currentProjectName,
				activities: activities,
				currentActivityId: currentActivityId,
				currentActivityName: currentActivityName,
				timerStatus: status,
				language: lang
			};
			Api.updateTrayMenu(trayState).catchError(function(err) {});
		}

		Api.listClients(settings.showArchive).then(function(clientRows) {
			if (seq != trayUpdateSeq) {
				return;
			}
			var clients:Array<TrayClient> = [];
			var resolvedClientName = clientName;
			for (c in clientRows) {
				var label = archivedLabel(c.name, c.archived);
				clients.push({ id: c.id, name: label });
				if (clientId != null && c.id == clientId) {
					resolvedClientName = c.name;
				}
			}
			if (clientId == null) {
				send(clients, [], [], resolvedClientName, null, currentActivityName);
				return;
			}
			Api.listProjects(clientId, settings.showArchive).then(function(projectRows) {
				if (seq != trayUpdateSeq) {
					return;
				}
				var projects:Array<TrayProject> = [];
				var resolvedProjectName = projectName;
				for (p in projectRows) {
					var label = archivedLabel(p.name, p.archived);
					projects.push({ id: p.id, name: label });
					if (projectId != null && p.id == projectId) {
						resolvedProjectName = p.name;
					}
				}
				if (projectId == null) {
					send(clients, projects, [], resolvedClientName, resolvedProjectName, currentActivityName);
					return;
				}
				Api.listActivities(projectId).then(function(acts) {
					if (seq != trayUpdateSeq) {
						return;
					}
					var list:Array<TrayActivity> = [for (a in acts) { id: a.id, name: a.name }];
					var resolvedActivityName = currentActivityName;
					for (a in acts) {
						if (currentActivityId != null && a.id == currentActivityId) {
							resolvedActivityName = a.name;
						}
					}
					send(clients, projects, list, resolvedClientName, resolvedProjectName, resolvedActivityName);
				}).catchError(function(err) {
					send(clients, projects, [], resolvedClientName, resolvedProjectName, currentActivityName);
				});
			}).catchError(function(err) {
				send(clients, [], [], resolvedClientName, projectName, currentActivityName);
			});
		}).catchError(function(err) {
			send([], [], [], clientName, projectName, currentActivityName);
		});
	}

	public function handleTrayAction(payload:Dynamic):Void {
		if (payload == null) {
			return;
		}
		var action:String = Reflect.field(payload, "action");
		if (action == null) {
			return;
		}
		switch (action) {
			case "start":
				if (activeTimer == null) {
					if (selectedClient == null || selectedProject == null || selectedActivity == null) {
						Api.showMainWindow();
					}
					MainScreen.startTimer(this);
				} else if (activeTimer.isPause) {
					MainScreen.continueTimer(this);
				}
			case "pause":
				if (activeTimer != null && !activeTimer.isPause) {
					MainScreen.pauseTimer(this);
				}
			case "stop":
				if (activeTimer != null) {
					if (!activeTimer.isPause
						&& Format.nowMs() - activeTimer.startMs < 2 * 60 * 1000
						&& settings.recordingBelowTwoMinutes == "ask") {
						Api.showMainWindow();
					}
					MainScreen.stopTimer(this);
				}
			case "activity":
				var raw:Dynamic = Reflect.field(payload, "activityId");
				if (raw != null) {
					traySelectActivity(Std.int(raw));
				}
			case "client":
				var rawClient:Dynamic = Reflect.field(payload, "clientId");
				if (rawClient != null) {
					traySelectClient(Std.int(rawClient));
				}
			case "project":
				var rawProject:Dynamic = Reflect.field(payload, "projectId");
				if (rawProject != null) {
					traySelectProject(Std.int(rawProject));
				}
			default:
		}
	}

	function traySelectClient(clientId:Int):Void {
		if (activeTimer != null) {
			toast(t("main.onlyActivity"));
			return;
		}
		if (!Bridge.isAvailable()) {
			return;
		}
		Api.listClients(settings.showArchive).then(function(clients) {
			var found:Null<Client> = null;
			for (c in clients) {
				if (c.id == clientId) {
					found = c;
				}
			}
			if (found == null) {
				return;
			}
			var changed = selectedClient == null || selectedClient.id != found.id;
			selectedClient = found;
			if (changed) {
				selectedProject = null;
				selectedActivity = null;
				restoreRememberedForClient(found.id, function() {
					saveSelection();
					render();
				});
			} else {
				saveSelection();
				render();
			}
		}).catchError(function(err) {
			error(t("settings.errorPrefix") + Std.string(err));
		});
	}

	function traySelectProject(projectId:Int):Void {
		if (activeTimer != null) {
			toast(t("main.onlyActivity"));
			return;
		}
		if (selectedClient == null) {
			error(t("main.selectClientFirst"));
			return;
		}
		if (!Bridge.isAvailable()) {
			return;
		}
		var clientId = selectedClient.id;
		Api.listProjects(clientId, settings.showArchive).then(function(projects) {
			var found:Null<Project> = null;
			for (p in projects) {
				if (p.id == projectId) {
					found = p;
				}
			}
			if (found == null) {
				return;
			}
			var changed = selectedProject == null || selectedProject.id != found.id;
			selectedProject = found;
			if (changed) {
				selectedActivity = null;
				restoreRememberedActivity(found.id, function() {
					saveSelection();
					render();
				});
			} else {
				saveSelection();
				render();
			}
		}).catchError(function(err) {
			error(t("settings.errorPrefix") + Std.string(err));
		});
	}

	function traySelectActivity(activityId:Int):Void {
		var projectId:Null<Int> = null;
		if (activeTimer != null) {
			projectId = activeTimer.projectId;
		} else if (selectedProject != null) {
			projectId = selectedProject.id;
		}
		if (projectId == null) {
			return;
		}
		if (activeTimer != null && activeTimer.isPause) {
			toast(t("main.pausedNoActivity"));
			return;
		}
		if (!Bridge.isAvailable()) {
			return;
		}
		Api.listActivities(projectId).then(function(acts) {
			var found:Null<Activity> = null;
			for (a in acts) {
				if (a.id == activityId) {
					found = a;
				}
			}
			if (found == null) {
				return;
			}
			selectedActivity = found;
			if (activeTimer != null) {
				activeTimer.activityId = found.id;
				saveTimer();
			}
			saveSelection();
			render();
		}).catchError(function(err) {
			error(t("settings.errorPrefix") + Std.string(err));
		});
	}

	public function t(key:String):String {
		return I18n.t(key);
	}

	public function applySettings():Void {
		Browser.document.body.setAttribute("data-theme", settings.background);
		Browser.document.body.setAttribute("data-button", settings.buttonColor);
		I18n.setLanguage(settings.language);
	}

	public function reloadFromDatabase():Void {
		selectedClient = null;
		selectedProject = null;
		selectedActivity = null;
		activeTimer = null;
		lastEntry = null;
		entryDraft = null;
		clearLogFilter();
		logSortDescending = false;
		logRoundMinutes = 0;
		router.home();
		resetScrollNext = true;
		if (!Bridge.isAvailable()) {
			render();
			return;
		}
		Api.getSettings().then(function(s) {
			settings = s;
			applySettings();
			loadLogFilter(function() {
				loadSelectionMemory(function() {
					Api.getActiveTimer().then(function(t) {
						if (t != null) {
							activeTimer = t;
							hydrateSelection(function() {
								saveSelection();
								render();
							});
						} else {
							Api.getSelection().then(function(sel) {
								hydrateSavedSelection(sel, function() {
									saveSelection();
									render();
								});
							}).catchError(function(err) {
								render();
							});
						}
					}).catchError(function(err) {
						render();
					});
				});
			});
		}).catchError(function(err) {
			render();
		});
	}

	public function updateSettings(next:Settings, ?message:String):Void {
		settings = next;
		applySettings();
		render();
		updateTrayMenu();
		if (Bridge.isAvailable()) {
			Api.saveSettings(next).then(function(saved) {
				if (saved != null && saved.apiToken != null && saved.apiToken != next.apiToken) {
					next.apiToken = saved.apiToken;
					if (settings == next) {
						render();
					}
				}
				if (message != null) {
					toast(message);
				}
			}).catchError(function(err) {
				error(t("common.saveError") + Std.string(err));
			});
		} else if (message != null) {
			toast(message);
		}
	}

	public function syncFromBackend():Void {
		if (!Bridge.isAvailable()) {
			return;
		}
		Api.getSettings().then(function(s) {
			settings = s;
			applySettings();
			loadLogFilter(function() {
				loadSelectionMemory(function() {
					Api.getActiveTimer().then(function(active) {
						if (active != null) {
							activeTimer = active;
							hydrateSelection(function() {
								render();
								updateTrayMenu();
							});
						} else {
							activeTimer = null;
							Api.getSelection().then(function(sel) {
								hydrateSavedSelection(sel, function() {
									render();
									updateTrayMenu();
								});
							}).catchError(function(err) {
								render();
								updateTrayMenu();
							});
						}
					}).catchError(function(err) {
						render();
					});
				});
			});
		}).catchError(function(err) {});
	}

	public function saveTimer(?onDone:Void->Void):Void {
		if (activeTimer == null) {
			if (onDone != null) {
				onDone();
			}
			return;
		}
		if (!Bridge.isAvailable()) {
			if (onDone != null) {
				onDone();
			}
			return;
		}
		updateTrayMenu();
		var timer = activeTimer;
		Api.saveActiveTimer(timer).then(function(saved) {
			if (activeTimer == timer) {
				activeTimer = saved;
			}
			if (onDone != null) {
				onDone();
			}
		}).catchError(function(err) {
			error(t("settings.errorPrefix") + Std.string(err));
			if (onDone != null) {
				onDone();
			}
		});
	}

	public function clearTimerBackend():Void {
		updateTrayMenu();
		if (Bridge.isAvailable()) {
			Api.clearActiveTimer().catchError(function(err) {
				error(t("settings.errorPrefix") + Std.string(err));
			});
		}
	}

	public function hasLogFilter():Bool {
		return logFilter.clientIds.length > 0
			|| logFilter.projectIds.length > 0
			|| logFilter.activityIds.length > 0
			|| logFilter.tagIds.length > 0
			|| logFilter.fromMs != null
			|| logFilter.toMs != null;
	}

	public function clearLogFilter():Void {
		logFilter = {
			clientIds: [],
			projectIds: [],
			activityIds: [],
			tagIds: [],
			fromMs: null,
			toMs: null
		};
	}

	function loadLogFilter(onDone:Void->Void):Void {
		if (!Bridge.isAvailable()) {
			onDone();
			return;
		}
		Api.getLogFilter().then(function(f) {
			if (f == null) {
				clearLogFilter();
			} else {
				logFilter = {
					clientIds: f.clientIds != null ? f.clientIds : [],
					projectIds: f.projectIds != null ? f.projectIds : [],
					activityIds: f.activityIds != null ? f.activityIds : [],
					tagIds: f.tagIds != null ? f.tagIds : [],
					fromMs: f.fromMs,
					toMs: f.toMs
				};
			}
			onDone();
		}).catchError(function(err) {
			onDone();
		});
	}

	public function saveLogFilter():Void {
		if (!Bridge.isAvailable()) {
			return;
		}
		Api.saveLogFilter(logFilter).catchError(function(err) {});
	}

	public function startNewEntry(prefill:Bool = true):Void {
		var now = Format.nowMs();
		entryDraft = {
			id: null,
			client: prefill ? selectedClient : null,
			project: prefill ? selectedProject : null,
			activity: prefill ? selectedActivity : null,
			startMs: now,
			endMs: now,
			tagIds: [],
			notes: "",
			isPause: false
		};
		navigate("entry", { mode: "add" });
	}

	public function editEntry(e:Entry):Void {
		entryDraft = {
			id: e.id,
			client: { id: e.clientId, name: e.clientName, archived: false, createdAt: 0 },
			project: {
				id: e.projectId,
				clientId: e.clientId,
				name: e.projectName,
				hourlyRateCents: e.hourlyRateCents,
				archived: false,
				createdAt: 0
			},
			activity: { id: e.activityId, name: e.activityName, createdAt: 0 },
			startMs: e.startMs,
			endMs: e.endMs,
			tagIds: [for (t in e.tags) t.id],
			notes: e.notes,
			isPause: e.isPause
		};
		navigate("entry", { mode: "edit", id: e.id });
	}

	public function setSelectionFromEntry(e:Entry):Void {
		selectedClient = { id: e.clientId, name: e.clientName, archived: false, createdAt: 0 };
		selectedProject = {
			id: e.projectId,
			clientId: e.clientId,
			name: e.projectName,
			hourlyRateCents: e.hourlyRateCents,
			archived: false,
			createdAt: 0
		};
		selectedActivity = { id: e.activityId, name: e.activityName, createdAt: 0 };
		saveSelection();
	}

	public function openTags(callback:Array<Int>->Void, initial:Array<Int>):Void {
		tagsCallback = callback;
		tagsInitial = initial != null ? initial.copy() : [];
		navigate("tags", { mode: "select" });
	}

	public function onTagsSelected(ids:Array<Int>):Void {
		var cb = tagsCallback;
		tagsCallback = null;
		if (cb != null) {
			cb(ids);
		}
	}

	public function navigate(name:String, ?params:Dynamic):Void {
		Components.closeDialogs(this);
		router.push(name, params);
		resetScrollNext = true;
		render();
	}

	public function replace(name:String, ?params:Dynamic):Void {
		Components.closeDialogs(this);
		router.replace(name, params);
		resetScrollNext = true;
		render();
	}

	public function back():Void {
		Components.closeDialogs(this);
		if (router.back()) {
			resetScrollNext = true;
			render();
		}
	}

	public function goHome():Void {
		Components.closeDialogs(this);
		router.home();
		resetScrollNext = true;
		render();
	}

	function clearToast():Void {
		if (toastTimer != null) {
			Browser.window.clearTimeout(toastTimer);
			toastTimer = null;
		}
		if (toastEl != null && toastEl.parentNode != null) {
			toastEl.parentNode.removeChild(toastEl);
		}
		toastEl = null;
	}

	public function toast(message:String):Void {
		clearToast();
		toastEl = Dom.div("toast", message);
		root.appendChild(toastEl);
		toastTimer = Browser.window.setTimeout(function() {
			toastTimer = null;
			if (toastEl != null && toastEl.parentNode != null) {
				toastEl.parentNode.removeChild(toastEl);
			}
			toastEl = null;
		}, 3000);
	}

	public function logError(message:String):Void {
		Bridge.logError(message);
	}

	public function error(message:String):Void {
		logError(message);
		toast(message);
	}

	function build(route:Route):ScreenView {
		var params = route.params;
		switch (route.name) {
			case "main":
				return MainScreen.build(this);
			case "log":
				return LogScreen.build(this);
			case "entry":
				return EntryScreen.build(this, params);
			case "clients":
				return ListsScreen.build(this, "clients");
			case "projects":
				return ListsScreen.build(this, "projects");
			case "activities":
				return ListsScreen.build(this, "activities");
			case "tags":
				return TagsScreen.build(this, params);
			case "filter":
				return FilterScreen.build(this);
			case "statistics":
				return StatisticsScreen.build(this);
			case "export":
				return ExportScreen.build(this);
			case "files":
				return FilemanagerScreen.build(this);
			case "wifi":
				return WifiScreen.build(this);
			case "settings":
				return SettingsScreen.build(this);
			case "help":
				return HelpScreen.build(this, params);
			default:
				return MainScreen.build(this);
		}
	}

	public function render():Void {
		if (timerInterval != null) {
			Browser.window.clearInterval(timerInterval);
			timerInterval = null;
		}
		var scrollTop:Float = 0;
		if (!resetScrollNext) {
			var oldContent = root.querySelector(".content");
			if (oldContent != null) {
				scrollTop = untyped oldContent.scrollTop;
			}
		}
		resetScrollNext = false;
		var route = router.current();
		var view = build(route);
		Dom.clear(root);

		var appbar = Dom.div("appbar");
		if (view.back) {
			appbar.appendChild(Dom.iconButton("back", t("common.back"), function() back()));
		}
		appbar.appendChild(Dom.div("appbar-title", view.title));
		for (action in view.actions) {
			appbar.appendChild(Dom.iconButton(action.icon, action.title, action.onClick));
		}
		root.appendChild(appbar);

		var content = Dom.div("content");
		content.appendChild(view.content);
		root.appendChild(content);
		untyped content.scrollTop = scrollTop;

		if (view.footer != null) {
			root.appendChild(view.footer);
		}

		if (toastEl != null) {
			root.appendChild(toastEl);
		}
	}
}
