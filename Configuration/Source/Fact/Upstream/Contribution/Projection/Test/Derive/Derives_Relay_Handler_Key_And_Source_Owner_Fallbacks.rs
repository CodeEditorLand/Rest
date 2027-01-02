//! # Fact::Upstream::Contribution::Projection::Test::Derive::Derives_Relay_Handler_Key_And_Source_Owner_Fallbacks: derives relay handler key and source-owner fallbacks

#[test]
pub fn Fn() {
	let Commands = serde_json::json!([
		{
			"Derivation": "oxc:toAction",
			"ID": "publisher.source.only",
			"Line": 1,
			"Module": "vs/sample/source.ts",
			"Side": "browser",
			"SourceSHA256": "22"
		},

		{
			"Derivation": "oxc:toAction",
			"ID": "_workbench.sample",
			"Line": 2,
			"Module": "vs/sample/workbench.ts",
			"Side": "browser",
			"SourceSHA256": "33"
		}
	]);

	let Model = Derive::Fn(
		&Sample::Fn(),
		&Commands,
		&Value::Array(Vec::new()),
		&Value::Array(Vec::new()),
		&[],
	)
	.expect("derive projection");

	let Source = Model
		.Commands
		.iter()
		.find(|Each| Each.ID == "publisher.source.only")
		.expect("source command");

	assert_eq!(Source.Handler_Key, "");

	assert_eq!(Source.Arguments, "");

	assert!(!Source.Routed);

	assert_eq!(Source.Source_Owner, "source");

	assert_eq!(Source.Source, "Workbench");

	assert_eq!(Source.Owner, "StockRenderer");

	assert_eq!(Source.Dispatch, "ForwardRenderer");

	assert_eq!(Source.Reply, "None");

	let Workbench = Model
		.Commands
		.iter()
		.find(|Each| Each.ID == "_workbench.sample")
		.expect("workbench command");

	assert_eq!(Workbench.Handler_Key, "Relay");

	assert_eq!(Workbench.Arguments, "");

	assert!(!Workbench.Routed);

	assert_eq!(Workbench.Dispatch, "Relay");

	assert_eq!(Workbench.Owner, "StockRenderer");

	assert_eq!(Workbench.Reply, "Reply");

	assert_eq!(Workbench.Source, "Workbench");
}

use serde_json::Value;

use super::super::{super::Derive, Support::Sample};
