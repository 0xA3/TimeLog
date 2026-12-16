package timelog;

import js.Browser;
import tauri.Bridge;

class Main {

	static function main() {
		Browser.window.addEventListener("DOMContentLoaded", onReady);
	}

	static function onReady(_:js.html.Event):Void {
		var el = Browser.document.getElementById("bridge-status");
		if (el != null) {
			el.textContent = Bridge.isAvailable() ? "Tauri bridge available." : "Tauri bridge not available (browser mode).";
		}
	}
}
