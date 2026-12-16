package timelog.screens;

import timelog.ui.Action;

import timelog.App;
import timelog.ui.Components;
import timelog.ui.Dom;
import timelog.ui.ScreenView;

class FilemanagerScreen {

	public static function build(app:App):ScreenView {
		var content = Dom.div("");
		content.appendChild(Dom.div("empty-list", app.t("common.noEntries")));
		content.appendChild(Dom.div("placeholder-note", app.t("common.placeholder")));

		var actions:Array<Action> = [
			{
				icon: "more",
				title: app.t("screen.filemanager"),
				onClick: function() {
					Components.menuSheet(app, app.t("screen.filemanager"), [
						{ label: app.t("filemanager.show"), onClick: function() Components.notImplemented(app) },
						{ label: app.t("filemanager.send"), onClick: function() Components.notImplemented(app) },
						{ label: app.t("filemanager.rename"), onClick: function() Components.notImplemented(app) },
						{ label: app.t("common.delete"), onClick: function() Components.notImplemented(app) }
					]);
				}
			}
		];

		return new ScreenView(app.t("screen.filemanager"), content, actions, true);
	}
}
