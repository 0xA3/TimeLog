package timelog.ui;

import js.Browser;

class Theme {

	static var injected:Bool = false;

	public static function ensure():Void {
		if (injected) {
			return;
		}
		injected = true;
		var style = Browser.document.createElement("style");
		style.id = "timelog-theme";
		style.textContent = CSS;
		Browser.document.head.appendChild(style);
	}

	public static inline var CSS = '
		:root {
			--appbar: #325F83;
			--panel: #325F83;
			--bg: #fafafa;
			--surface: #ffffff;
			--text: #212121;
			--text-secondary: #5f6368;
			--divider: #d6d9dd;
			--list-divider: #325F83;
			--btn-bg: #4583B5;
			--btn-text: #ffffff;
			--btn2-bg: #CCCCCC;
			--btn2-text: #5a5a5a;
			--selected: #cfe0f1;
			--accent: #2f7bb5;
			--link: #2f7bb5;
		}
		body[data-button="red"] {
			--btn-bg: #c65353;
			--panel: #9e3f3f;
			--accent: #b84a4a;
		}
		body[data-button="gray"] {
			--btn-bg: #7d8790;
			--panel: #5f6b75;
			--accent: #68737d;
		}
		body[data-theme="dark"] {
			--bg: #121212;
			--surface: #1f1f1f;
			--text: #f0f0f0;
			--text-secondary: #b0b0b0;
			--divider: #3a3a3a;
			--list-divider: #3f5c74;
			--btn2-bg: #3b3b3b;
			--btn2-text: #e0e0e0;
			--selected: #263f56;
			--link: #7fb3dc;
			--accent: #7fb3dc;
			--appbar: #234c6d;
			--panel: #234c6d;
		}
		@media (prefers-color-scheme: dark) {
			body[data-theme="system"] {
				--bg: #121212;
				--surface: #1f1f1f;
				--text: #f0f0f0;
				--text-secondary: #b0b0b0;
				--divider: #3a3a3a;
				--list-divider: #3f5c74;
				--btn2-bg: #3b3b3b;
				--btn2-text: #e0e0e0;
				--selected: #263f56;
				--link: #7fb3dc;
				--accent: #7fb3dc;
				--appbar: #234c6d;
				--panel: #234c6d;
			}
		}
		html, body {
			margin: 0;
			padding: 0;
			height: 100%;
			font-family: "Segoe UI", Roboto, Arial, sans-serif;
			background: var(--bg);
			color: var(--text);
			overflow: hidden;
		}
		* { box-sizing: border-box; }
		#app {
			display: flex;
			flex-direction: column;
			height: 100vh;
			background: var(--bg);
			color: var(--text);
			position: relative;
		}
		.appbar {
			flex: 0 0 auto;
			height: 56px;
			background: var(--appbar);
			color: #ffffff;
			display: flex;
			align-items: center;
			padding: 0 4px;
			gap: 2px;
			box-shadow: 0 2px 4px rgba(0,0,0,.25);
			z-index: 2;
		}
		.appbar-title {
			flex: 1 1 auto;
			font-size: 20px;
			font-weight: 500;
			padding-left: 10px;
			white-space: nowrap;
			overflow: hidden;
			text-overflow: ellipsis;
		}
		.icon-btn {
			width: 44px;
			height: 44px;
			min-width: 44px;
			border: none;
			background: transparent;
			color: inherit;
			border-radius: 50%;
			display: inline-flex;
			align-items: center;
			justify-content: center;
			cursor: pointer;
			padding: 0;
			flex: 0 0 auto;
			transition: background .5s;
		}
		.icon-btn:hover { background: rgba(255,255,255,.15); transition-duration: .1s; }
		.icon-btn.dark-hover:hover { background: rgba(0,0,0,.08); transition-duration: .1s; }
		.icon { display: inline-flex; align-items: center; justify-content: center; }
		.content {
			flex: 1 1 auto;
			overflow-y: auto;
			overflow-x: hidden;
			position: relative;
		}
		.screen-pad { padding: 4px 10px 20px; }
		.screen-pad-wide { padding: 10px 18px 24px; }
		.field-label { font-size: 16px; margin: 10px 4px 4px; color: var(--text); }
		.primary-btn {
			display: flex;
			align-items: center;
			width: 100%;
			min-height: 50px;
			border: none;
			border-radius: 2px;
			background: var(--btn-bg);
			color: var(--btn-text);
			font-size: 18px;
			font-weight: 600;
			box-shadow: 0 2px 3px rgba(0,0,0,.25);
			cursor: pointer;
			padding: 0 14px;
			position: relative;
			font-family: inherit;
			transition: filter .5s;
		}
		.primary-btn:not(.disabled):hover { filter: brightness(1.1); transition-duration: .1s; }
		.primary-btn:not(.disabled):active { filter: brightness(.95); }
		.primary-btn.disabled,
		.secondary-btn.disabled {
			background: var(--btn2-bg);
			color: var(--btn2-text);
			opacity: 1;
			box-shadow: 0 1px 2px rgba(0,0,0,.15);
			cursor: default;
		}
		.primary-btn.disabled:hover,
		.primary-btn.disabled:active,
		.secondary-btn.disabled:hover,
		.secondary-btn.disabled:active { filter: none; }
		.primary-btn .btn-icon {
			width: 40px;
			height: 40px;
			display: inline-flex;
			align-items: center;
			justify-content: center;
			flex: 0 0 auto;
		}
		.primary-btn .btn-icon svg { width: 32px; height: 32px; }
		.primary-btn .btn-label {
			flex: 1 1 auto;
			text-align: center;
			padding-right: 40px;
			overflow: hidden;
			text-overflow: ellipsis;
			white-space: nowrap;
		}
		.primary-btn.no-icon .btn-label { padding-right: 0; }
		.secondary-grid {
			display: grid;
			grid-template-columns: 1fr 1fr;
			gap: 10px;
			margin-top: 16px;
		}
		.secondary-btn {
			min-height: 46px;
			background: var(--btn2-bg);
			color: var(--btn2-text);
			border: none;
			border-radius: 2px;
			font-size: 16px;
			font-weight: 600;
			cursor: pointer;
			box-shadow: 0 1px 2px rgba(0,0,0,.18);
			padding: 0 8px;
			font-family: inherit;
			transition: filter .5s;
		}
		.secondary-btn:not(.disabled):hover { filter: brightness(1.1); transition-duration: .1s; }
		.secondary-btn:not(.disabled):active { filter: brightness(.95); }
		.secondary-btn.recording {
			background: var(--btn-bg);
			color: var(--btn-text);
		}
		.duration-panel {
			margin-top: 12px;
			background: var(--panel);
			color: #ffffff;
			border-radius: 2px;
			padding: 6px 8px 4px;
			box-shadow: 0 2px 3px rgba(0,0,0,.25);
		}
		.duration-top {
			display: flex;
			align-items: center;
			justify-content: center;
			position: relative;
			height: 46px;
		}
		.duration-indicator {
			position: absolute;
			left: 6px;
			top: 50%;
			transform: translateY(-50%);
			width: 18px;
			height: 18px;
			border-radius: 50%;
			background: #ffffff;
		}
		.duration-indicator.recording { background: #e53935; }
		.duration-rec {
			position: absolute;
			left: 34px;
			top: 50%;
			transform: translateY(-50%);
			color: #ffffff;
			font-size: 16px;
			font-weight: 400;
		}
		.duration-time {
			font-size: 34px;
			font-weight: 400;
			letter-spacing: 1px;
			line-height: 1;
		}
		.duration-divider {
			height: 1px;
			background: rgba(255,255,255,.85);
			margin: 2px 0 0;
		}
		.duration-row { display: flex; }
		.duration-cell {
			flex: 1 1 0;
			display: flex;
			align-items: center;
			justify-content: space-between;
			padding: 5px 12px 4px;
			font-size: 16px;
		}
		.duration-cell + .duration-cell { border-left: 1px solid rgba(255,255,255,.85); }
		.duration-cell .value { font-weight: 500; }
		.bottombar {
			flex: 0 0 auto;
			background: var(--panel);
			padding: 8px;
			display: grid;
			grid-template-columns: 1fr 1fr;
			gap: 10px;
			z-index: 2;
		}
		.bottombar .primary-btn { min-height: 48px; }
		.png-white { color: #fff; }
		.bottombar .btn-icon { color: #fff; }
		.dialog-overlay {
			position: fixed;
			inset: 0;
			background: rgba(0,0,0,.45);
			display: flex;
			align-items: center;
			justify-content: center;
			z-index: 100;
			padding: 20px;
		}
		.dialog {
			background: var(--surface);
			color: var(--text);
			border-radius: 3px;
			width: 100%;
			max-width: 360px;
			padding: 20px 20px 10px;
			box-shadow: 0 8px 24px rgba(0,0,0,.35);
			max-height: 82vh;
			display: flex;
			flex-direction: column;
		}
		.dialog-title {
			font-size: 20px;
			font-weight: 600;
			margin-bottom: 14px;
		}
		.dialog-body {
			overflow-y: auto;
			margin-bottom: 6px;
			font-size: 15px;
			line-height: 1.4;
		}
		.dialog-actions {
			display: flex;
			justify-content: flex-end;
			gap: 4px;
			margin-top: 8px;
			flex-wrap: wrap;
		}
		.dialog-btn {
			background: transparent;
			border: none;
			color: var(--link);
			font-weight: 600;
			font-size: 14px;
			padding: 10px 12px;
			cursor: pointer;
			letter-spacing: .4px;
			text-transform: uppercase;
			font-family: inherit;
			border-radius: 2px;
			transition: background .5s;
		}
		.dialog-btn:hover { background: rgba(127,127,127,.12); transition-duration: .1s; }
		.text-input {
			width: 100%;
			background: transparent;
			border: none;
			border-bottom: 2px solid var(--link);
			color: var(--text);
			font-size: 16px;
			padding: 8px 2px;
			outline: none;
			font-family: inherit;
		}
		.activity-input-row {
			display: flex;
			align-items: flex-end;
			gap: 8px;
		}
		.activity-input-row .text-input { flex: 1 1 auto; min-width: 0; }
		.activity-pick-btn {
			width: 46px;
			height: 46px;
			min-width: 46px;
			background: var(--btn-bg);
			color: #ffffff;
			border: none;
			border-radius: 2px;
			display: inline-flex;
			align-items: center;
			justify-content: center;
			cursor: pointer;
			box-shadow: 0 2px 3px rgba(0,0,0,.25);
			padding: 0;
			flex: 0 0 auto;
			transition: filter .5s;
		}
		.activity-pick-btn:hover { filter: brightness(1.1); transition-duration: .1s; }
		.activity-pick-btn:active { filter: brightness(.95); }
		.activity-pick-btn svg { width: 28px; height: 28px; }
		.picker-item {
			padding: 12px 10px;
			font-size: 16px;
			cursor: pointer;
			border-bottom: 1px solid var(--divider);
			display: flex;
			align-items: center;
			justify-content: space-between;
			gap: 8px;
			transition: background .5s;
		}
		.picker-item.selected { background: var(--selected); }
		.picker-item:last-child { border-bottom: none; }
		.picker-item:hover { background: rgba(127,127,127,.1); transition-duration: .1s; }
		.radio-option {
			display: flex;
			align-items: center;
			gap: 16px;
			padding: 12px 6px;
			cursor: pointer;
			font-size: 16px;
			transition: background .5s;
		}
		.radio-option:hover { background: rgba(127,127,127,.08); transition-duration: .1s; }
		.radio-circle {
			width: 22px;
			height: 22px;
			border-radius: 50%;
			border: 2px solid #5c9bd1;
			display: inline-flex;
			align-items: center;
			justify-content: center;
			flex: 0 0 auto;
		}
		.radio-circle.on::after {
			content: "";
			width: 10px;
			height: 10px;
			border-radius: 50%;
			background: #5c9bd1;
		}
		.context-overlay {
			position: fixed;
			inset: 0;
			z-index: 120;
			background: transparent;
		}
		.context-menu {
			position: fixed;
			background: var(--surface);
			color: var(--text);
			border-radius: 2px;
			box-shadow: 0 3px 10px rgba(0,0,0,.35);
			padding: 5px 0;
			min-width: 160px;
			z-index: 121;
		}
		.context-menu-item {
			padding: 9px 22px;
			font-size: 19px;
			cursor: pointer;
			white-space: nowrap;
			transition: background .5s;
		}
		.context-menu-item:hover { background: rgba(127,127,127,.12); transition-duration: .1s; }
		.top-right-menu {
			position: fixed;
			top: 8px;
			right: 8px;
			background: var(--surface);
			color: var(--text);
			border-radius: 2px;
			box-shadow: 0 3px 10px rgba(0,0,0,.35);
			padding: 4px 0;
			min-width: 220px;
			max-width: 80vw;
			max-height: calc(100vh - 16px);
			overflow-y: auto;
			z-index: 121;
		}
		.top-right-menu-item {
			display: flex;
			align-items: center;
			gap: 14px;
			padding: 10px 24px 10px 16px;
			font-size: 19px;
			cursor: pointer;
			white-space: nowrap;
			transition: background .5s;
		}
		.top-right-menu-item:hover { background: rgba(127,127,127,.12); transition-duration: .1s; }
		.top-right-menu-icon {
			display: inline-flex;
			align-items: center;
			justify-content: center;
			color: var(--text-secondary);
			flex: 0 0 auto;
		}
		.top-right-menu-icon svg { width: 26px; height: 26px; }
		.menu-item {
			padding: 14px 8px;
			font-size: 16px;
			cursor: pointer;
			border-bottom: 1px solid var(--divider);
			transition: background .5s;
		}
		.menu-item:last-child { border-bottom: none; }
		.menu-item:hover { background: rgba(127,127,127,.1); transition-duration: .1s; }
		.menu-sheet {
			position: fixed;
			left: 0;
			right: 0;
			bottom: 0;
			background: var(--surface);
			color: var(--text);
			border-radius: 8px 8px 0 0;
			box-shadow: 0 -4px 18px rgba(0,0,0,.3);
			z-index: 100;
			padding: 8px 8px 16px;
			max-height: 75vh;
			overflow-y: auto;
		}
		.menu-sheet-title {
			font-size: 15px;
			font-weight: 600;
			padding: 10px 12px 6px;
			color: var(--text-secondary);
		}
		.settings-group-title {
			color: var(--accent);
			font-size: 14px;
			font-weight: 600;
			padding: 14px 12px 4px;
		}
		.settings-section-title {
			font-size: 20px;
			font-weight: 600;
			padding: 12px 12px 4px;
		}
		.settings-row {
			padding: 11px 12px;
			cursor: pointer;
			transition: background .5s;
		}
		.settings-row:hover { background: rgba(127,127,127,.07); transition-duration: .1s; }
		.settings-row-label { font-size: 16px; }
		.settings-row-value { font-size: 14px; color: var(--text-secondary); margin-top: 2px; }
		.settings-row.with-toggle {
			display: flex;
			align-items: center;
			justify-content: space-between;
			gap: 16px;
		}
		.settings-row.with-toggle .settings-row-label { font-size: 16px; }
		.settings-row.with-toggle .settings-row-value { font-size: 13px; }
		.settings-divider { height: 1px; background: var(--divider); margin: 2px 0; }
		.switch {
			width: 38px;
			height: 20px;
			border-radius: 10px;
			background: #bdbdbd;
			position: relative;
			transition: background .15s;
			flex: 0 0 auto;
		}
		.switch.on { background: var(--btn-bg); }
		.switch::after {
			content: "";
			position: absolute;
			width: 16px;
			height: 16px;
			border-radius: 50%;
			background: #ffffff;
			top: 2px;
			left: 2px;
			transition: left .15s;
			box-shadow: 0 1px 2px rgba(0,0,0,.3);
		}
		.switch.on::after { left: 20px; }
		.list-row {
			padding: 15px 14px;
			border-bottom: 1px solid var(--list-divider);
			font-size: 16px;
			cursor: pointer;
			background: var(--surface);
			display: flex;
			align-items: center;
			justify-content: space-between;
			gap: 8px;
			transition: background .5s;
		}
		.row-check { color: var(--accent); display: inline-flex; align-items: center; flex: 0 0 auto; }
		.row-check svg { width: 22px; height: 22px; }
		.list-row.archived { opacity: .55; font-style: italic; }
		.search-banner {
			display: flex;
			align-items: center;
			justify-content: space-between;
			padding: 4px 8px 4px 14px;
			background: var(--selected);
			color: var(--text);
			font-size: 14px;
			border-bottom: 1px solid var(--divider);
		}
		.search-clear {
			width: 32px;
			height: 32px;
			min-width: 32px;
		}
		.search-clear svg { width: 20px; height: 20px; }
		.list-row:hover { background: var(--selected); transition-duration: .1s; }
		.list-row.selected { background: var(--selected); }
		.empty-list {
			padding: 32px 18px;
			text-align: center;
			color: var(--text-secondary);
			font-size: 15px;
		}
		.placeholder-note {
			padding: 24px 18px;
			color: var(--text-secondary);
			font-size: 15px;
			text-align: center;
			line-height: 1.45;
		}
		.help-page { padding: 18px 20px 28px; line-height: 1.45; font-size: 16px; }
		.help-page h2 { font-size: 26px; font-weight: 700; margin: 8px 0 16px; }
		.help-page h3 { font-size: 20px; font-weight: 700; margin: 22px 0 10px; }
		.help-page h4 { font-size: 16px; font-weight: 700; margin: 16px 0 8px; }
		.help-page p { margin: 0 0 14px; }
		.help-page hr { border: none; border-top: 1px solid var(--divider); margin: 18px 0; }
		.help-page ul { margin: 0 0 14px 22px; padding: 0; }
		.help-page li { margin: 4px 0; }
		.help-index-title { font-size: 26px; font-weight: 700; padding: 18px 20px 4px; }
		.help-index-sub { color: var(--text-secondary); padding: 0 20px 10px; font-size: 14px; }
		.help-index { list-style: none; margin: 0; padding: 0 20px; }
		.help-index li { margin: 10px 0; }
		.help-link {
			color: var(--link);
			text-decoration: underline;
			cursor: pointer;
			font-weight: 600;
			font-size: 17px;
			transition: opacity .5s;
		}
		.help-link:hover { opacity: .75; transition-duration: .1s; }
		.help-pager {
			display: flex;
			align-items: center;
			justify-content: space-between;
			padding: 10px 12px;
		}
		.help-pager .pager-arrow {
			color: var(--link);
			display: inline-flex;
			align-items: center;
			justify-content: center;
			width: 44px;
			height: 40px;
			cursor: pointer;
			border: none;
			background: transparent;
			padding: 0;
			border-radius: 50%;
			transition: background .5s;
		}
		.help-pager .pager-arrow:hover { background: rgba(127,127,127,.12); transition-duration: .1s; }
		.help-pager .pager-arrow svg { width: 34px; height: 34px; }
		.help-pager .pager-index {
			color: var(--link);
			font-weight: 600;
			font-size: 16px;
			cursor: pointer;
			padding: 8px 18px;
			border: none;
			background: transparent;
			font-family: inherit;
			border-radius: 2px;
			transition: background .5s;
		}
		.help-pager .pager-index:hover { background: rgba(127,127,127,.12); transition-duration: .1s; }
		.log-footer {
			background: var(--panel);
			color: #ffffff;
			padding: 6px 12px 10px;
			text-align: center;
		}
		.log-footer-title { font-size: 16px; font-weight: 600; }
		.log-footer-cols { display: flex; margin-top: 4px; }
		.log-footer-cell { flex: 1 1 0; padding: 2px 8px; }
		.log-footer-cell + .log-footer-cell { border-left: 2px solid rgba(255,255,255,.65); }
		.log-footer-cell .label { font-size: 16px; }
		.log-footer-cell .value { font-size: 18px; font-weight: 700; margin-top: 2px; }
		.entry-grid-2 { display: grid; grid-template-columns: 1fr 1fr; gap: 10px; }
		.entry-grid-3 { display: grid; grid-template-columns: 1fr 1fr 1fr; gap: 10px; }
		.entry-box {
			min-height: 46px;
			border-radius: 2px;
			background: var(--btn-bg);
			color: #ffffff;
			display: flex;
			align-items: center;
			justify-content: center;
			font-size: 17px;
			font-weight: 600;
			padding: 4px 8px;
			text-align: center;
			cursor: pointer;
			transition: filter .5s;
		}
		.entry-box:not(.readonly):hover { filter: brightness(1.1); transition-duration: .1s; }
		.entry-box:not(.readonly):active { filter: brightness(.95); }
		.entry-box.readonly { background: var(--btn2-bg); color: var(--btn2-text); cursor: default; }
		.entry-box.readonly:hover { filter: none; }
		.entry-notes {
			width: 100%;
			min-height: 120px;
			background: transparent;
			border: none;
			border-bottom: 2px solid var(--link);
			color: var(--text);
			font-family: inherit;
			font-size: 16px;
			padding: 6px 2px;
			resize: vertical;
			outline: none;
		}
		.filter-row { display: flex; gap: 8px; align-items: stretch; margin-bottom: 4px; }
		.filter-row .entry-box { flex: 1 1 auto; }
		.filter-clear {
			width: 46px;
			min-height: 46px;
			border: none;
			border-radius: 2px;
			background: var(--btn2-bg);
			color: var(--btn2-text);
			font-size: 20px;
			font-weight: 700;
			cursor: pointer;
			display: inline-flex;
			align-items: center;
			justify-content: center;
			padding: 0;
			transition: filter .5s;
		}
		.filter-clear:hover { filter: brightness(.92); transition-duration: .1s; }
		.filter-clear:active { filter: brightness(.82); }
		.stats-wrap { height: 100%; display: flex; flex-direction: column; justify-content: center; padding: 16px; }
		.stats-table { border-collapse: collapse; margin: 0 auto; font-size: 15px; }
		.stats-table th { font-weight: 400; padding: 4px 10px; }
		.stats-table td { padding: 4px 10px; text-align: right; }
		.stats-table td.month { text-align: right; font-weight: 500; }
		.stats-table thead tr { border-bottom: 2px solid var(--list-divider); }
		.stats-table .totals-row { border-top: 2px solid var(--list-divider); font-weight: 700; }
		.stats-table.cols-5 td, .stats-table.cols-5 th { padding: 3px 5px; font-size: 13px; }
		.stats-filter-note {
			text-align: center;
			color: var(--link);
			font-size: 14px;
			font-weight: 600;
			margin-bottom: 10px;
		}
		.stats-footer {
			flex: 0 0 auto;
			background: var(--panel);
			color: #ffffff;
			display: flex;
			align-items: center;
			justify-content: space-between;
			padding: 6px 10px;
		}
		.stats-footer .year { font-size: 18px; font-weight: 600; }
		.stats-nav {
			width: 42px;
			height: 34px;
			background: rgba(255,255,255,.15);
			color: #fff;
			border: none;
			border-radius: 2px;
			font-size: 22px;
			cursor: pointer;
			display: inline-flex;
			align-items: center;
			justify-content: center;
			transition: background .5s;
		}
		.stats-nav:hover { background: rgba(255,255,255,.3); transition-duration: .1s; }
		.stats-nav:active { background: rgba(255,255,255,.45); }
		.log-day-head { background: var(--panel); color: #ffffff; }
		.log-day-header {
			display: flex;
			justify-content: space-between;
			align-items: center;
			padding: 6px 12px;
			font-weight: 700;
			font-size: 17px;
		}
		.log-day-net {
			display: flex;
			justify-content: space-between;
			padding: 0 12px 5px;
			font-size: 13px;
			opacity: .95;
		}
		.log-entry {
			padding: 8px 12px 10px;
			border-bottom: 1px solid var(--list-divider);
			background: var(--surface);
			cursor: pointer;
			transition: background .5s;
		}
		.log-entry:hover { background: var(--selected); transition-duration: .1s; }
		.log-entry.overlap { border-left: 4px solid #d9534f; }
		.log-entry.pause .log-entry-activity { font-style: italic; opacity: .8; }
		.log-entry-top { display: flex; justify-content: space-between; font-size: 17px; gap: 8px; }
		.log-entry-activity { font-size: 18px; margin-top: 2px; overflow-wrap: anywhere; }
		.log-entry-bottom {
			display: flex;
			justify-content: space-between;
			font-size: 14px;
			color: var(--text-secondary);
			margin-top: 2px;
			gap: 12px;
		}
		.log-entry-extra {
			font-size: 13px;
			color: var(--text-secondary);
			margin-top: 4px;
			white-space: pre-wrap;
			overflow-wrap: anywhere;
		}
		.log-footer { position: relative; cursor: pointer; }
		.footer-arrow {
			position: absolute;
			right: 10px;
			top: 50%;
			transform: translateY(-50%);
			color: #ffffff;
			display: inline-flex;
			opacity: .9;
		}
		.footer-arrow svg { width: 22px; height: 22px; }
		.entry-box.with-icon {
			gap: 14px;
			font-size: 17px;
			justify-content: flex-start;
			padding-left: 14px;
		}
		.entry-box .icon { flex: 0 0 auto; }
		.entry-box .icon svg { width: 28px; height: 28px; }
		.entry-box.with-icon .icon svg { width: 34px; height: 34px; }
		.picker-list { max-height: 50vh; overflow-y: auto; }
		.file-row-text { display: flex; flex-direction: column; gap: 2px; min-width: 0; }
		.file-row-sub { font-size: 12px; color: var(--text-secondary); }
		.file-preview {
			white-space: pre-wrap;
			overflow-wrap: anywhere;
			font-family: Consolas, "Courier New", monospace;
			font-size: 12px;
			max-height: 55vh;
			overflow: auto;
			margin: 0;
		}
		.toast {
			position: fixed;
			left: 50%;
			bottom: 20px;
			transform: translateX(-50%);
			background: rgba(30,30,30,.92);
			color: #fff;
			padding: 10px 16px;
			border-radius: 4px;
			font-size: 14px;
			z-index: 200;
			max-width: 90%;
			text-align: center;
		}
	';
}
