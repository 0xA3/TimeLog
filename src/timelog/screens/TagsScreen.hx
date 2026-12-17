package timelog.screens;

import tauri.Bridge;
import timelog.App;
import timelog.data.Api;
import timelog.model.Models.Tag;
import timelog.ui.Action;
import timelog.ui.Components;
import timelog.ui.Dom;
import timelog.ui.Icons;
import timelog.ui.ScreenView;
using StringTools;

class TagsScreen {

	public static function build(app:App, ?params:Dynamic):ScreenView {
		var content = Dom.div("");
		var allTags:Array<Tag> = [];
		var selected:Array<Int> = app.tagsInitial != null ? app.tagsInitial.copy() : [];
		var filterText:Null<String> = null;
		var render:Void->Void = null;

		function toggle(id:Int):Void {
			var idx = selected.indexOf(id);
			if (idx >= 0) {
				selected.splice(idx, 1);
			} else {
				selected.push(id);
			}
			render();
		}

		function editTag(t:Tag):Void {
			Components.inputDialog(app, app.t("tags.editTag"), t.name, function(name) {
				var trimmed = name.trim();
				if (trimmed == "" || trimmed == t.name) {
					return;
				}
				if (!Bridge.isAvailable()) {
					app.error(app.t("main.noBackend"));
					return;
				}
				Api.saveTag({ id: t.id, name: trimmed }).then(function(updated) {
					for (i in 0...allTags.length) {
						if (allTags[i].id == updated.id) {
							allTags[i] = updated;
						}
					}
					render();
				}).catchError(function(err) {
					app.error(app.t("settings.errorPrefix") + Std.string(err));
				});
			});
		}

		function deleteTag(t:Tag):Void {
			var message = app.t("tags.deleteConfirm").split("{name}").join(t.name);
			Components.confirmDialog(app, app.t("tags.deleteTag"), message, app.t("common.delete"), function() {
				if (!Bridge.isAvailable()) {
					app.error(app.t("main.noBackend"));
					return;
				}
				Api.deleteTag(t.id).then(function(_) {
					allTags = [for (x in allTags) if (x.id != t.id) x];
					selected = [for (id in selected) if (id != t.id) id];
					if (app.activeTimer != null) {
						app.activeTimer.tagIds = [for (id in app.activeTimer.tagIds) if (id != t.id) id];
						app.activeTimer.pausedTagIds = [for (id in app.activeTimer.pausedTagIds) if (id != t.id) id];
						app.saveTimer();
					}
					app.toast(app.t("lists.deleted"));
					render();
				}).catchError(function(err) {
					app.error(app.t("settings.errorPrefix") + Std.string(err));
				});
			});
		}

		function openTagMenu(x:Float, y:Float, t:Tag):Void {
			Components.contextMenu(app, x, y, [
				{ label: app.t("common.edit"), onClick: function() editTag(t) },
				{ label: app.t("common.delete"), onClick: function() deleteTag(t) }
			]);
		}

		render = function():Void {
			Dom.clear(content);
			var visible = allTags;
			if (filterText != null && filterText != "") {
				var needle = filterText;
				visible = [for (t in allTags) if (t.name.toLowerCase().indexOf(needle) >= 0) t];
			}
			if (visible.length == 0) {
				content.appendChild(Dom.div("empty-list", filterText != null ? app.t("common.noEntries") : app.t("tags.empty")));
			}
			for (t in visible) {
				var item = t;
				var isSel = selected.indexOf(item.id) >= 0;
				var row = Dom.div("list-row" + (isSel ? " selected" : ""));
				row.appendChild(Dom.span(null, item.name));
				if (isSel) {
					var chk = Dom.span("row-check");
					chk.appendChild(Icons.node("check"));
					row.appendChild(chk);
				}
				Dom.onLongPress(row, function(px, py) openTagMenu(px, py, item), function() toggle(item.id));
				content.appendChild(row);
			}
		};

		function load():Void {
			Dom.clear(content);
			if (!Bridge.isAvailable()) {
				content.appendChild(Dom.div("empty-list", app.t("main.noBackend")));
				return;
			}
			content.appendChild(Dom.div("empty-list", app.t("lists.loading")));
			Api.listTags().then(function(tags) {
				allTags = tags;
				render();
			}).catchError(function(err) {
				app.error(app.t("settings.errorPrefix") + Std.string(err));
				Dom.clear(content);
				content.appendChild(Dom.div("empty-list", app.t("tags.empty")));
			});
		}

		function addTag():Void {
			if (!Bridge.isAvailable()) {
				app.error(app.t("main.noBackend"));
				return;
			}
			Components.inputDialog(app, app.t("tags.newTag"), "", function(name) {
				var trimmed = name.trim();
				if (trimmed == "") {
					return;
				}
				Api.saveTag({ id: null, name: trimmed }).then(function(tag) {
					allTags.push(tag);
					selected.push(tag.id);
					render();
				}).catchError(function(err) {
					app.error(app.t("settings.errorPrefix") + Std.string(err));
				});
			});
		}

		function search():Void {
			Components.inputDialog(app, app.t("common.search"), filterText != null ? filterText : "", function(text) {
				var trimmed = text.trim();
				filterText = trimmed == "" ? null : trimmed.toLowerCase();
				render();
			});
		}

		function ok():Void {
			var result = selected.copy();
			if (app.tagsCallback != null) {
				app.onTagsSelected(result);
			}
			app.back();
		}

		var actions:Array<Action> = [
			{ icon: "check", title: app.t("common.ok"), onClick: ok },
			{
				icon: "more",
				title: app.t("screen.tags"),
				onClick: function() {
					Components.menuSheet(app, app.t("screen.tags"), [
						{ label: app.t("common.ok"), onClick: ok },
						{ label: app.t("tags.add"), onClick: addTag },
						{ label: app.t("common.search"), onClick: search },
						{
							label: app.t("tags.selectAll"),
							onClick: function() {
								selected = [for (t in allTags) t.id];
								render();
							}
						},
						{
							label: app.t("tags.deselectAll"),
							onClick: function() {
								selected = [];
								render();
							}
						}
					]);
				}
			}
		];

		load();
		return new ScreenView(app.t("screen.tags"), content, actions, true);
	}
}
