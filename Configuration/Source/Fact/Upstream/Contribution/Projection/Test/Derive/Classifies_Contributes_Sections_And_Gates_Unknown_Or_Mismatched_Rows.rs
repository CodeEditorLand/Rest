//! # Fact::Upstream::Contribution::Projection::Test::Derive::Classifies_Contributes_Sections_And_Gates_Unknown_Or_Mismatched_Rows: derive test: classifies contributes sections and gates unknown or mismatched rows

#[test]
pub fn Fn() {
	let mut Fact = Sample::Fn();

	Fact["Extensions"][0]["Sections"] = serde_json::json!([
		{"Count": 1, "Name": "commands"},

		{"Count": 1, "Name": "problemMatchers"}
	]);

	Fact["Extensions"][0]["SectionEntries"] = serde_json::json!([
		{"Group": "", "ID": "publisher.sample.run", "Index": 0, "Section": "commands", "Value": {"command": "publisher.sample.run"}},

		{"Group": "", "ID": "matcher.one", "Index": 0, "Section": "problemMatchers", "Value": {"name": "matcher.one"}}
	]);

	let Model = Derive::Fn(
		&Fact,
		&Sample_Commands::Fn(),
		&Sample_Menus::Fn(),
		&Sample_Keybindings::Fn(),
		&Sample_Routes::Fn(),
	)
	.expect("derive projection");

	let Commands = Model
		.Sections
		.iter()
		.find(|Each| Each.Name == "commands")
		.expect("commands section row");

	assert_eq!(Commands.Route, "Typed");

	assert_eq!(Commands.Extensions, 1);

	assert_eq!(Commands.Count, 1);

	assert_eq!(Commands.Entries, 1);

	let Matchers = Model
		.Sections
		.iter()
		.find(|Each| Each.Name == "problemMatchers")
		.expect("problem matchers section row");

	assert_eq!(Matchers.Route, "Stock");

	let Rust = Render::Rust::Fn(&Model);

	assert!(Rust.contains("CONTRIBUTION_KEYBINDINGS"));

	assert!(Rust.contains("CONTRIBUTION_SECTIONS"));

	assert!(Rust.contains("ContributionKeybinding"));

	let TypeScript = Render::TypeScript::Fn(&Model);

	assert!(TypeScript.contains("CONTRIBUTION_KEYBINDINGS"));

	assert!(TypeScript.contains("CONTRIBUTION_SECTIONS"));

	let mut Unknown = Fact.clone();

	Unknown["Extensions"][0]["Sections"][1]["Name"] =
		serde_json::json!("unknownSection");

	Unknown["Extensions"][0]["SectionEntries"][1]["Section"] =
		serde_json::json!("unknownSection");

	let Unknown_Model = Derive::Fn(
		&Unknown,
		&Sample_Commands::Fn(),
		&Sample_Menus::Fn(),
		&Sample_Keybindings::Fn(),
		&Sample_Routes::Fn(),
	)
	.expect("derive unknown section");

	assert!(Unknown_Model.Findings.iter().any(|Each| {
		Each.Code == "UnknownContributionSection" && Each.Severity == "Error"
	}));

	let mut Mismatch = Fact.clone();

	Mismatch["Extensions"][0]["Sections"][0]["Count"] = serde_json::json!(2);

	let Mismatch_Model = Derive::Fn(
		&Mismatch,
		&Sample_Commands::Fn(),
		&Sample_Menus::Fn(),
		&Sample_Keybindings::Fn(),
		&Sample_Routes::Fn(),
	)
	.expect("derive mismatched section");

	assert!(Mismatch_Model.Findings.iter().any(|Each| {
		Each.Code == "SectionEntryCountMismatch" && Each.Severity == "Error"
	}));
}

use super::super::{
	super::{Derive, Render},
	Support::{
		Sample,
		Sample_Commands,
		Sample_Keybindings,
		Sample_Menus,
		Sample_Routes,
	},
};
