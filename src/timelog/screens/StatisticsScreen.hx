package timelog.screens;

import timelog.ui.Action;

import js.Browser;
import timelog.App;
import timelog.ui.Components;
import timelog.ui.Dom;
import timelog.ui.ScreenView;

class StatisticsScreen {

	public static function build(app:App):ScreenView {
		var content = Dom.div("stats-wrap");
		var year = new js.lib.Date().getFullYear();
		content.appendChild(Dom.div("placeholder-note", app.t("common.noEntries")));
		content.appendChild(Dom.div("placeholder-note", app.t("common.placeholder")));

		var footer = Dom.div("stats-footer");
		footer.appendChild(Dom.button("stats-nav", "âˆ’", function() Components.notImplemented(app)));
		footer.appendChild(Dom.div("year", Std.string(year)));
		footer.appendChild(Dom.button("stats-nav", "+", function() Components.notImplemented(app)));

		var actions:Array<Action> = [
			{ icon: "filter", title: app.t("log.filter"), onClick: function() app.navigate("filter") },
			{ icon: "help", title: app.t("screen.help"), onClick: function() app.navigate("help", { section: "statistics" }) }
		];

		return new ScreenView(app.t("screen.statistics"), content, actions, true, footer);
	}
}
