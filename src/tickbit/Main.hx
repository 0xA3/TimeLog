package tickbit;

import js.Browser;

class Main {

	static function main() {
		Browser.window.addEventListener("DOMContentLoaded", onReady);
	}

	static function onReady(_:js.html.Event):Void {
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
