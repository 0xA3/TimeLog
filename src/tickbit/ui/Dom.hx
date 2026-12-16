package tickbit.ui;

import js.Browser;
import js.html.Element;

class Dom {

	public static function el(tag:String, ?className:String, ?text:String):Element {
		var e = Browser.document.createElement(tag);
		if (className != null && className != "") {
			e.className = className;
		}
		if (text != null) {
			e.textContent = text;
		}
		return e;
	}

	public static function div(className:String, ?text:String):Element {
		return el("div", className, text);
	}

	public static function span(className:String, ?text:String):Element {
		return el("span", className, text);
	}

	public static function button(className:String, ?text:String, ?onClick:Void->Void):Element {
		var b = el("button", className, text);
		b.setAttribute("type", "button");
		if (onClick != null) {
			b.addEventListener("click", function(_) onClick());
		}
		return b;
	}

	public static function append(parent:Element, children:Array<Element>):Void {
		for (c in children) {
			if (c != null) {
				parent.appendChild(c);
			}
		}
	}

	public static function clear(e:Element):Void {
		while (e.firstChild != null) {
			e.removeChild(e.firstChild);
		}
	}

	public static function iconButton(icon:String, title:String, onClick:Void->Void, extraClass:String = ""):Element {
		var b = button("icon-btn " + extraClass, null, onClick);
		b.title = title;
		b.setAttribute("aria-label", title);
		b.appendChild(Icons.node(icon));
		return b;
	}

	public static function setText(e:Element, text:String):Void {
		e.textContent = text;
	}

	/**
	 * Binds normal click and long press (mouse, touch or right click) on an element.
	 * The long press handler receives the viewport x/y coordinates of the press.
	 * A long press suppresses the click that follows.
	 */
	public static function onLongPress(el:Element, onLongPress:Float->Float->Void, ?onClick:Void->Void, ms:Int = 550):Void {
		var timer:Null<Int> = null;
		var fired = false;
		var pressX:Float = 0;
		var pressY:Float = 0;

		function clearTimer():Void {
			if (timer != null) {
				Browser.window.clearTimeout(timer);
				timer = null;
			}
		}

		function startPress(x:Float, y:Float):Void {
			clearTimer();
			fired = false;
			pressX = x;
			pressY = y;
			timer = Browser.window.setTimeout(function() {
				timer = null;
				fired = true;
				onLongPress(pressX, pressY);
			}, ms);
		}

		el.addEventListener("pointerdown", function(e) {
			startPress(untyped e.clientX, untyped e.clientY);
		});
		el.addEventListener("pointerup", function(e) clearTimer());
		el.addEventListener("pointerleave", function(e) clearTimer());
		el.addEventListener("pointercancel", function(e) clearTimer());
		el.addEventListener("contextmenu", function(e) {
			e.preventDefault();
			clearTimer();
			onLongPress(untyped e.clientX, untyped e.clientY);
		});
		el.addEventListener("click", function(e) {
			if (fired) {
				fired = false;
				return;
			}
			clearTimer();
			if (onClick != null) {
				onClick();
			}
		});
	}
}
