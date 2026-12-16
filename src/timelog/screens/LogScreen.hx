package timelog.screens;

import timelog.ui.Action;

import timelog.App;
import timelog.ui.Components;
import timelog.ui.Dom;
import timelog.ui.ScreenView;

class LogScreen {

	public static function build(app:App):ScreenView {
		var content = Dom.div("");
		content.appendChild(Dom.div("empty-list", app.t("common.noEntries")));
		content.appendChild(Dom.div("placeholder-note", app.t("common.placeholder")));

		var actions:Array<Action> = [
			{
				icon: "add",
				title: app.t("log.add"),
				onClick: function() app.navigate("entry", { mode: "add" })
			},
			{
				icon: "more",
				title: app.t("common.select"),
				onClick: function() {
					Components.menuSheet(app, app.t("screen.log"), [
						{ label: app.t("log.filter"), onClick: function() app.navigate("filter") },
						{ label: app.t("log.statistics"), onClick: function() app.navigate("statistics") },
						{ label: app.t("log.sort"), onClick: function() Components.notImplemented(app) },
						{ label: app.t("log.round"), onClick: function() Components.notImplemented(app) },
						{ label: app.t("log.import"), onClick: function() Components.notImplemented(app) },
						{ label: app.t("log.export"), onClick: function() app.navigate("export") },
						{ label: app.t("common.delete"), onClick: function() Components.notImplemented(app) }
					]);
				}
			}
		];

		var footer = Dom.div("log-footer");
		var cols = Dom.div("log-footer-cols");

		var entriesCell = Dom.div("log-footer-cell");
		entriesCell.appendChild(Dom.div("label", app.t("log.entries")));
		entriesCell.appendChild(Dom.div("value", "0"));
		cols.appendChild(entriesCell);

		var durationCell = Dom.div("log-footer-cell");
		durationCell.appendChild(Dom.div("label", app.t("log.duration")));
		durationCell.appendChild(Dom.div("value", "0:00"));
		cols.appendChild(durationCell);

		footer.appendChild(cols);

		return new ScreenView(app.t("screen.log"), content, actions, true, footer);
	}
}
