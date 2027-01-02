//! # Fact::Upstream::Contribution::Projection::Test::Derive::Reports_Unresolved_References_As_Warnings: derive test: reports unresolved references as warnings

#[test]
pub fn Fn() {
	let Menus = serde_json::json!([
		{
			"Command": "publisher.sample.missing",
			"Group": "",
			"Line": 1,
			"Module": "vs/sample/missing.ts",
			"When": ""
		}
	]);

	assert!(
		Derive::Fn(
			&Sample::Fn(),
			&Sample_Commands::Fn(),
			&Menus,
			&Sample_Keybindings::Fn(),
			&Sample_Routes::Fn(),
		)
		.expect("derive projection")
		.Findings
		.iter()
		.any(|Each| Each.Code == "UnresolvedMenuCommand")
	);
}

use super::super::{
	super::Derive,
	Support::{Sample, Sample_Commands, Sample_Keybindings, Sample_Routes},
};
