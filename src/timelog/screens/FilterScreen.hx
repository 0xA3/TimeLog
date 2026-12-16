package timelog.screens;

import timelog.ui.Action;

import js.html.Element;

import timelog.App;
import timelog.ui.Components;
import timelog.ui.Dom;
import timelog.ui.Icons;
import timelog.ui.ScreenView;

class FilterScreen {

	public static function build(app:App):ScreenView {
		var content = Dom.div("screen-pad");

		function addFilterRow(labelKey:String, boxContent:Element, clearLabel:String):Void {
			content.appendChild(Dom.div("field-label", app.t(labelKey)));
			var row = Dom.div("filter-row");
			row.appendChild(boxContent);
			var clear = Dom.button("filter-clear", null, function() Components.notImplemented(app));
			clear.title = clearLabel;
			clear.appendChild(Icons.node("close"));
			row.appendChild(clear);
			content.appendChild(row);
		}

		function iconBox(icon:String):Element {
			var box = Dom.div("entry-box");
			box.appendChild(Icons.node(icon));
			return box;
		}

		addFilterRow("main.client", iconBox("person"), app.t("common.reset"));
		addFilterRow("main.project", iconBox("folder"), app.t("common.reset"));
		addFilterRow("main.activity", iconBox("edit"), app.t("common.reset"));
		addFilterRow("main.from", Dom.div("entry-box", "--.--.----"), app.t("common.reset"));
		addFilterRow("main.to", Dom.div("entry-box", ""), app.t("common.reset"));
		addFilterRow("main.tags", Dom.div("entry-box", ""), app.t("common.reset"));

		content.appendChild(Dom.div("placeholder-note", app.t("common.placeholder")));

		var actions:Array<Action> = [
			{ icon: "check", title: app.t("filter.ok"), onClick: function() Components.notImplemented(app) },
			{
				icon: "more",
				title: app.t("screen.filter"),
				onClick: function() {
					Components.menuSheet(app, app.t("screen.filter"), [
						{ label: app.t("filter.ok"), onClick: function() Components.notImplemented(app) },
						{ label: app.t("filter.reset"), onClick: function() Components.notImplemented(app) },
						{ label: app.t("filter.today"), onClick: function() Components.notImplemented(app) },
						{ label: app.t("filter.thisWeek"), onClick: function() Components.notImplemented(app) },
						{ label: app.t("filter.thisMonth"), onClick: function() Components.notImplemented(app) },
						{ label: app.t("filter.thisYear"), onClick: function() Components.notImplemented(app) }
					]);
				}
			}
		];

		return new ScreenView(app.t("screen.filter"), content, actions, true);
	}
}
