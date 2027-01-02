//! # Fact::Upstream::Contribution::Projection::Model: the typed contribution registry derived from the existing facts
//!
//! ## Contract
//!
//! - `Struct`: the typed model with schema, digest, command/menu/keybinding/
//!   when-clause/configuration/view/activation/section rows and findings.
//!
//! ## Limits
//!
//! - Data declaration only; `Derive::Fn` fills it and `Canonical::Fn` hashes it.

/// The typed contribution registry derived from the existing facts.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Struct {
	pub Schema: String,

	pub Digest: String,

	pub Commands: Vec<Row::Command::Struct>,

	pub Menus: Vec<Row::Menu::Struct>,

	pub Keybindings: Vec<Row::Keybinding::Struct>,

	pub When_Clauses: Vec<Row::When_Clause::Struct>,

	pub Configurations: Vec<Row::Configuration::Struct>,

	pub Views: Vec<Row::View::Struct>,

	pub Activations: Vec<Row::Activation::Struct>,

	pub Sections: Vec<Row::Section::Struct>,

	pub Findings: Vec<Finding>,
}

use super::Row;

use super::super::ConfigurationModel::Finding;
