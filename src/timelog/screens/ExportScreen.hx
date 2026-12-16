package timelog.screens;

import timelog.ui.Action;

import timelog.App;
import timelog.ui.Components;
import timelog.ui.Dom;
import timelog.ui.ScreenView;

class ExportScreen {

	public static function build(app:App):ScreenView {
		var content = Dom.div("screen-pad");
		content.appendChild(Dom.div("field-label", app.t("export.filename")));
		var fileBox = Dom.div("entry-box", "export");
		fileBox.addEventListener("click", function(e) Components.notImplemented(app));
		content.appendChild(fileBox);

		function addRow(labelKey:String, value:String):Void {
			var row = Dom.div("settings-row");
			row.appendChild(Dom.div("settings-row-label", app.t(labelKey)));
			row.appendChild(Dom.div("settings-row-value", value));
			row.addEventListener("click", function(e) Components.notImplemented(app));
			content.appendChild(row);
		}

		addRow("export.data", "â€”");
		addRow("export.format", "CSV");
		addRow("export.action", "â€”");

		content.appendChild(Dom.div("placeholder-note", app.t("common.placeholder")));

		var actions:Array<Action> = [
			{ icon: "check", title: app.t("common.ok"), onClick: function() Components.notImplemented(app) }
		];

		return new ScreenView(app.t("screen.export"), content, actions, true);
	}
}
