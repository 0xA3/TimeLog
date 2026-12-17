package timelog.util;

import timelog.App;
import timelog.data.Api;
import timelog.model.Models.Activity;
import timelog.model.Models.Client;
import timelog.model.Models.Entry;
import timelog.model.Models.Project;
import timelog.model.Models.Settings;
import timelog.model.Models.Tag;
using StringTools;

typedef ImportCtx = {
	var app:App;
	var settings:Settings;
	var iDateFrom:Int;
	var iTimeFrom:Int;
	var iDateTo:Int;
	var iTimeTo:Int;
	var iPause:Int;
	var iHourlyRate:Int;
	var iClient:Int;
	var iProject:Int;
	var iActivity:Int;
	var iNotes:Int;
	var iKeywords:Int;
	var clients:Array<Client>;
	var projects:Array<Project>;
	var activities:Array<Activity>;
	var tags:Array<Tag>;
	var entries:Array<Entry>;
	var imported:Int;
	var skipped:Int;
}

class CsvImport {

	public static function parseCsv(text:String):Array<Array<String>> {
		if (text != null && text.length > 0 && text.charCodeAt(0) == 0xFEFF) {
			text = text.substr(1);
		}
		var rows:Array<Array<String>> = [];
		var row:Array<String> = [];
		var field = new StringBuf();
		var inQuotes = false;
		var i = 0;
		while (i < text.length) {
			var c = text.charAt(i);
			if (inQuotes) {
				if (c == '"') {
					if (i + 1 < text.length && text.charAt(i + 1) == '"') {
						field.add('"');
						i += 2;
						continue;
					}
					inQuotes = false;
					i++;
					continue;
				}
				field.add(c);
				i++;
				continue;
			}
			if (c == '"') {
				inQuotes = true;
				i++;
				continue;
			}
			if (c == ",") {
				row.push(field.toString());
				field = new StringBuf();
				i++;
				continue;
			}
			if (c == "\r") {
				if (i + 1 < text.length && text.charAt(i + 1) == "\n") {
					i++;
				}
				row.push(field.toString());
				field = new StringBuf();
				rows.push(row);
				row = [];
				i++;
				continue;
			}
			if (c == "\n") {
				row.push(field.toString());
				field = new StringBuf();
				rows.push(row);
				row = [];
				i++;
				continue;
			}
			field.add(c);
			i++;
		}
		if (field.toString().length > 0 || row.length > 0) {
			row.push(field.toString());
			rows.push(row);
		}
		return rows;
	}

	static function norm(s:String):String {
		return s == null ? "" : s.trim().toLowerCase();
	}

	static function cell(row:Array<String>, index:Int):String {
		return (index >= 0 && index < row.length) ? row[index].trim() : "";
	}

	static function isBlankRow(row:Array<String>):Bool {
		for (c in row) {
			if (c.trim() != "") {
				return false;
			}
		}
		return true;
	}

	static function parseDateCell(s:String, pattern:String):Null<Float> {
		var trimmed = s.trim();
		if (trimmed == "") {
			return null;
		}
		var p = pattern != null && pattern != "" ? pattern : "dd.MM.yyyy";
		var sep = p.indexOf(".") >= 0 ? "." : (p.indexOf("/") >= 0 ? "/" : "-");
		var pParts = p.split(sep);
		var dParts = trimmed.split(sep);
		if (dParts.length != 3) {
			return null;
		}
		var y:Null<Int> = null;
		var mo:Null<Int> = null;
		var day:Null<Int> = null;
		for (i in 0...3) {
			var tok = pParts.length > i ? pParts[i].toLowerCase() : "";
			var val = Std.parseInt(dParts[i].trim());
			if (val == null) {
				return null;
			}
			if (tok.indexOf("yyyy") >= 0) {
				y = val;
			} else if (tok == "mm") {
				mo = val;
			} else if (tok == "dd") {
				day = val;
			}
		}
		if (y == null || mo == null || day == null) {
			return null;
		}
		var dt = new js.lib.Date(y, mo - 1, day);
		if (dt.getFullYear() != y || dt.getMonth() != mo - 1 || dt.getDate() != day) {
			return null;
		}
		return dt.getTime();
	}

	static function parseTimeCell(s:String):Null<Int> {
		var t = s.trim().toLowerCase();
		if (t == "") {
			return null;
		}
		var isAm = false;
		var isPm = false;
		if (t.endsWith("am")) {
			isAm = true;
			t = t.substr(0, t.length - 2).trim();
		} else if (t.endsWith("pm")) {
			isPm = true;
			t = t.substr(0, t.length - 2).trim();
		}
		var parts = t.split(":");
		if (parts.length < 2) {
			return null;
		}
		var h = Std.parseInt(parts[0]);
		var m = Std.parseInt(parts[1]);
		if (h == null || m == null) {
			return null;
		}
		if (isAm || isPm) {
			if (h < 1 || h > 12) {
				return null;
			}
			if (isPm && h < 12) {
				h += 12;
			}
			if (isAm && h == 12) {
				h = 0;
			}
		}
		if (h < 0 || h > 23 || m < 0 || m > 59) {
			return null;
		}
		return h * 60 + m;
	}

	static function parseDateTime(dateS:String, timeS:String, pattern:String):Null<Float> {
		var dateMs = parseDateCell(dateS, pattern);
		if (dateMs == null) {
			return null;
		}
		var minutes = parseTimeCell(timeS);
		if (minutes == null) {
			return null;
		}
		return dateMs + minutes * 60000.0;
	}

	static function isTruthy(s:String):Bool {
		var v = s.trim().toLowerCase();
		return v != "" && v != "0" && v != "false" && v != "no" && v != "nein" && v != "-";
	}

	static function splitKeywords(s:String):Array<String> {
		var v = s.trim();
		if (v == "") {
			return [];
		}
		var re = new EReg("[,;]+", "");
		var parts = re.split(v);
		var out:Array<String> = [];
		for (p in parts) {
			var t = p.trim();
			if (t != "") {
				out.push(t);
			}
		}
		return out;
	}

	static function ensureClient(ctx:ImportCtx, name:String, cb:Client->Void, onErr:Dynamic->Void):Void {
		var lower = name.toLowerCase();
		for (c in ctx.clients) {
			if (c.name.toLowerCase() == lower) {
				cb(c);
				return;
			}
		}
		Api.saveClient({ id: null, name: name }).then(function(c) {
			ctx.clients.push(c);
			cb(c);
		}).catchError(onErr);
	}

	static function ensureProject(ctx:ImportCtx, client:Client, name:String, rateCents:Null<Int>, cb:Project->Void, onErr:Dynamic->Void):Void {
		var lower = name.toLowerCase();
		for (p in ctx.projects) {
			if (p.clientId == client.id && p.name.toLowerCase() == lower) {
				cb(p);
				return;
			}
		}
		Api.saveProject({
			id: null,
			clientId: client.id,
			name: name,
			hourlyRateCents: rateCents
		}).then(function(p) {
			ctx.projects.push(p);
			cb(p);
		}).catchError(onErr);
	}

	static function ensureActivity(ctx:ImportCtx, project:Project, name:String, cb:Activity->Void, onErr:Dynamic->Void):Void {
		var lower = name.toLowerCase();
		for (a in ctx.activities) {
			if (a.name.toLowerCase() == lower) {
				var found = a;
				Api.addProjectActivity(project.id, found.id).then(function(a2:Activity) {
					cb(a2);
				}).catchError(onErr);
				return;
			}
		}
		Api.saveActivity({ id: null, projectId: project.id, name: name }).then(function(a) {
			ctx.activities.push(a);
			cb(a);
		}).catchError(onErr);
	}

	static function ensureTags(ctx:ImportCtx, names:Array<String>, index:Int, acc:Array<Int>, cb:Array<Int>->Void, onErr:Dynamic->Void):Void {
		if (index >= names.length) {
			cb(acc);
			return;
		}
		var name = names[index];
		var lower = name.toLowerCase();
		for (t in ctx.tags) {
			if (t.name.toLowerCase() == lower) {
				if (acc.indexOf(t.id) < 0) {
					acc.push(t.id);
				}
				ensureTags(ctx, names, index + 1, acc, cb, onErr);
				return;
			}
		}
		Api.saveTag({ id: null, name: name }).then(function(tag) {
			ctx.tags.push(tag);
			acc.push(tag.id);
			ensureTags(ctx, names, index + 1, acc, cb, onErr);
		}).catchError(onErr);
	}

	static function processRow(ctx:ImportCtx, row:Array<String>, done:Void->Void, onErr:Dynamic->Void):Void {
		var clientName = cell(row, ctx.iClient);
		var projectName = cell(row, ctx.iProject);
		var activityName = cell(row, ctx.iActivity);
		var dateFrom = cell(row, ctx.iDateFrom);
		var timeFrom = cell(row, ctx.iTimeFrom);
		var dateTo = cell(row, ctx.iDateTo);
		var timeTo = cell(row, ctx.iTimeTo);
		var startMs = parseDateTime(dateFrom, timeFrom, ctx.settings.exportDateFormat);
		if (startMs == null) {
			ctx.skipped++;
			done();
			return;
		}
		var endMs = parseDateTime(dateTo, timeTo, ctx.settings.exportDateFormat);
		if (endMs == null) {
			var minsFrom = parseTimeCell(timeFrom);
			var minsTo = parseTimeCell(timeTo);
			if (minsFrom == null || minsTo == null) {
				ctx.skipped++;
				done();
				return;
			}
			var d = new js.lib.Date(startMs);
			if (minsTo < minsFrom) {
				d.setDate(d.getDate() + 1);
			}
			endMs = d.getTime() + minsTo * 60000.0;
		}
		if (clientName == "" || projectName == "" || activityName == ""
			|| endMs < startMs) {
			ctx.skipped++;
			done();
			return;
		}
		var start:Float = startMs;
		var end:Float = endMs;
		var notes = cell(row, ctx.iNotes);
		var keywords = cell(row, ctx.iKeywords);
		var isPause = isTruthy(cell(row, ctx.iPause)) || activityName.toLowerCase() == "pause";
		var rateCents = Format.parseRateCents(cell(row, ctx.iHourlyRate));
		if (rateCents == -1) {
			rateCents = null;
		}

		ensureClient(ctx, clientName, function(client) {
			ensureProject(ctx, client, projectName, rateCents, function(project) {
				ensureActivity(ctx, project, activityName, function(activity) {
					var tagNames = splitKeywords(keywords);
					ensureTags(ctx, tagNames, 0, [], function(tagIds) {
						var duplicate = false;
						for (e in ctx.entries) {
							if (e.projectId == project.id
								&& e.activityId == activity.id
								&& Math.floor(e.startMs / 60000.0) == Math.floor(start / 60000.0)
								&& Math.floor(e.endMs / 60000.0) == Math.floor(end / 60000.0)
								&& e.isPause == isPause) {
								duplicate = true;
								break;
							}
						}
						if (duplicate) {
							ctx.skipped++;
							done();
							return;
						}
						Api.saveEntry({
							id: null,
							projectId: project.id,
							activityId: activity.id,
							startMs: start,
							endMs: end,
							notes: notes,
							isPause: isPause,
							tagIds: tagIds
						}).then(function(entry) {
							ctx.entries.push(entry);
							ctx.imported++;
							done();
						}).catchError(onErr);
					}, onErr);
				}, onErr);
			}, onErr);
		}, onErr);
	}

	public static function importCsv(app:App, text:String, onDone:Int->Int->Void, onError:String->Void):Void {
		var rows = parseCsv(text);
		if (rows.length == 0) {
			onError(app.t("log.importEmpty"));
			return;
		}
		var headers = [for (h in rows[0]) norm(h)];
		function idx(name:String):Int {
			return headers.indexOf(name.toLowerCase());
		}
		var required = ["Date from", "Time from", "Time to", "Pause", "Hourly rate", "Client", "Project", "Activity"];
		var missing = [for (r in required) if (idx(r) < 0) r];
		if (missing.length > 0) {
			onError(app.t("log.importMissing").split("{cols}").join(missing.join(", ")));
			return;
		}
		if (rows.length == 1) {
			onDone(0, 0);
			return;
		}

		var ctx:ImportCtx = {
			app: app,
			settings: app.settings,
			iDateFrom: idx("Date from"),
			iTimeFrom: idx("Time from"),
			iDateTo: idx("Date to"),
			iTimeTo: idx("Time to"),
			iPause: idx("Pause"),
			iHourlyRate: idx("Hourly rate"),
			iClient: idx("Client"),
			iProject: idx("Project"),
			iActivity: idx("Activity"),
			iNotes: idx("Notes"),
			iKeywords: idx("Keywords"),
			clients: [],
			projects: [],
			activities: [],
			tags: [],
			entries: [],
			imported: 0,
			skipped: 0
		};

		var pending = 5;
		var failed = false;

		function fail(err:Dynamic):Void {
			if (failed) {
				return;
			}
			failed = true;
			onError(app.t("settings.errorPrefix") + Std.string(err));
		}

		function loaded():Void {
			pending--;
			if (pending > 0 || failed) {
				return;
			}
			var rowIndex = 1;
			var next:Void->Void = null;
			next = function():Void {
				while (rowIndex < rows.length && isBlankRow(rows[rowIndex])) {
					rowIndex++;
				}
				if (rowIndex >= rows.length) {
					onDone(ctx.imported, ctx.skipped);
					return;
				}
				var row = rows[rowIndex];
				rowIndex++;
				processRow(ctx, row, next, function(err) {
					ctx.skipped++;
					next();
				});
			};
			next();
		}

		Api.listClients(true).then(function(l) { ctx.clients = l; loaded(); }).catchError(fail);
		Api.listAllProjects(true).then(function(l) { ctx.projects = l; loaded(); }).catchError(fail);
		Api.listAllActivities().then(function(l) { ctx.activities = l; loaded(); }).catchError(fail);
		Api.listTags().then(function(l) { ctx.tags = l; loaded(); }).catchError(fail);
		Api.listEntries().then(function(l) { ctx.entries = l; loaded(); }).catchError(fail);
	}
}
