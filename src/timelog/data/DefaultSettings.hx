package timelog.data;

import timelog.model.Models.Settings;

class DefaultSettings {

	public static function create():Settings {
		return {
			background: "light",
			buttonColor: "blue",
			language: "default",
			autostart: false,
			autostartMinimized: false,
			recordingBelowTwoMinutes: "ask",
			timeCorrection: "ask",
			showArchive: false,
			showTags: true,
			showNotes: true,
			markOverlaps: true,
			dateFormat: "short",
			dateSeparator: "dot",
			durationFormat: "hoursMinutes",
			timeFormat: "h24",
			decimalSeparator: "point",
			firstDayOfWeek: "monday",
			exportDateFormat: "dd.MM.yyyy",
			exportSort: "ascending",
			pdfCombine: false,
			pdfPaperSize: "a4",
			pdfOrientation: "portrait",
			pdfTitle: "Time recording",
			wifiPort: 8080,
			wifiPassword: "",
			apiEnabled: false,
			apiPort: 8090,
			apiToken: "",
			apiLan: false,
			apiCors: false
		};
	}
}
