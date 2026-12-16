package timelog.screens;

import timelog.ui.Action;

import timelog.App;
import timelog.ui.Components;
import timelog.ui.Dom;
import timelog.ui.ScreenView;

class WifiScreen {

	public static function build(app:App):ScreenView {
		var content = Dom.div("screen-pad");

		function addField(labelKey:String, value:String):Void {
			content.appendChild(Dom.div("field-label", app.t(labelKey)));
			var box = Dom.div("entry-box", value);
			box.addEventListener("click", function(e) Components.notImplemented(app));
			content.appendChild(box);
		}

		addField("wifi.password", "");
		addField("wifi.port", Std.string(app.settings.wifiPort));
		addField("wifi.url", "â€”");
		content.appendChild(Dom.div("field-label", app.t("wifi.share")));
		var share = Dom.div("entry-box", "");
		share.addEventListener("click", function(e) Components.notImplemented(app));
		content.appendChild(share);

		content.appendChild(Dom.div("placeholder-note", app.t("common.placeholder")));

		var actions:Array<Action> = [
			{
				icon: "more",
				title: app.t("screen.wifi"),
				onClick: function() {
					Components.menuSheet(app, app.t("screen.wifi"), [
						{ label: app.t("wifi.connect"), onClick: function() Components.notImplemented(app) },
						{ label: app.t("common.reset"), onClick: function() Components.notImplemented(app) }
					]);
				}
			}
		];

		return new ScreenView(app.t("screen.wifi"), content, actions, true);
	}
}
