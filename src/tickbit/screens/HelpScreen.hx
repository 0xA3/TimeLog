package tickbit.screens;

import js.html.Element;

import tickbit.App;
import tickbit.help.HelpContent;
import tickbit.help.HelpContent.HelpSection;
import tickbit.ui.Dom;
import tickbit.ui.Icons;
import tickbit.ui.ScreenView;

class HelpScreen {

	public static function build(app:App, ?params:Dynamic):ScreenView {
		var sectionId:String = params != null ? Reflect.field(params, "section") : null;
		var content:Element;

		if (sectionId == null) {
			content = buildIndex(app);
		} else {
			var section = HelpContent.byId(sectionId);
			if (section == null) {
				content = buildIndex(app);
			} else {
				content = buildSection(app, section);
			}
		}

		return new ScreenView(app.t("screen.help"), content, [], true);
	}

	static function buildIndex(app:App):Element {
		var wrap = Dom.div("");
		wrap.appendChild(Dom.div("help-index-title", app.t("help.title")));
		wrap.appendChild(Dom.div("help-index-sub", app.t("help.preamble")));

		var list = Dom.el("ul", "help-index");
		for (sec in HelpContent.sections()) {
			var li = Dom.el("li", "");
			var link = Dom.span("help-link", sec.title);
			link.addEventListener("click", function(e) app.navigate("help", { section: sec.id }));
			li.appendChild(link);
			list.appendChild(li);
		}
		wrap.appendChild(list);
		return wrap;
	}

	static function buildSection(app:App, section:HelpSection):Element {
		var sections = HelpContent.sections();
		var idx = 0;
		for (i in 0...sections.length) {
			if (sections[i].id == section.id) {
				idx = i;
				break;
			}
		}
		var prev:Null<HelpSection> = idx > 0 ? sections[idx - 1] : null;
		var next:Null<HelpSection> = idx < sections.length - 1 ? sections[idx + 1] : null;

		var wrap = Dom.div("");
		wrap.appendChild(buildPager(app, prev, next));

		var page = Dom.div("help-page");
		page.innerHTML = section.html;
		wrap.appendChild(page);

		wrap.appendChild(buildPager(app, prev, next));
		return wrap;
	}

	static function buildPager(app:App, prev:Null<HelpSection>, next:Null<HelpSection>):Element {
		var pager = Dom.div("help-pager");

		var left = Dom.button("pager-arrow", null, function() {
			if (prev != null) {
				app.replace("help", { section: prev.id });
			}
		});
		left.title = prev != null ? prev.title : "";
		left.appendChild(Icons.node("chevron_left"));
		pager.appendChild(left);

		var indexBtn = Dom.button("pager-index", app.t("help.index"), function() {
			app.replace("help", { section: null });
		});
		pager.appendChild(indexBtn);

		var right = Dom.button("pager-arrow", null, function() {
			if (next != null) {
				app.replace("help", { section: next.id });
			}
		});
		right.title = next != null ? next.title : "";
		right.appendChild(Icons.node("chevron_right"));
		pager.appendChild(right);

		return pager;
	}
}
