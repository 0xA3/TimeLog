package timelog;

import js.Browser;
import tauri.Bridge;

class Main {

	static function main() {
		Browser.window.addEventListener("DOMContentLoaded", onReady);
	}

	static function onReady(_:js.html.Event):Void {
		Browser.window.addEventListener("error", function(e:js.html.ErrorEvent) {
			var message = "Uncaught JS error: " + e.message;
			if (e.filename != null) {
				message += " (" + e.filename + ":" + e.lineno + ":" + e.colno + ")";
			}
			Bridge.logError(message);
		});
		Browser.window.addEventListener("unhandledrejection", function(e:Dynamic) {
			Bridge.logError("Unhandled promise rejection: " + Std.string(Reflect.field(e, "reason")));
		});
		var root = Browser.document.getElementById("app");
		if (root == null) {
			root = Browser.document.createElement("div");
			root.id = "app";
			Browser.document.body.appendChild(root);
		}
		var app = new App(cast root);
		app.start();
	}
}
