package timelog;

class Router {

	var stack:Array<Route>;

	public function new() {
		stack = [{ name: "main" }];
	}

	public function current():Route {
		return stack[stack.length - 1];
	}

	public function push(name:String, ?params:Dynamic):Void {
		stack.push({ name: name, params: params });
	}

	public function replace(name:String, ?params:Dynamic):Void {
		if (stack.length == 0) {
			stack.push({ name: name, params: params });
		} else {
			stack[stack.length - 1] = { name: name, params: params };
		}
	}

	public function back():Bool {
		if (stack.length > 1) {
			stack.pop();
			return true;
		}
		return false;
	}

	public function home():Void {
		stack = [{ name: "main" }];
	}

	public function canGoBack():Bool {
		return stack.length > 1;
	}
}
