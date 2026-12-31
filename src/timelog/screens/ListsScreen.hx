package timelog.screens;

import js.html.InputElement;
import tauri.Bridge;
import timelog.App;
import timelog.data.Api;
import timelog.model.Models.Activity;
import timelog.model.Models.Client;
import timelog.model.Models.Project;
import timelog.ui.Action;
import timelog.ui.Components;
import timelog.ui.Dom;
import timelog.ui.Icons;
import timelog.ui.ScreenView;
import timelog.util.Format;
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
		var searchText:Null<String> = null;

		function matches(name:String):Bool {
			return searchText == null || searchText == "" || name.toLowerCase().indexOf(searchText) >= 0;
		}

		function showError(err:Dynamic):Void {
			app.error(app.t("settings.errorPrefix") + Std.string(err));
			Dom.clear(content);
			content.appendChild(Dom.div("empty-list", app.t("lists.empty")));
		}

		function selectClient(c:Client):Void {
			if (app.activeTimer != null) {
				app.error(app.t("main.onlyActivity"));
				return;
			}
			var changed = app.selectedClient == null || app.selectedClient.id != c.id;
			app.selectedClient = c;
			if (changed) {
				app.selectedProject = null;
				app.selectedActivity = null;
				app.restoreRememberedForClient(c.id, function() {
					app.saveSelection();
					app.back();
				});
			} else {
				app.saveSelection();
				app.back();
			}
		}

		function selectProject(p:Project):Void {
			if (app.activeTimer != null) {
				app.error(app.t("main.onlyActivity"));
				return;
			}
			var changed = app.selectedProject == null || app.selectedProject.id != p.id;
			app.selectedProject = p;
			if (changed) {
				app.selectedActivity = null;
				app.restoreRememberedActivity(p.id, function() {
					app.saveSelection();
					app.back();
				});
			} else {
				app.saveSelection();
				app.back();
			}
		}

		function selectActivity(a:Activity):Void {
			if (app.activeTimer != null) {
				if (app.activeTimer.isPause) {
					app.error(app.t("main.pausedNoActivity"));
					return;
				}
				app.activeTimer.activityId = a.id;
				app.selectedActivity = a;
				app.saveTimer();
				app.saveSelection();
				app.back();
				return;
			}
			app.selectedActivity = a;
			app.saveSelection();
			app.back();
		}

		function confirmText(key:String, name:String):String {
			return app.t(key).split("{name}").join(name);
		}

		function prependSearchBanner():Void {
			if (searchText == null) {
				return;
			}
			var banner = Dom.div("search-banner");
			banner.appendChild(Dom.span("search-banner-text", app.t("common.search") + ": " + searchText));
			var clearBtn = Dom.iconButton("close", app.t("common.reset"), function() {
				searchText = null;
				reload();
			}, "dark-hover");
			clearBtn.classList.add("search-clear");
			banner.appendChild(clearBtn);
			content.appendChild(banner);
		}

		function openRowMenu(x:Float, y:Float, onEdit:Void->Void, onDelete:Void->Void, ?onArchive:Void->Void, ?archiveLabel:String):Void {
			var items:Array<timelog.ui.Components.MenuEntry> = [
				{ label: app.t("common.edit"), onClick: onEdit },
				{ label: app.t("common.delete"), onClick: onDelete }
			];
			if (onArchive != null) {
				items.push({ label: archiveLabel, onClick: onArchive });
			}
			Components.contextMenu(app, x, y, items);
		}

		function editClient(c:Client):Void {
			Components.inputDialog(app, app.t("lists.renameClient"), c.name, function(name) {
				var trimmed = name.trim();
				if (trimmed == "" || trimmed == c.name) {
					return;
				}
				if (!Bridge.isAvailable()) {
					app.error(app.t("main.noBackend"));
					return;
				}
				Api.saveClient({ id: c.id, name: trimmed }).then(function(updated) {
					if (app.selectedClient != null && app.selectedClient.id == updated.id) {
						app.selectedClient = updated;
					}
					reload();
				}).catchError(function(err) {
					app.error(app.t("settings.errorPrefix") + Std.string(err));
				});
			});
		}

		function editProject(p:Project):Void {
			var nameInput = cast(Dom.el("input", "text-input"), InputElement);
			nameInput.type = "text";
			nameInput.value = p.name;

			var rateInput = cast(Dom.el("input", "text-input"), InputElement);
			rateInput.type = "text";
			rateInput.setAttribute("inputmode", "decimal");
			rateInput.value = Format.rateInput(p.hourlyRateCents, app.settings);

			var body = Dom.div("");
			body.appendChild(Dom.div("field-label", app.t("lists.name")));
			body.appendChild(nameInput);
			body.appendChild(Dom.div("field-label", app.t("main.hourlyRate")));
			body.appendChild(rateInput);

			Components.showDialog(app, app.t("lists.editProject"), body, [
				{ label: app.t("common.cancel"), onClick: function() {} },
				{
					label: app.t("common.ok"),
					onClick: function() {
						var trimmed = nameInput.value.trim();
						if (trimmed == "") {
							return;
						}
						var rate = Format.parseRateCents(rateInput.value);
						if (rate == -1) {
							app.error(app.t("lists.invalidRate"));
							editProject(p);
							return;
						}
						if (!Bridge.isAvailable()) {
							app.error(app.t("main.noBackend"));
							return;
						}
						Api.saveProject({
							id: p.id,
							clientId: p.clientId,
							name: trimmed,
							hourlyRateCents: rate
						}).then(function(updated) {
							if (app.selectedProject != null && app.selectedProject.id == updated.id) {
								app.selectedProject = updated;
							}
							app.updateTrayMenu();
							reload();
						}).catchError(function(err) {
							app.error(app.t("settings.errorPrefix") + Std.string(err));
						});
					}
				}
			]);
			nameInput.focus();
		}

		function editActivity(a:Activity):Void {
			if (app.selectedProject == null) {
				app.error(app.t("main.selectProjectFirst"));
				return;
			}
			var projectId = app.selectedProject.id;
			Components.inputDialog(app, app.t("lists.renameActivity"), a.name, function(name) {
				var trimmed = name.trim();
				if (trimmed == "" || trimmed == a.name) {
					return;
				}
				if (!Bridge.isAvailable()) {
					app.error(app.t("main.noBackend"));
					return;
				}
				Api.saveActivity({
					id: a.id,
					projectId: projectId,
					name: trimmed
				}).then(function(updated) {
					if (app.selectedActivity != null && app.selectedActivity.id == updated.id) {
						app.selectedActivity = updated;
					}
					reload();
				}).catchError(function(err) {
					app.error(app.t("settings.errorPrefix") + Std.string(err));
				});
			});
		}

		function toggleArchiveClient(c:Client):Void {
			if (app.activeTimer != null && app.activeTimer.clientId == c.id) {
				app.error(app.t("lists.cannotArchiveActive"));
				return;
			}
			if (!Bridge.isAvailable()) {
				app.error(app.t("main.noBackend"));
				return;
			}
			Api.setClientArchived(c.id, !c.archived).then(function(updated) {
				if (app.selectedClient != null && app.selectedClient.id == updated.id) {
					app.selectedClient = updated;
				}
				app.toast(app.t(updated.archived ? "lists.archivedToast" : "lists.reactivatedToast"));
				reload();
			}).catchError(function(err) {
				app.error(app.t("settings.errorPrefix") + Std.string(err));
			});
		}

		function toggleArchiveProject(p:Project):Void {
			if (app.activeTimer != null && app.activeTimer.projectId == p.id) {
				app.error(app.t("lists.cannotArchiveActive"));
				return;
			}
			if (!Bridge.isAvailable()) {
				app.error(app.t("main.noBackend"));
				return;
			}
			Api.setProjectArchived(p.id, !p.archived).then(function(updated) {
				if (app.selectedProject != null && app.selectedProject.id == updated.id) {
					app.selectedProject = updated;
				}
				app.toast(app.t(updated.archived ? "lists.archivedToast" : "lists.reactivatedToast"));
				reload();
			}).catchError(function(err) {
				app.error(app.t("settings.errorPrefix") + Std.string(err));
			});
		}

		function deleteClient(c:Client):Void {
			if (app.activeTimer != null && app.activeTimer.clientId == c.id) {
				app.error(app.t("lists.cannotDeleteActive"));
				return;
			}
			Components.confirmDialog(app, app.t("lists.deleteClient"), confirmText("lists.deleteClientConfirm", c.name), app.t("common.delete"), function() {
				if (!Bridge.isAvailable()) {
					app.error(app.t("main.noBackend"));
					return;
				}
				Api.deleteClient(c.id).then(function(_) {
					if (app.selectedClient != null && app.selectedClient.id == c.id) {
						app.selectedClient = null;
						app.selectedProject = null;
						app.selectedActivity = null;
						app.saveSelection();
					}
					app.toast(app.t("lists.deleted"));
					reload();
				}).catchError(function(err) {
					app.error(app.t("settings.errorPrefix") + Std.string(err));
				});
			});
		}

		function deleteProject(p:Project):Void {
			if (app.activeTimer != null && app.activeTimer.projectId == p.id) {
				app.error(app.t("lists.cannotDeleteActive"));
				return;
			}
			Components.confirmDialog(app, app.t("lists.deleteProject"), confirmText("lists.deleteProjectConfirm", p.name), app.t("common.delete"), function() {
				if (!Bridge.isAvailable()) {
					app.error(app.t("main.noBackend"));
					return;
				}
				Api.deleteProject(p.id).then(function(_) {
					if (app.selectedProject != null && app.selectedProject.id == p.id) {
						app.selectedProject = null;
						app.selectedActivity = null;
						app.saveSelection();
					}
					app.toast(app.t("lists.deleted"));
					reload();
				}).catchError(function(err) {
					app.error(app.t("settings.errorPrefix") + Std.string(err));
				});
			});
		}

		function deleteActivity(a:Activity):Void {
			if (app.activeTimer != null && (app.activeTimer.activityId == a.id || app.activeTimer.pausedActivityId == a.id)) {
				app.error(app.t("lists.cannotDeleteActive"));
				return;
			}
			if (app.selectedProject == null) {
				app.error(app.t("main.selectProjectFirst"));
				return;
			}
			var projectId = app.selectedProject.id;
			Components.confirmDialog(app, app.t("lists.deleteActivity"), confirmText("lists.deleteActivityConfirm", a.name), app.t("common.delete"), function() {
				if (!Bridge.isAvailable()) {
					app.error(app.t("main.noBackend"));
					return;
				}
				Api.deleteActivity(projectId, a.id).then(function(_) {
					if (app.selectedActivity != null && app.selectedActivity.id == a.id) {
						app.selectedActivity = null;
						app.saveSelection();
					}
					app.toast(app.t("lists.deleted"));
					reload();
				}).catchError(function(err) {
					app.error(app.t("settings.errorPrefix") + Std.string(err));
				});
			});
		}

		function renderClients(list:Array<Client>):Void {
			Dom.clear(content);
			prependSearchBanner();
			var visible = [for (c in list) if (matches(c.name)) c];
			if (visible.length == 0) {
				content.appendChild(Dom.div("empty-list", app.t(searchText != null ? "common.noEntries" : "lists.empty")));
			}
			for (c in visible) {
				var item = c;
				var selected = app.selectedClient != null && app.selectedClient.id == item.id;
				var label = item.archived ? item.name + " (" + app.t("lists.archivedLabel") + ")" : item.name;
				var row = Dom.div("list-row" + (selected ? " selected" : "") + (item.archived ? " archived" : ""), label);
				Dom.onLongPress(row,
					function(px, py) openRowMenu(px, py, function() editClient(item), function() deleteClient(item), function() toggleArchiveClient(item), item.archived ? app.t("lists.reactivate") : app.t("lists.archive")),
					function() selectClient(item)
				);
				content.appendChild(row);
			}
			app.updateTrayMenu();
		}

		function renderProjects(list:Array<Project>):Void {
			Dom.clear(content);
			prependSearchBanner();
			var visible = [for (p in list) if (matches(p.name)) p];
			if (visible.length == 0) {
				content.appendChild(Dom.div("empty-list", app.t(searchText != null ? "common.noEntries" : "lists.empty")));
			}
			for (p in visible) {
				var item = p;
				var selected = app.selectedProject != null && app.selectedProject.id == item.id;
				var label = item.archived ? item.name + " (" + app.t("lists.archivedLabel") + ")" : item.name;
				var row = Dom.div("list-row" + (selected ? " selected" : "") + (item.archived ? " archived" : ""), label);
				Dom.onLongPress(row,
					function(px, py) openRowMenu(px, py, function() editProject(item), function() deleteProject(item), function() toggleArchiveProject(item), item.archived ? app.t("lists.reactivate") : app.t("lists.archive")),
					function() selectProject(item)
				);
				content.appendChild(row);
			}
			app.updateTrayMenu();
		}

		function renderActivities(list:Array<Activity>):Void {
			Dom.clear(content);
			prependSearchBanner();
			var visible = [for (a in list) if (matches(a.name)) a];
			if (visible.length == 0) {
				content.appendChild(Dom.div("empty-list", app.t(searchText != null ? "common.noEntries" : "lists.empty")));
			}
			for (a in visible) {
				var item = a;
				var currentId:Null<Int> = null;
				if (app.activeTimer != null) {
					currentId = app.activeTimer.activityId;
				} else if (app.selectedActivity != null) {
					currentId = app.selectedActivity.id;
				}
				var selected = currentId != null && currentId == item.id;
				var row = Dom.div("list-row" + (selected ? " selected" : ""), item.name);
				Dom.onLongPress(row,
					function(px, py) openRowMenu(px, py, function() editActivity(item), function() deleteActivity(item)),
					function() selectActivity(item)
				);
				content.appendChild(row);
			}
			app.updateTrayMenu();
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

		function openSearch():Void {
			Components.inputDialog(app, app.t("common.search"), searchText != null ? searchText : "", function(text) {
				var trimmed = text.trim().toLowerCase();
				searchText = trimmed == "" ? null : trimmed;
				reload();
			});
		}

		function openActivityPicker(projectId:Int):Void {
			if (!Bridge.isAvailable()) {
				app.error(app.t("main.noBackend"));
				return;
			}
			Api.listAllActivities().then(function(all) {
				if (all.length == 0) {
					app.toast(app.t("lists.noActivities"));
					return;
				}
				var body = Dom.div("picker-list");
				for (a in all) {
					var item = a;
					var row = Dom.div("picker-item", item.name);
					row.addEventListener("click", function(e) {
						Components.closeDialogs(app);
						Api.addProjectActivity(projectId, item.id).then(function(_) {
							if (app.activeTimer != null && app.activeTimer.isPause) {
								reload();
								return;
							}
							app.selectedActivity = item;
							if (app.activeTimer != null) {
								app.activeTimer.activityId = item.id;
								app.saveTimer();
							}
							app.saveSelection();
							reload();
						}).catchError(function(err) {
							app.error(app.t("settings.errorPrefix") + Std.string(err));
						});
					});
					body.appendChild(row);
				}
				Components.showDialog(app, app.t("lists.pickActivity"), body, [
					{ label: app.t("common.cancel"), onClick: function() {} }
				]);
			}).catchError(function(err) {
				app.error(app.t("settings.errorPrefix") + Std.string(err));
			});
		}

		function newActivityDialog():Void {
			if (app.selectedProject == null) {
				app.error(app.t("main.selectProjectFirst"));
				return;
			}
			if (!Bridge.isAvailable()) {
				app.error(app.t("main.noBackend"));
				return;
			}
			var projectId = app.selectedProject.id;
			var input = cast(Dom.el("input", "text-input"), InputElement);
			input.type = "text";
			input.value = "";

			var pickBtn = Dom.button("activity-pick-btn", null, function() {
				openActivityPicker(projectId);
			});
			pickBtn.title = app.t("lists.pickActivity");
			pickBtn.setAttribute("aria-label", app.t("lists.pickActivity"));
			pickBtn.appendChild(Icons.node("undo"));

			var row = Dom.div("activity-input-row");
			row.appendChild(input);
			row.appendChild(pickBtn);
			var body = Dom.div("");
			body.appendChild(row);

			Components.showDialog(app, app.t("lists.newActivity"), body, [
				{ label: app.t("common.cancel"), onClick: function() {} },
				{
					label: app.t("common.ok"),
					onClick: function() {
						var trimmed = input.value.trim();
						if (trimmed == "") {
							return;
						}
						Api.saveActivity({
							id: null,
							projectId: projectId,
							name: trimmed
						}).then(function(a) {
							if (app.activeTimer != null && app.activeTimer.isPause) {
								reload();
								return;
							}
							app.selectedActivity = a;
							if (app.activeTimer != null) {
								app.activeTimer.activityId = a.id;
								app.saveTimer();
							}
							app.saveSelection();
							reload();
						}).catchError(function(err) {
							app.error(app.t("settings.errorPrefix") + Std.string(err));
						});
					}
				}
			]);
			input.focus();
		}

		function addItem():Void {
			if (scope == "activities") {
				if (app.selectedProject == null) {
					app.error(app.t("main.selectProjectFirst"));
					return;
				}
				newActivityDialog();
				return;
			}
			if (scope == "projects" && app.selectedClient == null) {
				app.error(app.t("main.selectClientFirst"));
				return;
			}
			var addTitleKey = scope == "clients" ? "lists.newClient" : "lists.newProject";
			Components.inputDialog(app, app.t(addTitleKey), "", function(name) {
				var trimmed = name.trim();
				if (trimmed == "") {
					return;
				}
				if (!Bridge.isAvailable()) {
					app.error(app.t("main.noBackend"));
					return;
				}
				switch (scope) {
					case "clients":
						Api.saveClient({ id: null, name: trimmed }).then(function(c) {
							if (app.activeTimer == null) {
								app.selectedClient = c;
								app.selectedProject = null;
								app.selectedActivity = null;
								app.saveSelection();
								reload();
							} else {
								reload();
							}
						}).catchError(function(err) {
							app.error(app.t("settings.errorPrefix") + Std.string(err));
						});
					case "projects":
						Api.saveProject({
							id: null,
							clientId: app.selectedClient.id,
							name: trimmed,
							hourlyRateCents: null
						}).then(function(p) {
							if (app.activeTimer == null) {
								app.selectedProject = p;
								app.selectedActivity = null;
								app.saveSelection();
								reload();
							} else {
								reload();
							}
						}).catchError(function(err) {
							app.error(app.t("settings.errorPrefix") + Std.string(err));
						});
					default:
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
						{ label: app.t("common.search"), onClick: openSearch }
					]);
				}
			}
		];

		reload();
		return new ScreenView(app.t(titleKey), content, actions, true);
	}
}
