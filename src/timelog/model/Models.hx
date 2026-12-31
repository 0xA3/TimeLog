package timelog.model;

typedef Client = {
	var id:Int;
	var name:String;
	var archived:Bool;
	var createdAt:Float;
}

typedef Project = {
	var id:Int;
	var clientId:Int;
	var name:String;
	var hourlyRateCents:Null<Int>;
	var archived:Bool;
	var createdAt:Float;
}

typedef Activity = {
	var id:Int;
	var name:String;
	var createdAt:Float;
}

typedef Tag = {
	var id:Int;
	var name:String;
	var createdAt:Float;
}

typedef Entry = {
	var id:Int;
	var clientId:Int;
	var clientName:String;
	var projectId:Int;
	var projectName:String;
	var activityId:Int;
	var activityName:String;
	var startMs:Float;
	var endMs:Float;
	var notes:String;
	var isPause:Bool;
	var hourlyRateCents:Null<Int>;
	var tags:Array<Tag>;
}

typedef Selection = {
	var clientId:Null<Int>;
	var projectId:Null<Int>;
	var activityId:Null<Int>;
}

typedef SelectionMemory = {
	var projects:Dynamic;
	var activities:Dynamic;
}

typedef ActiveTimer = {
	var clientId:Int;
	var projectId:Int;
	var activityId:Int;
	var startMs:Float;
	var tagIds:Array<Int>;
	var notes:String;
	var isPause:Bool;
	var pausedActivityId:Null<Int>;
	var pausedTagIds:Array<Int>;
	var pausedNotes:String;
}

typedef LogFilter = {
	var clientIds:Array<Int>;
	var projectIds:Array<Int>;
	var activityIds:Array<Int>;
	var tagIds:Array<Int>;
	var fromMs:Null<Float>;
	var toMs:Null<Float>;
}

typedef EntryDraft = {
	var id:Null<Int>;
	var client:Null<Client>;
	var project:Null<Project>;
	var activity:Null<Activity>;
	var startMs:Float;
	var endMs:Float;
	var tagIds:Array<Int>;
	var notes:String;
	var isPause:Bool;
}

typedef TrayClient = {
	var id:Int;
	var name:String;
}

typedef TrayProject = {
	var id:Int;
	var name:String;
}

typedef TrayActivity = {
	var id:Int;
	var name:String;
}

typedef TrayState = {
	var clientId:Null<Int>;
	var clientName:Null<String>;
	var clients:Array<TrayClient>;
	var projects:Array<TrayProject>;
	var projectId:Null<Int>;
	var projectName:Null<String>;
	var activities:Array<TrayActivity>;
	var currentActivityId:Null<Int>;
	var currentActivityName:Null<String>;
	var timerStatus:String;
	var language:String;
}

typedef WifiInfo = {
	var running:Bool;
	var port:Int;
	var url:String;
}

typedef ApiInfo = {
	var running:Bool;
	var port:Int;
	var url:String;
	var lan:Bool;
}

typedef DataFile = {
	var name:String;
	var kind:String;
	var size:Float;
	var modifiedMs:Float;
	var path:String;
}

typedef PdfExportRequest = {
	var filename:String;
	var title:String;
	var headers:Array<String>;
	var rows:Array<Array<String>>;
	var paperSize:String;
	var orientation:String;
	var combineLines:Array<String>;
}

typedef Settings = {
	var background:String;
	var buttonColor:String;
	var language:String;
	var autostart:Bool;
	var autostartMinimized:Bool;
	var recordingBelowTwoMinutes:String;
	var timeCorrection:String;
	var showArchive:Bool;
	var showTags:Bool;
	var showNotes:Bool;
	var markOverlaps:Bool;
	var dateFormat:String;
	var dateSeparator:String;
	var durationFormat:String;
	var timeFormat:String;
	var decimalSeparator:String;
	var firstDayOfWeek:String;
	var exportDateFormat:String;
	var exportSort:String;
	var pdfCombine:Bool;
	var pdfPaperSize:String;
	var pdfOrientation:String;
	var pdfTitle:String;
	var wifiPort:Int;
	var wifiPassword:String;
	var apiEnabled:Bool;
	var apiPort:Int;
	var apiToken:String;
	var apiLan:Bool;
	var apiCors:Bool;
}
