//! # Fact::Upstream::Contribution::Projection::Test::Render::Renders_Typed_Rust_And_TypeScript_With_Provenance: renders typed Rust and TypeScript outputs with provenance

#[test]
pub fn Fn() {
	let Model = Derive::Fn(
		&Sample::Fn(),
		&Sample_Commands::Fn(),
		&Sample_Menus::Fn(),
		&Sample_Keybindings::Fn(),
		&Sample_Routes::Fn(),
	)
	.expect("derive projection");

	let Rust = Render::Rust::Fn(&Model);

	assert!(Rust.contains("CONTRIBUTION_COMMAND_COUNT"));

	assert!(Rust.contains("CONTRIBUTION_GATEWAY_COUNT"));

	assert!(Rust.contains("pub enum ContributionCommandDispatch"));

	assert!(Rust.contains("pub enum ContributionCommandOwner"));

	assert!(Rust.contains("pub enum ContributionCommandReply"));

	assert!(Rust.contains("pub enum ContributionCommandSource"));

	assert!(Rust.contains("pub Dispatch: ContributionCommandDispatch"));

	assert!(Rust.contains("const STRINGS: &[&'static str] = &["));

	assert!(Rust.contains(
		"pub const CONTRIBUTION_COMMANDS:&[ContributionCommand] = &Build_Commands();"
	));

	assert!(
		Rust.contains("const fn Build_Commands() -> [ContributionCommand;")
	);

	assert!(Rust.contains("publisher.sample.run"));

	assert!(Rust.contains("RunSample"));

	assert!(Rust.contains("Contribution_Gateway_Routed"));

	assert!(Rust.contains("Contribution_Gateway_Arguments"));

	assert!(Rust.contains("Contribution_Gateway_Index"));

	assert!(!Rust.contains("CONTRIBUTION_MENUS"));

	assert!(!Rust.contains("ContributionMenu"));

	assert!(!Rust.contains("CONTRIBUTION_WORKBENCH_COMMAND_IDS"));

	assert!(Rust.contains(Constant::Derived_Provenance::Const));

	let TypeScript = Render::TypeScript::Fn(&Model);

	assert!(TypeScript.contains("CONTRIBUTION_SCHEMA"));

	assert!(TypeScript.contains("CONTRIBUTION_DIGEST"));

	assert!(TypeScript.contains("CONTRIBUTION_SOURCE"));

	assert!(TypeScript.contains("export interface ContributionCommand"));

	assert!(TypeScript.contains("export const CONTRIBUTION_COMMANDS"));

	assert!(TypeScript.contains("export type ContributionCommandDispatch"));

	assert!(TypeScript.contains("export const ContributionCommandOf"));

	assert!(TypeScript.contains("CONTRIBUTION_COMMAND_COUNT"));

	assert!(TypeScript.contains("CONTRIBUTION_GATEWAY_COUNT"));

	assert!(TypeScript.contains(Constant::Derived_Provenance::Const));
}

use super::super::{
	super::{Constant, Derive, Render},
	Support::{
		Sample,
		Sample_Commands,
		Sample_Keybindings,
		Sample_Menus,
		Sample_Routes,
	},
};
