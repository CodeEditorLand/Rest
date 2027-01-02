pub fn Fn() -> Value {
	serde_json::json!([
		{
			"Command": "publisher.sample.run",
			"Key": "ctrl+shift+r",
			"Line": 31,
			"Module": "vs/sample/run.ts",
			"Platform": "",
			"When": "editorTextFocus"
		}
	])
}

use serde_json::Value;
