package timelog;

import js.Browser;
import tauri.Bridge;
import timelog.data.Api;

class Main {

	static function main() {
		Browser.window.addEventListener("DOMContentLoaded", onReady);
	}

	static function onReady(_:js.html.Event):Void {
		if (!Bridge.isAvailable()) {
			setStatus("Tauri bridge not available (browser mode).");
			return;
		}
		Api.listClients(false).then(function(clients) {
			setStatus("Tauri bridge available. Clients: " + clients.length);
		}).catchError(function(err) {
			setStatus("Tauri bridge available. Database error: " + Std.string(err));
		});
	}

	static function setStatus(text:String):Void {
		var el = Browser.document.getElementById("bridge-status");
		if (el != null) {
			el.textContent = text;
		}
	}
}
