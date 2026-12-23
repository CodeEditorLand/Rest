//! # Disable: a selected capability, realised as an inert contribution
//!
//! ## Contract
//!
//! - `Subject`: what a selection is about: `Capability(<ID>)` or
//!   `Contribution(<ID>)`; the name is owned text so a store resolver can build
//!   it.
//! - `Selection`: one selected `Subject` and the owned `Module` path that
//!   realises it.
//! - `Marker`: the text every disabled module contains.
//! - `Body`: the inert module body that replaces a disabled module.
//! - `Witness() -> Vec<Selection>`: the six historic module paths, kept as a
//!   differential witness rather than production policy.
//! - `Fn(&[Selection], <Module>, <Text>) -> Outcome`: disables `<Module>` when
//!   a selection names it, and answers `NotOwned` otherwise.
//! - `MUST` match a module on whole path segments, never on the tail of a
//!   longer name (mechanism: equality or `/{Module}` suffix).
//! - Refuses a second disable with `AlreadyDisabled` and an unselected module
//!   with `NotOwned` (mechanism: `Outcome`/`match`).
//!
//! ## Limits
//!
//! - Whole-module disabling is blunt: a contribution module that also registers
//!   commands the product uses must be narrowed to a registration removal, not
//!   selected here.
//! - `Witness` is a differential witness, not the production selection input.
//! - `Subject` and `Module` are owned `String`s so a resolver can build them;
//!   a `Disable` Freeze row resolves these selections from the store through
//!   `Server::Product` (`Disable_Row`: `Target` is the module and `Key`/`Value`
//!   carry the subject name and kind).
//!
//! Because: the architecture is the set of registered contributions and the
//! capabilities they require, and the module paths are a drifting projection of
//! it.

/// What a selection is about, in the architecture rather than in the tree.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Subject {
	/// A capability the product does not provide.
	Capability(String),

	/// A contribution, named by the identity VS Code itself declares.
	Contribution(String),
}

/// One selected subject and the module that currently realises it.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Selection {
	/// What the selection is about.
	pub Subject:Subject,

	/// Where the subject is realised today, as a path inside the module root.
	pub Module:String,
}

/// The text every disabled module contains.
pub const Marker:&str = "[Land] disabled by DisableUnusedServices";

/// The inert body that replaces a disabled module.
pub const Body:&str = "// [Land] disabled by DisableUnusedServices \
                       transform.\nexport default {};\n";

/// The six historic modules, kept as a differential witness.
///
/// These are the paths the retired transform pipeline named by hand. They are
/// evidence for comparing the old behaviour with a derived selection, and must
/// not be the production input once the graph is qualified.
pub fn Witness() -> Vec<Selection> {
	vec![
		Selection {
			Subject:Subject::Capability("UpdateDelivery".to_string()),

			Module:"workbench/contrib/update/browser/update.contribution.js"
				.to_string(),
		},
		Selection {
			Subject:Subject::Capability("UpdateDelivery".to_string()),

			Module:"workbench/contrib/update/electron-browser/update.\
			        contribution.js"
				.to_string(),
		},
		Selection {
			Subject:Subject::Capability("IssueReporter".to_string()),

			Module:"workbench/contrib/issue/browser/issue.contribution.js"
				.to_string(),
		},
		Selection {
			Subject:Subject::Capability("IssueReporter".to_string()),

			Module:"workbench/contrib/issue/electron-browser/issue.\
			        contribution.js"
				.to_string(),
		},
		Selection {
			Subject:Subject::Capability("SettingsSync".to_string()),

			Module:"workbench/contrib/userDataSync/browser/userDataSync.\
			        contribution.js"
				.to_string(),
		},
		Selection {
			Subject:Subject::Capability("ProcessExplorer".to_string()),

			Module:"workbench/contrib/processExplorer/electron-browser/\
			        processExplorer.contribution.js"
				.to_string(),
		},
	]
}

/// What one module's body should become.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Outcome {
	/// The module is disabled; this is its new body.
	Disabled(String),

	/// The module already carries the marker.
	AlreadyDisabled,

	/// No selection names this module.
	NotOwned,
}

/// Decide one module's body from the selected subjects.
pub fn Fn(Selections:&[Selection], Module:&str, Text:&str) -> Outcome {
	let Normalised = Module.replace('\\', "/");

	match Selections.iter().any(|Each| {
		Normalised == Each.Module
			|| Normalised.ends_with(&format!("/{}", Each.Module))
	}) {
		false => {
			return Outcome::NotOwned;
		},

		true => {},
	}

	match Text.contains(Marker) {
		true => Outcome::AlreadyDisabled,

		false => Outcome::Disabled(Body.to_string()),
	}
}
