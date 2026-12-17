package timelog.screens;

import js.html.Element;
import tauri.Bridge;
import timelog.App;
import timelog.data.Api;
import timelog.model.Models.Settings;
import timelog.model.Models.WifiInfo;
import timelog.ui.Action;
import timelog.ui.Components;
import timelog.ui.Dom;
import timelog.ui.ScreenView;
using StringTools;

class WifiScreen {

	static function copySettings(s:Settings):Settings {
		return cast Reflect.copy(s);
	}

	public static function build(app:App):ScreenView {
		var content = Dom.div("screen-pad");
		var urlBox:Element = null;
		var statusEl:Element = null;

		function showError(err:Dynamic):Void {
			app.toast(app.t("settings.errorPrefix") + Std.string(err));
		}

		function copyUrl(url:String):Void {
			js.Syntax.code("(function(u){ if (navigator.clipboard && navigator.clipboard.writeText) { navigator.clipboard.writeText(u); } })({0})", url);
			app.toast(app.t("wifi.urlCopied"));
		}

		function updateStatus(status:WifiInfo):Void {
			var running = status != null && status.running;
			if (urlBox != null) {
				urlBox.textContent = running ? status.url : "—";
			}
			if (statusEl != null) {
				statusEl.textContent = app.t(running ? "wifi.running" : "wifi.inactive");
			}
		}

		function loadStatus():Void {
			if (!Bridge.isAvailable()) {
				updateStatus(null);
				return;
			}
			Api.getWifiStatus().then(function(st) {
				updateStatus(st);
			}).catchError(function(err) {
				updateStatus(null);
			});
		}

		function saveWifiSettings(next:Settings):Void {
			if (Bridge.isAvailable()) {
				Api.stopWifiTransfer().then(function(_) {
					app.updateSettings(next);
				}).catchError(function(err) {
					app.updateSettings(next);
				});
			} else {
				app.updateSettings(next);
			}
		}

		content.appendChild(Dom.div("field-label", app.t("wifi.password")));
		var passwordBox = Dom.div("entry-box", app.settings.wifiPassword == "" ? "" : "••••••");
		passwordBox.addEventListener("click", function(e) {
			Components.inputDialog(app, app.t("wifi.password"), app.settings.wifiPassword, function(text) {
				var next = copySettings(app.settings);
				next.wifiPassword = text;
				saveWifiSettings(next);
			});
		});
		content.appendChild(passwordBox);

		content.appendChild(Dom.div("field-label", app.t("wifi.port")));
		var portBox = Dom.div("entry-box", Std.string(app.settings.wifiPort));
		portBox.addEventListener("click", function(e) {
			Components.inputDialog(app, app.t("wifi.port"), Std.string(app.settings.wifiPort), function(text) {
				var trimmed = text.trim();
				var re = new EReg("^[0-9]{4,5}$", "");
				var port = Std.parseInt(trimmed);
				if (!re.match(trimmed) || port == null || port < 1000 || port > 65535) {
					app.toast(app.t("wifi.invalidPort"));
					return;
				}
				var next = copySettings(app.settings);
				next.wifiPort = port;
				saveWifiSettings(next);
			});
		});
		content.appendChild(portBox);

		content.appendChild(Dom.div("field-label", app.t("wifi.url")));
		urlBox = Dom.div("entry-box", "—");
		urlBox.addEventListener("click", function(e) {
			if (!Bridge.isAvailable()) {
				return;
			}
			Api.getWifiStatus().then(function(st) {
				if (st.running && st.url != "") {
					copyUrl(st.url);
				} else {
					app.toast(app.t("wifi.startFirst"));
				}
			}).catchError(showError);
		});
		content.appendChild(urlBox);

		statusEl = Dom.div("placeholder-note", app.t("wifi.inactive"));
		content.appendChild(statusEl);

		content.appendChild(Dom.div("field-label", app.t("wifi.share")));
		var shareBox = Dom.div("entry-box", app.t("wifi.share"));
		shareBox.addEventListener("click", function(e) {
			if (!Bridge.isAvailable()) {
				app.toast(app.t("main.noBackend"));
				return;
			}
			Api.getWifiStatus().then(function(st) {
				if (!st.running) {
					app.toast(app.t("wifi.startFirst"));
					return;
				}
				Components.menuSheet(app, app.t("wifi.share"), [
					{ label: app.t("wifi.copyUrl"), onClick: function() copyUrl(st.url) }
				]);
			}).catchError(showError);
		});
		content.appendChild(shareBox);

		function toggleConnection():Void {
			if (!Bridge.isAvailable()) {
				app.toast(app.t("main.noBackend"));
				return;
			}
			Api.getWifiStatus().then(function(st) {
				if (st.running) {
					Api.stopWifiTransfer().then(function(_) {
						app.toast(app.t("wifi.disconnected"));
						app.render();
					}).catchError(showError);
				} else {
					var port = app.settings.wifiPort;
					if (port < 1000 || port > 65535) {
						app.toast(app.t("wifi.invalidPort"));
						return;
					}
					Api.startWifiTransfer(port, app.settings.wifiPassword).then(function(info) {
						app.toast(app.t("wifi.connected"));
						app.render();
					}).catchError(showError);
				}
			}).catchError(showError);
		}

		function resetWifi():Void {
			var next = copySettings(app.settings);
			next.wifiPassword = "";
			next.wifiPort = 8080;
			if (Bridge.isAvailable()) {
				Api.stopWifiTransfer().then(function(_) {
					app.updateSettings(next);
					app.toast(app.t("settings.resetDone"));
				}).catchError(function(err) {
					app.updateSettings(next);
				});
			} else {
				app.updateSettings(next);
			}
		}

		var actions:Array<Action> = [
			{
				icon: "more",
				title: app.t("screen.wifi"),
				onClick: function() {
					Components.menuSheet(app, app.t("screen.wifi"), [
						{ label: app.t("wifi.connect"), onClick: toggleConnection },
						{ label: app.t("common.reset"), onClick: resetWifi }
					]);
				}
			}
		];

		loadStatus();
		return new ScreenView(app.t("screen.wifi"), content, actions, true);
	}
}
