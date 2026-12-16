package tickbit.util;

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

	public static function dateInputValue(ms:Float):String {
		var d = new js.lib.Date(ms);
		return d.getFullYear() + "-" + pad2(d.getMonth() + 1) + "-" + pad2(d.getDate());
	}

	public static function parseDateInput(value:String, oldMs:Float):Null<Float> {
		var parts = value.split("-");
		if (parts.length != 3) {
			return null;
		}
		var y = Std.parseInt(parts[0]);
		var m = Std.parseInt(parts[1]);
		var day = Std.parseInt(parts[2]);
		if (y == null || m == null || day == null) {
			return null;
		}
		var old = new js.lib.Date(oldMs);
		var nd = new js.lib.Date(y, m - 1, day, old.getHours(), old.getMinutes(), old.getSeconds(), old.getMilliseconds());
		if (nd.getFullYear() != y || nd.getMonth() != m - 1 || nd.getDate() != day) {
			return null;
		}
		return nd.getTime();
	}

	public static function applyTimeInput(ms:Float, value:String):Null<Float> {
		var parts = value.split(":");
		if (parts.length < 2) {
			return null;
		}
		var hh = Std.parseInt(parts[0]);
		var mm = Std.parseInt(parts[1]);
		if (hh == null || mm == null || hh < 0 || hh > 23 || mm < 0 || mm > 59) {
			return null;
		}
		var d = new js.lib.Date(ms);
		js.Syntax.code("{0}.setHours({1}, {2}, 0, 0)", d, hh, mm);
		return d.getTime();
	}

	public static function durationInput(ms:Float, settings:Settings):String {
		if (ms < 0) {
			ms = 0;
		}
		if (settings.durationFormat == "decimalHours") {
			var s:String = js.Syntax.code("{0}.toFixed(2)", ms / 3600000.0);
			if (settings.decimalSeparator == "comma") {
				s = s.split(".").join(",");
			}
			return s;
		}
		var totalMin = Math.floor(ms / 60000.0);
		return Math.floor(totalMin / 60) + ":" + pad2(Std.int(totalMin % 60));
	}

	/**
	 * Parses a duration input ("H:MM" or decimal hours) into milliseconds.
	 * Returns -1 for invalid input.
	 */
	public static function parseDurationMs(text:String, settings:Settings):Float {
		var t = text.trim();
		if (t == "") {
			return -1;
		}
		if (t.indexOf(":") >= 0) {
			var parts = t.split(":");
			if (parts.length != 2) {
				return -1;
			}
			var h = Std.parseInt(parts[0]);
			var m = Std.parseInt(parts[1]);
			if (h == null || m == null || h < 0 || m < 0 || m > 59) {
				return -1;
			}
			return (h * 60 + m) * 60000.0;
		}
		var normalized = t.split(",").join(".");
		var re = new EReg("^[0-9]+(\\.[0-9]+)?$", "");
		if (!re.match(normalized)) {
			return -1;
		}
		var f = Std.parseFloat(normalized);
		if (f != f || f < 0) {
			return -1;
		}
		return Math.round(f * 3600000.0);
	}

	static function groupThousands(n:Int, sep:String):String {
		var s = Std.string(n);
		var out = "";
		var count = 0;
		var i = s.length - 1;
		while (i >= 0) {
			out = s.charAt(i) + out;
			count++;
			if (count % 3 == 0 && i > 0) {
				out = sep + out;
			}
			i--;
		}
		return out;
	}

	public static function money(cents:Float, settings:Settings):String {
		var negative = cents < 0;
		var absCents = Math.round(Math.abs(cents));
		var whole = Math.floor(absCents / 100);
		var frac = Std.int(absCents % 100);
		var decimalSep = settings.decimalSeparator == "comma" ? "," : ".";
		var thousandSep = settings.decimalSeparator == "comma" ? "." : ",";
		return (negative ? "-" : "") + groupThousands(whole, thousandSep) + decimalSep + pad2(frac);
	}

	public static function exportDate(ms:Float, pattern:String):String {
		var d = new js.lib.Date(ms);
		var p = pattern != null && pattern != "" ? pattern : "dd.MM.yyyy";
		var y = Std.string(d.getFullYear());
		var mo = pad2(d.getMonth() + 1);
		var day = pad2(d.getDate());
		return p.split("yyyy").join(y).split("MM").join(mo).split("dd").join(day);
	}

	public static function time24(ms:Float):String {
		var d = new js.lib.Date(ms);
		return pad2(d.getHours()) + ":" + pad2(d.getMinutes());
	}

	public static function moneyPlain(cents:Float, settings:Settings):String {
		var s:String = js.Syntax.code("{0}.toFixed(2)", cents / 100.0);
		if (settings.decimalSeparator == "comma") {
			s = s.split(".").join(",");
		}
		return s;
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
