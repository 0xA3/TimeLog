package tauri;

/**
 * Minimal bridge over the Tauri v2 global API (`window.__TAURI__`, enabled via
 * `app.withGlobalTauri: true` in tauri.conf.json). Provides `core.invoke` for
 * commands. When running outside Tauri (plain browser / VSCode debug), calls
 * resolve to a rejected promise so the UI can fall back to local behaviour.
 */
class Bridge {
	static var available(get, never):Bool;
	static function get_available():Bool {
		return untyped js.Syntax.code("typeof window !== 'undefined' && window.__TAURI__ != null");
	}

	public static function invoke<T>(cmd:String, ?args:Dynamic):js.lib.Promise<T> {
		if (!available) {
			return js.lib.Promise.reject("Tauri not available");
		}
		var promise:js.lib.Promise<T> = untyped js.Syntax.code("window.__TAURI__.core.invoke")(cmd, args);
		return promise.catchError(function(err:Dynamic):Dynamic {
			if (cmd != "log_error") {
				logError(cmd + ": " + Std.string(err));
			}
			return js.lib.Promise.reject(err);
		});
	}

	public static function logError(message:String):Void {
		if (!available) return;
		try {
			untyped js.Syntax.code("window.__TAURI__.core.invoke({0}, { message: {1} }).catch(function() {})", "log_error", message);
		} catch (e:Dynamic) {}
	}

	public static function isAvailable():Bool {
		return available;
	}

	public static function listen(event:String, handler:Dynamic->Void):Void {
		if (!available) return;
		var callback:Dynamic = function(e:Dynamic) {
			handler(e.payload);
		};
		js.Syntax.code("window.__TAURI__.event.listen({0}, {1})", event, callback);
	}

	/**
	 * Closes the main window (and with it the app). Requires the
	 * `core:window:allow-close` capability. No-op outside Tauri.
	 */
	public static function quit():Void {
		if (!available) return;
		untyped js.Syntax.code("window.__TAURI__.window.getCurrentWindow().close()");
	}
}
