package timelog.util;

import timelog.model.Models.Entry;
import timelog.model.Models.LogFilter;

class LogCalc {

	public static function matchesFilter(e:Entry, f:LogFilter):Bool {
		if (f.clientIds.length > 0 && f.clientIds.indexOf(e.clientId) < 0) {
			return false;
		}
		if (f.projectIds.length > 0 && f.projectIds.indexOf(e.projectId) < 0) {
			return false;
		}
		if (f.activityIds.length > 0 && f.activityIds.indexOf(e.activityId) < 0) {
			return false;
		}
		if (f.tagIds.length > 0) {
			var has = false;
			for (t in e.tags) {
				if (f.tagIds.indexOf(t.id) >= 0) {
					has = true;
					break;
				}
			}
			if (!has) {
				return false;
			}
		}
		if (f.fromMs != null && e.startMs < f.fromMs) {
			return false;
		}
		if (f.toMs != null && e.startMs > f.toMs) {
			return false;
		}
		return true;
	}

	public static function applyFilter(entries:Array<Entry>, filter:LogFilter):Array<Entry> {
		return [for (e in entries) if (matchesFilter(e, filter)) e];
	}

	public static function roundTimestamp(ms:Float, minutes:Int):Float {
		if (minutes <= 0) {
			return ms;
		}
		var d = new js.lib.Date(ms);
		var dayStart = new js.lib.Date(d.getFullYear(), d.getMonth(), d.getDate()).getTime();
		var unit = minutes * 60 * 1000.0;
		var offset = ms - dayStart;
		return dayStart + Math.round(offset / unit) * unit;
	}

	public static function truncateMinute(ms:Float):Float {
		return Math.floor(ms / 60000.0) * 60000.0;
	}

	public static function effectiveStart(e:Entry, roundMinutes:Int):Float {
		return roundMinutes > 0 ? roundTimestamp(e.startMs, roundMinutes) : e.startMs;
	}

	public static function effectiveEnd(e:Entry, roundMinutes:Int):Float {
		return roundMinutes > 0 ? roundTimestamp(e.endMs, roundMinutes) : e.endMs;
	}

	public static function durationMs(e:Entry, roundMinutes:Int):Float {
		var d = effectiveEnd(e, roundMinutes) - effectiveStart(e, roundMinutes);
		return d < 0 ? 0 : d;
	}

	public static function turnoverCents(e:Entry, roundMinutes:Int):Float {
		if (e.isPause || e.hourlyRateCents == null) {
			return 0;
		}
		return e.hourlyRateCents * durationMs(e, roundMinutes) / 3600000.0;
	}

	public static function dayKey(ms:Float):String {
		var d = new js.lib.Date(ms);
		return d.getFullYear() + "-" + Format.pad2(d.getMonth() + 1) + "-" + Format.pad2(d.getDate());
	}

	public static function startOfDay(ms:Float):Float {
		var d = new js.lib.Date(ms);
		return new js.lib.Date(d.getFullYear(), d.getMonth(), d.getDate()).getTime();
	}

	public static function endOfDay(ms:Float):Float {
		var d = new js.lib.Date(ms);
		return new js.lib.Date(d.getFullYear(), d.getMonth(), d.getDate(), 23, 59, 59, 999).getTime();
	}
}
