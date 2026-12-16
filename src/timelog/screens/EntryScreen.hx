package timelog.screens;

import timelog.ui.Action;

import js.html.TextAreaElement;
import timelog.App;
import timelog.ui.Components;
import timelog.ui.Dom;
import timelog.ui.ScreenView;

class EntryScreen {

	public static function build(app:App, ?params:Dynamic):ScreenView {
		var mode:String = params != null ? Reflect.field(params, "mode") : null;
		var isEdit = mode == "edit";
		var content = Dom.div("screen-pad");

		function addButtonField(labelKey:String, icon:String, valueKey:String, route:String):Void {
			content.appendChild(Dom.div("field-label", app.t(labelKey)));
			content.appendChild(Components.primaryButton(icon, app.t(valueKey), function() app.navigate(route, { mode: isEdit ? "edit" : "add" })));
		}

		addButtonField("main.client", "person", "main.selectClient", "clients");
		addButtonField("main.project", "folder", "main.selectProject", "projects");
		addButtonField("main.activity", "edit", "main.selectActivity", "activities");

		function addDateRow(labelKey:String):Void {
			content.appendChild(Dom.div("field-label", app.t(labelKey)));
			var grid = Dom.div("entry-grid-2");
			var dateBox = Dom.div("entry-box", "--.--.----");
			dateBox.addEventListener("click", function(e) Components.notImplemented(app));
			var timeBox = Dom.div("entry-box", "--:--");
			timeBox.addEventListener("click", function(e) Components.notImplemented(app));
			grid.appendChild(dateBox);
			grid.appendChild(timeBox);
			content.appendChild(grid);
		}

		addDateRow("main.from");
		addDateRow("main.to");

		var grid3 = Dom.div("entry-grid-3");
		grid3.style.marginTop = "10px";

		function addSmallField(labelKey:String, value:String, readonly:Bool):Void {
			var cell = Dom.div("");
			cell.appendChild(Dom.div("field-label", app.t(labelKey)));
			var box = Dom.div("entry-box" + (readonly ? " readonly" : ""), value);
			if (!readonly) {
				box.addEventListener("click", function(e) Components.notImplemented(app));
			}
			cell.appendChild(box);
			grid3.appendChild(cell);
		}

		addSmallField("main.duration", "0:00", false);
		addSmallField("main.hourlyRate", "", false);
		addSmallField("main.turnover", "", true);
		content.appendChild(grid3);

		content.appendChild(Dom.div("field-label", app.t("main.tags")));
		var tagsBox = Dom.div("entry-box", "");
		tagsBox.addEventListener("click", function(e) app.navigate("tags", { mode: isEdit ? "edit" : "add" }));
		content.appendChild(tagsBox);

		content.appendChild(Dom.div("field-label", app.t("main.notes")));
		var notes = cast(Dom.el("textarea", "entry-notes"), TextAreaElement);
		notes.value = "";
		content.appendChild(notes);

		content.appendChild(Dom.div("placeholder-note", app.t("common.placeholder")));

		var actions:Array<Action> = [
			{ icon: "check", title: app.t("common.ok"), onClick: function() Components.notImplemented(app) },
			{ icon: "help", title: app.t("screen.help"), onClick: function() app.navigate("help", { section: null }) }
		];

		return new ScreenView(app.t(isEdit ? "screen.entryEdit" : "screen.entry"), content, actions, true);
	}
}
