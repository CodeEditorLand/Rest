//! # Fact::Upstream::Contribution::Projection::Test::Support::Sample_Menus: sample menu fact rows for the projection tests

pub fn Fn() -> Value {
	serde_json::json!([
		{
			"Command": "publisher.sample.run",
			"Group": "1_run",
			"Line": 30,
			"Module": "vs/sample/run.ts",
			"When": "editorTextFocus"
		}
	])
}

use serde_json::Value;
