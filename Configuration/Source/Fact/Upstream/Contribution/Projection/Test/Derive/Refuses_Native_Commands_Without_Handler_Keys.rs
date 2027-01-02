//! # Fact::Upstream::Contribution::Projection::Test::Derive::Refuses_Native_Commands_Without_Handler_Keys: derive test: refuses native commands without handler keys

#[test]
pub fn Fn() {
	let Commands = serde_json::json!([{
		"Derivation": "oxc:toAction",
		"ID": "workbench.sample.routed",
		"Line": 1,
		"Module": "src/vs/workbench/browser/sample.ts",
		"Side": "browser"
	}]);

	let Routes = vec![Row::Route_Row::Struct {
		Command: String::from("workbench.sample.routed"),

		Handler: String::new(),

		Owner: String::from("Mountain"),

		Capability: String::new(),

		State: String::from("Routed"),
	}];

	let Model = Derive::Fn(
		&Sample::Fn(),
		&Commands,
		&Value::Array(Vec::new()),
		&Value::Array(Vec::new()),
		&Routes,
	)
	.expect("derive projection with findings");

	assert!(Model.Findings.iter().any(|Each| {
		Each.Code == "NativeCommandWithoutHandler" && Each.Severity == "Error"
	}));
}

use serde_json::Value;

use super::super::{
	super::{Derive, Row},
	Support::Sample,
};
