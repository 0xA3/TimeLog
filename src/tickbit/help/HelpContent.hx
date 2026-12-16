package tickbit.help;

import tickbit.ui.Dom;
using StringTools;

typedef HelpSection = {
	var id:String;
	var title:String;
	var html:String;
}

class HelpContent {

	static var cached:Array<HelpSection> = null;

	public static function sections():Array<HelpSection> {
		if (cached == null) {
			cached = parse();
		}
		return cached;
	}

	public static function byId(id:String):Null<HelpSection> {
		for (s in sections()) {
			if (s.id == id) {
				return s;
			}
		}
		return null;
	}

	public static function slug(title:String):String {
		var s = title.toLowerCase();
		var buf = new StringBuf();
		var lastDash = false;
		for (i in 0...s.length) {
			var c = s.charAt(i);
			var isAlnum = (c >= "a" && c <= "z") || (c >= "0" && c <= "9");
			if (isAlnum) {
				buf.add(c);
				lastDash = false;
			} else if (!lastDash && buf.toString().length > 0) {
				buf.add("-");
				lastDash = true;
			}
		}
		var out = buf.toString();
		while (out.endsWith("-")) {
			out = out.substr(0, out.length - 1);
		}
		return out;
	}

	static function parse():Array<HelpSection> {
		var md = haxe.Resource.getString("help");
		var result:Array<HelpSection> = [];
		if (md == null) {
			return result;
		}
		var lines = md.replace("\r\n", "\n").split("\n");
		var currentTitle:Null<String> = null;
		var buf = new StringBuf();
		var flush = function() {
			if (currentTitle != null) {
				result.push({
					id: slug(currentTitle),
					title: currentTitle,
					html: markdownToHtml(buf.toString())
				});
			}
		};
		for (line in lines) {
			if (line.startsWith("## ")) {
				flush();
				var title = line.substr(3).trim();
				if (title == "Index") {
					currentTitle = null;
				} else {
					currentTitle = title;
					buf = new StringBuf();
				}
			} else if (currentTitle != null) {
				buf.add(line);
				buf.add("\n");
			}
		}
		flush();
		return result;
	}

	static function escapeHtml(s:String):String {
		return s.split("&").join("&amp;").split("<").join("&lt;").split(">").join("&gt;");
	}

	static function inlineMd(s:String):String {
		var out = escapeHtml(s);
		out = bold(out);
		return out;
	}

	static function bold(s:String):String {
		var result = new StringBuf();
		var i = 0;
		while (i < s.length) {
			var idx = s.indexOf("**", i);
			if (idx >= 0) {
				var end = s.indexOf("**", idx + 2);
				if (end >= 0) {
					result.add(s.substring(i, idx));
					result.add("<strong>" + s.substring(idx + 2, end) + "</strong>");
					i = end + 2;
					continue;
				}
			}
			result.add(s.substring(i));
			break;
		}
		return result.toString();
	}

	static function markdownToHtml(md:String):String {
		var lines = md.split("\n");
		var out = new StringBuf();
		var para = new StringBuf();
		var inList = false;
		var listBuf = new StringBuf();

		var flushPara = function() {
			var text = para.toString().trim();
			if (text.length > 0) {
				out.add("<p>" + inlineMd(text) + "</p>");
			}
			para = new StringBuf();
		};
		var flushList = function() {
			if (inList) {
				out.add("<ul>" + listBuf.toString() + "</ul>");
				listBuf = new StringBuf();
				inList = false;
			}
		};

		for (raw in lines) {
			var line = raw.replace("\t", " ").trim();
			if (line.length == 0) {
				flushPara();
				flushList();
			} else if (line == "---") {
				flushPara();
				flushList();
			} else if (line.startsWith("### ")) {
				flushPara();
				flushList();
				out.add("<h3>" + inlineMd(line.substr(4).trim()) + "</h3>");
			} else if (line.startsWith("#### ")) {
				flushPara();
				flushList();
				out.add("<h4>" + inlineMd(line.substr(5).trim()) + "</h4>");
			} else if (line.startsWith("## ")) {
				flushPara();
				flushList();
				out.add("<h2>" + inlineMd(line.substr(3).trim()) + "</h2>");
			} else if (line.startsWith("- ")) {
				flushPara();
				inList = true;
				listBuf.add("<li>" + inlineMd(line.substr(2).trim()) + "</li>");
			} else {
				flushList();
				if (para.toString().length > 0) {
					para.add(" ");
				}
				para.add(line);
			}
		}
		flushPara();
		flushList();
		return out.toString();
	}
}
