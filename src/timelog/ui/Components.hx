package timelog.ui;

import js.html.Element;

import js.Browser;
import timelog.App;

typedef DialogButton = {
	label:String,
	onClick:Void->Void
}

typedef ChoiceOption = {
	label:String,
	value:String
}

typedef MenuEntry = {
	label:String,
	onClick:Void->Void,
	?icon:String
}

typedef PickItem = {
	id:Int,
	label:String
}

class Components {

	public static function primaryButton(icon:String, label:String, onClick:Void->Void, extraClass:String = ""):Element {
		var b = Dom.button("primary-btn " + extraClass, null, onClick);
		if (icon != null && icon != "") {
			var ic = Dom.span("btn-icon");
			ic.appendChild(Icons.node(icon));
			b.appendChild(ic);
		}
		var lab = Dom.span("btn-label", label);
		b.appendChild(lab);
		if (icon == null || icon == "") {
			b.classList.add("no-icon");
		}
		return b;
	}

	public static function secondaryButton(label:String, onClick:Void->Void, extraClass:String = ""):Element {
		return Dom.button("secondary-btn" + (extraClass != "" ? " " + extraClass : ""), label, onClick);
	}

	public static function switchEl(on:Bool, onChange:Bool->Void):Element {
		var sw = Dom.div("switch" + (on ? " on" : ""));
		sw.addEventListener("click", function(e) {
			e.stopPropagation();
			onChange(!on);
		});
		return sw;
	}

	public static function closeDialogs(app:App):Void {
		var overlays = app.root.querySelectorAll(".dialog-overlay");
		for (i in 0...overlays.length) {
			var el = overlays.item(i);
			if (el != null && el.parentNode != null) {
				el.parentNode.removeChild(el);
			}
		}
	}

	public static function showDialog(app:App, title:String, body:Element, buttons:Array<DialogButton>):Void {
		var overlay = Dom.div("dialog-overlay");
		var dialog = Dom.div("dialog");
		var close = function() {
			if (overlay.parentNode != null) {
				overlay.parentNode.removeChild(overlay);
			}
		};
		overlay.addEventListener("click", function(e) {
			if (e.target == overlay) {
				close();
			}
		});
		dialog.appendChild(Dom.div("dialog-title", title));
		var bodyWrap = Dom.div("dialog-body");
		bodyWrap.appendChild(body);
		dialog.appendChild(bodyWrap);
		var actions = Dom.div("dialog-actions");
		for (btn in buttons) {
			var b = Dom.button("dialog-btn", btn.label, function() {
				close();
				btn.onClick();
			});
			actions.appendChild(b);
		}
		dialog.appendChild(actions);
		overlay.appendChild(dialog);
		app.root.appendChild(overlay);
	}

	public static function confirmDialog(app:App, title:String, message:String, okLabel:String, onOk:Void->Void):Void {
		var body = Dom.div(null, message);
		showDialog(app, title, body, [
			{ label: app.t("common.cancel"), onClick: function() {} },
			{ label: okLabel, onClick: onOk }
		]);
	}

	public static function inputDialog(app:App, title:String, initial:String, onOk:String->Void):Void {
		var input = cast(Browser.document.createElement("input"), js.html.InputElement);
		input.className = "text-input";
		input.type = "text";
		input.value = initial != null ? initial : "";
		var wrap = Dom.div("");
		wrap.appendChild(input);
		showDialog(app, title, wrap, [
			{ label: app.t("common.cancel"), onClick: function() {} },
			{ label: app.t("common.ok"), onClick: function() onOk(input.value) }
		]);
		input.focus();
	}

	public static function choiceDialog(app:App, title:String, options:Array<ChoiceOption>, current:String, onSelect:String->Void):Void {
		var wrap = Dom.div("");
		for (opt in options) {
			var row = Dom.div("radio-option");
			var circle = Dom.span("radio-circle" + (opt.value == current ? " on" : ""));
			row.appendChild(circle);
			row.appendChild(Dom.span(null, opt.label));
			row.addEventListener("click", function(e) {
				closeDialogs(app);
				onSelect(opt.value);
			});
			wrap.appendChild(row);
		}
		showDialog(app, title, wrap, [
			{ label: app.t("common.cancel"), onClick: function() {} }
		]);
	}

	public static function pickList(app:App, title:String, items:Array<PickItem>, selectedId:Null<Int>, onPick:PickItem->Void):Void {
		var body = Dom.div("");
		if (items.length == 0) {
			body.appendChild(Dom.div("empty-list", app.t("common.noEntries")));
		}
		for (it in items) {
			var item = it;
			var selected = selectedId != null && item.id == selectedId;
			var row = Dom.div("picker-item" + (selected ? " selected" : ""), item.label);
			row.addEventListener("click", function(e) {
				closeDialogs(app);
				onPick(item);
			});
			body.appendChild(row);
		}
		showDialog(app, title, body, [
			{ label: app.t("common.cancel"), onClick: function() {} }
		]);
	}

	public static function contextMenu(app:App, x:Float, y:Float, items:Array<MenuEntry>):Void {
		closeDialogs(app);
		var overlay = Dom.div("context-overlay");
		var menu = Dom.div("context-menu");
		var itemHeight = 42;
		var menuWidth = 160;
		var estimatedHeight = items.length * itemHeight + 12;
		var winW = Browser.window.innerWidth;
		var winH = Browser.window.innerHeight;
		var left = x;
		var top = y;
		if (left + menuWidth > winW - 8) {
			left = winW - menuWidth - 8;
		}
		if (left < 8) {
			left = 8;
		}
		if (top + estimatedHeight > winH - 8) {
			top = winH - estimatedHeight - 8;
		}
		if (top < 8) {
			top = 8;
		}
		menu.style.left = Std.string(left) + "px";
		menu.style.top = Std.string(top) + "px";
		var close = function() {
			if (overlay.parentNode != null) {
				overlay.parentNode.removeChild(overlay);
			}
		};
		overlay.addEventListener("click", function(e) {
			if (e.target == overlay) {
				close();
			}
		});
		for (item in items) {
			var row = Dom.div("context-menu-item", item.label);
			row.addEventListener("click", function(e) {
				close();
				item.onClick();
			});
			menu.appendChild(row);
		}
		overlay.appendChild(menu);
		app.root.appendChild(overlay);
	}

	public static function topRightMenu(app:App, items:Array<MenuEntry>):Void {
		closeDialogs(app);
		var overlay = Dom.div("context-overlay");
		var menu = Dom.div("top-right-menu");
		var close = function() {
			if (overlay.parentNode != null) {
				overlay.parentNode.removeChild(overlay);
			}
		};
		overlay.addEventListener("click", function(e) {
			if (e.target == overlay) {
				close();
			}
		});
		overlay.addEventListener("contextmenu", function(e) {
			e.preventDefault();
			close();
		});
		for (item in items) {
			var row = Dom.div("top-right-menu-item");
			if (item.icon != null && item.icon != "") {
				var ic = Dom.span("top-right-menu-icon");
				ic.appendChild(Icons.node(item.icon));
				row.appendChild(ic);
			}
			row.appendChild(Dom.span("top-right-menu-label", item.label));
			row.addEventListener("click", function(e) {
				close();
				item.onClick();
			});
			menu.appendChild(row);
		}
		overlay.appendChild(menu);
		app.root.appendChild(overlay);
	}

	public static function menuSheet(app:App, title:String, items:Array<MenuEntry>):Void {
		var overlay = Dom.div("dialog-overlay");
		overlay.style.alignItems = "flex-end";
		overlay.style.padding = "0";
		var sheet = Dom.div("menu-sheet");
		var close = function() {
			if (overlay.parentNode != null) {
				overlay.parentNode.removeChild(overlay);
			}
		};
		overlay.addEventListener("click", function(e) {
			if (e.target == overlay) {
				close();
			}
		});
		if (title != null && title != "") {
			sheet.appendChild(Dom.div("menu-sheet-title", title));
		}
		for (item in items) {
			var row = Dom.div("menu-item", item.label);
			row.addEventListener("click", function(e) {
				close();
				item.onClick();
			});
			sheet.appendChild(row);
		}
		overlay.appendChild(sheet);
		app.root.appendChild(overlay);
	}

	public static function notImplemented(app:App):Void {
		var body = Dom.div(null, app.t("common.notImplemented"));
		showDialog(app, app.t("common.edit"), body, [
			{ label: app.t("common.ok"), onClick: function() {} }
		]);
	}
}
