//! # Fact::Upstream::Contribution::Projection::Test::Store::Check_Accepts_Fresh_Bytes_And_Refuses_Stale_Bytes: store check test: accepts fresh bytes and refuses stale bytes

#[test]
pub fn Fn() {
	let Facts = std::env::temp_dir()
		.join(format!("land-contribution-projection-{}", std::process::id()));

	std::fs::create_dir_all(&Facts).expect("temp facts dir");

	let Store = Facts.join("facts.redb");

	Store::Contract::Command::Write(
		&Store,
		&[
			Store::Contract::Command::Type {
				ID: String::from("publisher.sample.run"),
				Module: String::from("vs/sample/run.ts"),
				Line: Some(10),
				SourceSHA256: Some(String::from("00")),
				Side: String::from("browser"),
				Derivation: String::from("oxc:toAction"),
			},
			Store::Contract::Command::Type {
				ID: String::from("publisher.sample.run"),
				Module: String::from("vs/sample/other.ts"),
				Line: Some(20),
				SourceSHA256: Some(String::from("11")),
				Side: String::from("browser"),
				Derivation: String::from("oxc:toAction"),
			},
		],
	)
	.expect("seed commands");

	Store::Inventory::Menu::Write(
		&Store,
		&[Store::Inventory::Menu::Type {
			Command: String::from("publisher.sample.run"),
			Group: String::from("1_run"),
			When: String::from("editorTextFocus"),
			Module: String::from("vs/sample/run.ts"),
			Line: Some(30),
		}],
	)
	.expect("seed menus");

	Store::Inventory::Keybinding::Write(
		&Store,
		&[Store::Inventory::Keybinding::Type {
			Command: String::from("publisher.sample.run"),
			Key: String::from("ctrl+shift+r"),
			When: String::from("editorTextFocus"),
			Platform: String::new(),
			Module: String::from("vs/sample/run.ts"),
			Line: Some(31),
		}],
	)
	.expect("seed keybindings");

	let Model = Derive::Fn(
		&Sample::Fn(),
		&Sample_Commands::Fn(),
		&Sample_Menus::Fn(),
		&Sample_Keybindings::Fn(),
		&[],
	)
	.expect("derive projection");

	let Rust = Render::Rust::Fn(&Model);

	let TypeScript = Render::TypeScript::Fn(&Model);

	assert!(Check::Fn(&Store, &Sample::Fn(), &Rust, &TypeScript).is_ok());

	assert!(Check::Fn(&Store, &Sample::Fn(), &Rust, "stale").is_err());

	let _ = std::fs::remove_dir_all(&Facts);
}

use super::super::{
	super::{Derive, Render, Store::Check},
	Support::{Sample, Sample_Commands, Sample_Keybindings, Sample_Menus},
};
