//! # Fact::Upstream::Contribution::Projection::Test::Derive::Classifies_Commands_From_Typed_Rows_Without_Hand_Lists: derives command classification from typed rows without hand lists

#[test]
pub fn Fn() {
	let Commands = serde_json::json!([
		{
			"Derivation": "oxc:toAction",
			"ID": "workbench.sample.public",
			"Line": 1,
			"Module": "src/vs/workbench/browser/actions/sampleActions.ts",
			"Side": "browser"
		},

		{
			"Derivation": "oxc:APICommand",
			"ID": "vscode.executeSampleProvider",
			"Line": 2,
			"Module": "src/vs/workbench/api/common/extHostApiCommands.ts",
			"Side": "both"
		},

		{
			"Derivation": "oxc:registerCommand",
			"ID": "_validateSampleWhenClauses",
			"Line": 3,
			"Module": "src/vs/workbench/api/common/extHostApiCommands.ts",
			"Side": "both"
		},

		{
			"Derivation": "oxc:registerCommand",
			"ID": "_executeSampleProvider",
			"Line": 4,
			"Module": "src/vs/editor/contrib/sample/browser/getSample.ts",
			"Side": "browser"
		},

		{
			"Derivation": "oxc:APICommandTarget",
			"ID": "_executeSampleProvider",
			"Line": 5,
			"Module": "src/vs/workbench/api/common/extHostApiCommands.ts",
			"Side": "both"
		},

		{
			"Derivation": "oxc:registerCommand",
			"ID": "testing.startContinuousSampleRun",
			"Line": 6,
			"Module": "src/vs/workbench/contrib/testing/browser/testing.contribution.ts",
			"Side": "browser"
		},

		{
			"Derivation": "oxc:APICommandTarget",
			"ID": "testing.startContinuousSampleRun",
			"Line": 7,
			"Module": "src/vs/workbench/api/common/extHostApiCommands.ts",
			"Side": "both"
		},

		{
			"Derivation": "oxc:registerCommand",
			"ID": "sample.multiSide",
			"Line": 8,
			"Module": "src/vs/workbench/node/sample.ts",
			"Side": "node"
		},

		{
			"Derivation": "oxc:registerCommand",
			"ID": "sample.multiSide",
			"Line": 9,
			"Module": "src/vs/workbench/browser/sample.ts",
			"Side": "browser"
		},

		{
			"Derivation": "oxc:toAction",
			"ID": "_workbench.sample",
			"Line": 10,
			"Module": "src/vs/workbench/browser/workbench.ts",
			"Side": "browser"
		}
	]);

	let Routes = vec![
		Row::Route_Row::Struct {
			Command: String::from("workbench.sample.relay"),

			Handler: String::from("CloseSample"),

			Owner: String::from("Sky"),

			Capability: String::from("CommandRelay"),

			State: String::from("Routed"),
		},
		Row::Route_Row::Struct {
			Command: String::from("workbench.sample.disabled"),

			Handler: String::from("IgnoredSample"),

			Owner: String::from("Mountain"),

			Capability: String::new(),

			State: String::from("Refused"),
		},
		Row::Route_Row::Struct {
			Command: String::from("workbench.sample.routed"),

			Handler: String::from("RunSample"),

			Owner: String::from("Mountain"),

			Capability: String::new(),

			State: String::from("Routed"),
		},
	];

	let Model = Derive::Fn(
		&Sample::Fn(),
		&Commands,
		&Value::Array(Vec::new()),
		&Value::Array(Vec::new()),
		&Routes,
	)
	.expect("derive dispatch");

	fn Find<'A>(
		Model: &'A Model::Struct,
		ID: &str,
	) -> &'A Row::Command::Struct {
		Model.Commands.iter().find(|Each| Each.ID == ID).expect("command row")
	}

	let Public = Find(&Model, "workbench.sample.public");

	assert_eq!(Public.Source, "Workbench");

	assert_eq!(Public.Owner, "StockRenderer");

	assert_eq!(Public.Dispatch, "ForwardRenderer");

	assert_eq!(Public.Reply, "None");

	let Api = Find(&Model, "vscode.executeSampleProvider");

	assert_eq!(Api.Source, "ExtHostAPI");

	assert_eq!(Api.Owner, "ExtHost");

	assert_eq!(Api.Dispatch, "ExtHostProxy");

	assert_eq!(Api.Reply, "Reply");

	let ExtHostModule = Find(&Model, "_validateSampleWhenClauses");

	assert_eq!(ExtHostModule.Source, "ExtHostAPI");

	assert_eq!(ExtHostModule.Dispatch, "ExtHostProxy");

	let Target = Find(&Model, "_executeSampleProvider");

	assert_eq!(Target.Source, "Workbench");

	assert_eq!(Target.Owner, "StockRenderer");

	assert_eq!(Target.Dispatch, "AwaitedRenderer");

	assert_eq!(Target.Reply, "Reply");

	assert_eq!(Target.Side, "both");

	assert!(
		Target
			.Derivations
			.iter()
			.any(|Each| Each.as_str() == "oxc:APICommandTarget")
	);

	assert!(
		Target
			.Derivations
			.iter()
			.any(|Each| Each.as_str() == "oxc:registerCommand")
	);

	let Continuous = Find(&Model, "testing.startContinuousSampleRun");

	assert_eq!(Continuous.Source, "Workbench");

	assert_eq!(Continuous.Dispatch, "AwaitedRenderer");

	let Multi = Find(&Model, "sample.multiSide");

	assert_eq!(Multi.Side, "both");

	assert_eq!(Multi.Dispatch, "ForwardRenderer");

	let OnlyManifest = Find(&Model, "publisher.sample.onlyManifest");

	assert_eq!(OnlyManifest.Source, "Extension");

	assert_eq!(OnlyManifest.Owner, "ExtHost");

	assert_eq!(OnlyManifest.Dispatch, "ExtHostProxy");

	assert_eq!(OnlyManifest.Reply, "Reply");

	assert_eq!(OnlyManifest.Side, "unknown");

	let Workbench = Find(&Model, "_workbench.sample");

	assert_eq!(Workbench.Source, "Workbench");

	assert_eq!(Workbench.Dispatch, "Relay");

	assert_eq!(Workbench.Handler_Key, "Relay");

	let Relay = Find(&Model, "workbench.sample.relay");

	assert_eq!(Relay.Source, "Route");

	assert_eq!(Relay.Owner, "StockRenderer");

	assert_eq!(Relay.Dispatch, "Relay");

	assert_eq!(Relay.Reply, "Reply");

	assert_eq!(Relay.Route_Owner, "Sky");

	let Routed = Find(&Model, "workbench.sample.routed");

	assert_eq!(Routed.Source, "Route");

	assert_eq!(Routed.Owner, "Mountain");

	assert_eq!(Routed.Dispatch, "Native");

	let Disabled = Find(&Model, "workbench.sample.disabled");

	assert_eq!(Disabled.Owner, "Disabled");

	assert_eq!(Disabled.Dispatch, "Disabled");

	assert_eq!(Disabled.Reply, "None");

	assert_eq!(Disabled.Reason, "route-state-refused");

	assert!(Model.Findings.iter().all(|Each| Each.Severity != "Error"));
}

use serde_json::Value;

use super::super::{
	super::{Derive, Model, Row},
	Support::Sample,
};
