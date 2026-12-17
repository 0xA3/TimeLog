package timelog.ui;

import js.html.Element;
import timelog.ui.Action;


class ScreenView {

	public var title:String;
	public var content:Element;
	public var actions:Array<Action>;
	public var back:Bool;
	public var footer:Null<Element>;

	public function new(title:String, content:Element, ?actions:Array<Action>, back:Bool = true, ?footer:Element) {
		this.title = title;
		this.content = content;
		this.actions = actions != null ? actions : [];
		this.back = back;
		this.footer = footer;
	}
}
