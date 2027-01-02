//! # Fact::Upstream::Contribution::Projection::Test::Support::Sample_Commands: sample command fact rows for the projection tests

pub fn Fn() -> Value {
	serde_json::json!([
		{
			"Derivation": "oxc:toAction",
			"ID": "publisher.sample.run",
			"Line": 10,
			"Module": "vs/sample/run.ts",
			"Side": "browser",
			"SourceSHA256": "00"
		},

		{
			"Derivation": "oxc:toAction",
			"ID": "publisher.sample.run",
			"Line": 20,
			"Module": "vs/sample/other.ts",
			"Side": "browser",
			"SourceSHA256": "11"
		}
	])
}

use serde_json::Value;
