package timelog.screens;

import tauri.Bridge;
import timelog.App;
import timelog.data.Api;
import timelog.model.Models.Activity;
import timelog.model.Models.Client;
import timelog.model.Models.Project;
import timelog.ui.Action;
import timelog.ui.Components;
import timelog.ui.Dom;
import timelog.ui.ScreenView;
using StringTools;

class ListsScreen {

	public static function build(app:App, scope:String):ScreenView {
		var titleKey = switch (scope) {
			case "projects": "screen.project";
			case "activities": "screen.activity";
			default: "screen.client";
		};

		var content = Dom.div("");
		var reload:Void->Void = null;

		function showError(err:Dynamic):Void {
			app.toast(app.t("settings.errorPrefix") + Std.string(err));
			Dom.clear(content);
			content.appendChild(Dom.div("empty-list", app.t("lists.empty")));
		}

		function selectClient(c:Client):Void {
			if (app.activeTimer != null) {
				app.toast(app.t("main.onlyActivity"));
				return;
			}
			if (app.selectedClient == null || app.selectedClient.id != c.id) {
				app.selectedProject = null;
				app.selectedActivity = null;
			}
			app.selectedClient = c;
			app.back();
		}

		function selectProject(p:Project):Void {
			if (app.activeTimer != null) {
				app.toast(app.t("main.onlyActivity"));
				return;
			}
			if (app.selectedProject == null || app.selectedProject.id != p.id) {
				app.selectedActivity = null;
			}
			app.selectedProject = p;
			app.back();
		}

		function selectActivity(a:Activity):Void {
			if (app.activeTimer != null) {
				if (app.activeTimer.isPause) {
					app.toast(app.t("main.pausedNoActivity"));
					return;
				}
				app.activeTimer.activityId = a.id;
				app.selectedActivity = a;
				app.saveTimer();
				app.back();
				return;
			}
			app.selectedActivity = a;
			app.back();
		}

		function renameClient(c:Client):Void {
			Components.inputDialog(app, app.t("lists.renameClient"), c.name, function(name) {
				var trimmed = name.trim();
				if (trimmed == "" || trimmed == c.name) {
					return;
				}
				if (!Bridge.isAvailable()) {
					app.toast(app.t("main.noBackend"));
					return;
				}
				Api.saveClient({ id: c.id, name: trimmed }).then(function(updated) {
					if (app.selectedClient != null && app.selectedClient.id == updated.id) {
						app.selectedClient = updated;
					}
					reload();
				}).catchError(function(err) {
					app.toast(app.t("settings.errorPrefix") + Std.string(err));
				});
			});
		}

		function renameProject(p:Project):Void {
			Components.inputDialog(app, app.t("lists.renameProject"), p.name, function(name) {
				var trimmed = name.trim();
				if (trimmed == "" || trimmed == p.name) {
					return;
				}
				if (!Bridge.isAvailable()) {
					app.toast(app.t("main.noBackend"));
					return;
				}
				Api.saveProject({
					id: p.id,
					clientId: p.clientId,
					name: trimmed,
					hourlyRateCents: p.hourlyRateCents
				}).then(function(updated) {
					if (app.selectedProject != null && app.selectedProject.id == updated.id) {
						app.selectedProject = updated;
					}
					reload();
				}).catchError(function(err) {
					app.toast(app.t("settings.errorPrefix") + Std.string(err));
				});
			});
		}

		function renameActivity(a:Activity):Void {
			Components.inputDialog(app, app.t("lists.renameActivity"), a.name, function(name) {
				var trimmed = name.trim();
				if (trimmed == "" || trimmed == a.name) {
					return;
				}
				if (!Bridge.isAvailable()) {
					app.toast(app.t("main.noBackend"));
					return;
				}
				Api.saveActivity({
					id: a.id,
					projectId: a.projectId,
					name: trimmed
				}).then(function(updated) {
					if (app.selectedActivity != null && app.selectedActivity.id == updated.id) {
						app.selectedActivity = updated;
					}
					reload();
				}).catchError(function(err) {
					app.toast(app.t("settings.errorPrefix") + Std.string(err));
				});
			});
		}

		function confirmText(key:String, name:String):String {
			return app.t(key).split("{name}").join(name);
		}

		function openRowMenu(x:Float, y:Float, onEdit:Void->Void, onDelete:Void->Void):Void {
			Components.contextMenu(app, x, y, [
				{ label: app.t("common.edit"), onClick: onEdit },
				{ label: app.t("common.delete"), onClick: onDelete }
			]);
		}

		function deleteClient(c:Client):Void {
			if (app.activeTimer != null && app.activeTimer.clientId == c.id) {
				app.toast(app.t("lists.cannotDeleteActive"));
				return;
			}
			Components.confirmDialog(app, app.t("lists.deleteClient"), confirmText("lists.deleteClientConfirm", c.name), app.t("common.delete"), function() {
				if (!Bridge.isAvailable()) {
					app.toast(app.t("main.noBackend"));
					return;
				}
				Api.deleteClient(c.id).then(function(_) {
					if (app.selectedClient != null && app.selectedClient.id == c.id) {
						app.selectedClient = null;
						app.selectedProject = null;
						app.selectedActivity = null;
					}
					app.toast(app.t("lists.deleted"));
					reload();
				}).catchError(function(err) {
					app.toast(app.t("settings.errorPrefix") + Std.string(err));
				});
			});
		}

		function deleteProject(p:Project):Void {
			if (app.activeTimer != null && app.activeTimer.projectId == p.id) {
				app.toast(app.t("lists.cannotDeleteActive"));
				return;
			}
			Components.confirmDialog(app, app.t("lists.deleteProject"), confirmText("lists.deleteProjectConfirm", p.name), app.t("common.delete"), function() {
				if (!Bridge.isAvailable()) {
					app.toast(app.t("main.noBackend"));
					return;
				}
				Api.deleteProject(p.id).then(function(_) {
					if (app.selectedProject != null && app.selectedProject.id == p.id) {
						app.selectedProject = null;
						app.selectedActivity = null;
					}
					app.toast(app.t("lists.deleted"));
					reload();
				}).catchError(function(err) {
					app.toast(app.t("settings.errorPrefix") + Std.string(err));
				});
			});
		}

		function deleteActivity(a:Activity):Void {
			if (app.activeTimer != null && (app.activeTimer.activityId == a.id || app.activeTimer.pausedActivityId == a.id)) {
				app.toast(app.t("lists.cannotDeleteActive"));
				return;
			}
			Components.confirmDialog(app, app.t("lists.deleteActivity"), confirmText("lists.deleteActivityConfirm", a.name), app.t("common.delete"), function() {
				if (!Bridge.isAvailable()) {
					app.toast(app.t("main.noBackend"));
					return;
				}
				Api.deleteActivity(a.id).then(function(_) {
					if (app.selectedActivity != null && app.selectedActivity.id == a.id) {
						app.selectedActivity = null;
					}
					app.toast(app.t("lists.deleted"));
					reload();
				}).catchError(function(err) {
					app.toast(app.t("settings.errorPrefix") + Std.string(err));
				});
			});
		}

		function renderClients(list:Array<Client>):Void {
			Dom.clear(content);
			if (list.length == 0) {
				content.appendChild(Dom.div("empty-list", app.t("lists.empty")));
			}
			for (c in list) {
				var item = c;
				var selected = app.selectedClient != null && app.selectedClient.id == item.id;
				var row = Dom.div("list-row" + (selected ? " selected" : ""), item.name);
				Dom.onLongPress(row, function(px, py) openRowMenu(px, py, function() renameClient(item), function() deleteClient(item)), function() selectClient(item));
				content.appendChild(row);
			}
		}

		function renderProjects(list:Array<Project>):Void {
			Dom.clear(content);
			if (list.length == 0) {
				content.appendChild(Dom.div("empty-list", app.t("lists.empty")));
			}
			for (p in list) {
				var item = p;
				var selected = app.selectedProject != null && app.selectedProject.id == item.id;
				var row = Dom.div("list-row" + (selected ? " selected" : ""), item.name);
				Dom.onLongPress(row, function(px, py) openRowMenu(px, py, function() renameProject(item), function() deleteProject(item)), function() selectProject(item));
				content.appendChild(row);
			}
		}

		function renderActivities(list:Array<Activity>):Void {
			Dom.clear(content);
			if (list.length == 0) {
				content.appendChild(Dom.div("empty-list", app.t("lists.empty")));
			}
			for (a in list) {
				var item = a;
				var currentId:Null<Int> = null;
				if (app.activeTimer != null) {
					currentId = app.activeTimer.activityId;
				} else if (app.selectedActivity != null) {
					currentId = app.selectedActivity.id;
				}
				var selected = currentId != null && currentId == item.id;
				var row = Dom.div("list-row" + (selected ? " selected" : ""), item.name);
				Dom.onLongPress(row, function(px, py) openRowMenu(px, py, function() renameActivity(item), function() deleteActivity(item)), function() selectActivity(item));
				content.appendChild(row);
			}
		}

		reload = function():Void {
			Dom.clear(content);
			if (!Bridge.isAvailable()) {
				content.appendChild(Dom.div("empty-list", app.t("main.noBackend")));
				return;
			}
			content.appendChild(Dom.div("empty-list", app.t("lists.loading")));
			switch (scope) {
				case "clients":
					Api.listClients(app.settings.showArchive).then(renderClients).catchError(showError);
				case "projects":
					if (app.selectedClient == null) {
						Dom.clear(content);
						content.appendChild(Dom.div("empty-list", app.t("main.selectClientFirst")));
						return;
					}
					Api.listProjects(app.selectedClient.id, app.settings.showArchive).then(renderProjects).catchError(showError);
				case "activities":
					if (app.selectedProject == null) {
						Dom.clear(content);
						content.appendChild(Dom.div("empty-list", app.t("main.selectProjectFirst")));
						return;
					}
					Api.listActivities(app.selectedProject.id).then(renderActivities).catchError(showError);
			}
		};

		function addItem():Void {
			if (scope == "projects" && app.selectedClient == null) {
				app.toast(app.t("main.selectClientFirst"));
				return;
			}
			if (scope == "activities" && app.selectedProject == null) {
				app.toast(app.t("main.selectProjectFirst"));
				return;
			}
			var titleKey = scope == "clients" ? "lists.newClient" : (scope == "projects" ? "lists.newProject" : "lists.newActivity");
			Components.inputDialog(app, app.t(titleKey), "", function(name) {
				var trimmed = name.trim();
				if (trimmed == "") {
					return;
				}
				if (!Bridge.isAvailable()) {
					app.toast(app.t("main.noBackend"));
					return;
				}
				switch (scope) {
					case "clients":
						Api.saveClient({ id: null, name: trimmed }).then(function(c) {
							reload();
						}).catchError(function(err) {
							app.toast(app.t("settings.errorPrefix") + Std.string(err));
						});
					case "projects":
						Api.saveProject({
							id: null,
							clientId: app.selectedClient.id,
							name: trimmed,
							hourlyRateCents: null
						}).then(function(p) {
							reload();
						}).catchError(function(err) {
							app.toast(app.t("settings.errorPrefix") + Std.string(err));
						});
					case "activities":
						Api.saveActivity({
							id: null,
							projectId: app.selectedProject.id,
							name: trimmed
						}).then(function(a) {
							reload();
						}).catchError(function(err) {
							app.toast(app.t("settings.errorPrefix") + Std.string(err));
						});
				}
			});
		}

		var actions:Array<Action> = [
			{
				icon: "add",
				title: app.t("common.add"),
				onClick: addItem
			},
			{
				icon: "more",
				title: app.t("common.search"),
				onClick: function() {
					Components.menuSheet(app, app.t(titleKey), [
						{ label: app.t("common.add"), onClick: addItem },
						{ label: app.t("common.search"), onClick: function() Components.notImplemented(app) },
						{ label: app.t("common.edit"), onClick: function() Components.notImplemented(app) },
						{ label: app.t("common.delete"), onClick: function() Components.notImplemented(app) }
					]);
				}
			}
		];

		reload();
		return new ScreenView(app.t(titleKey), content, actions, true);
	}
}
