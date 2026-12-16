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
				row.addEventListener("click", function(e) toggle(item.id));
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
				app.toast(app.t("settings.errorPrefix") + Std.string(err));
				Dom.clear(content);
				content.appendChild(Dom.div("empty-list", app.t("tags.empty")));
			});
		}

		function addTag():Void {
			if (!Bridge.isAvailable()) {
				app.toast(app.t("main.noBackend"));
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
					app.toast(app.t("settings.errorPrefix") + Std.string(err));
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
						},
						{ label: app.t("common.edit"), onClick: function() Components.notImplemented(app) },
						{ label: app.t("common.delete"), onClick: function() Components.notImplemented(app) }
					]);
				}
			}
		];

		load();
		return new ScreenView(app.t("screen.tags"), content, actions, true);
	}
}
