package timelog.util;

import timelog.model.Models.Settings;
using StringTools;

class Format {

	public static function pad2(n:Int):String {
		return n < 10 ? "0" + n : Std.string(n);
	}

	public static function duration(ms:Float, settings:Settings):String {
		if (ms < 0) {
			ms = 0;
		}
		if (settings.durationFormat == "decimalHours") {
			var hours = ms / 3600000.0;
			var s:String = js.Syntax.code("{0}.toFixed(2)", hours);
			if (settings.decimalSeparator == "comma") {
				s = s.split(".").join(",");
			}
			return s;
		}
		var totalMinutes = Math.floor(ms / 60000.0);
		var h = Math.floor(totalMinutes / 60);
		var m = Std.int(totalMinutes % 60);
		return pad2(h) + ":" + pad2(m);
	}

	public static function time(ms:Float, settings:Settings):String {
		var d = new js.lib.Date(ms);
		var h = d.getHours();
		var m = d.getMinutes();
		if (settings.timeFormat == "h12") {
			var am = h < 12;
			var hh = h % 12;
			if (hh == 0) {
				hh = 12;
			}
			return hh + ":" + pad2(m) + (am ? " AM" : " PM");
		}
		return pad2(h) + ":" + pad2(m);
	}

	public static function timeInputValue(ms:Float):String {
		var d = new js.lib.Date(ms);
		return pad2(d.getHours()) + ":" + pad2(d.getMinutes());
	}

	public static function date(ms:Float, settings:Settings):String {
		var d = new js.lib.Date(ms);
		var sep = switch (settings.dateSeparator) {
			case "hyphen": "-";
			case "slash": "/";
			default: ".";
		};
		if (settings.dateFormat == "extended") {
			var months = ["January", "February", "March", "April", "May", "June", "July", "August", "September", "October", "November", "December"];
			return pad2(d.getDate()) + " " + months[d.getMonth()] + " " + d.getFullYear();
		}
		return pad2(d.getDate()) + sep + pad2(d.getMonth() + 1) + sep + d.getFullYear();
	}

	public static function nowMs():Float {
		return new js.lib.Date().getTime();
	}

	public static function rateInput(cents:Null<Int>, settings:Settings):String {
		if (cents == null) {
			return "";
		}
		var s:String = js.Syntax.code("{0}.toFixed(2)", cents / 100.0);
		if (settings.decimalSeparator == "comma") {
			s = s.split(".").join(",");
		}
		return s;
	}

	/**
	 * Parses an hourly rate input into cents. Returns null for empty input
	 * and -1 for invalid or negative input.
	 */
	public static function parseRateCents(text:String):Null<Int> {
		var t = text.trim();
		if (t == "") {
			return null;
		}
		t = t.split(",").join(".");
		var re = new EReg("^[0-9]+(\\.[0-9]+)?$", "");
		if (!re.match(t)) {
			return -1;
		}
		var f = Std.parseFloat(t);
		if (f != f || f < 0) {
			return -1;
		}
		return Math.round(f * 100);
	}
}
