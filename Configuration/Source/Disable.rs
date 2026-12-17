//! # Disable: a selected capability, realised as an inert contribution
//!
//! ## What this is
//!
//! A selection names a **subject** - a capability or a contribution - and the
//! module that currently realises it. `Fn` answers, for one module, whether a
//! selection owns it and what its body becomes.
//!
//! ## Why it exists
//!
//! The previous shape had the six module paths as this module's own policy and
//! said "the list is the architecture". It is not: the architecture is the set
//! of registered contributions and the capabilities they require. The paths are
//! a physical projection of that, and they drift - one of the six no longer
//! exists at the pinned upstream revision.
//!
//! The policy therefore moved out. A caller supplies selections derived from
//! the graph; this module only knows how to turn one selection into an inert
//! body. It knows nothing about updates, issues, settings sync or the process
//! explorer.
//!
//! `Witness` keeps the six historic paths as a **differential witness**, not as
//! production policy: behaviour is compared against it until a derived
//! selection is qualified.
//!
//! ## What it refuses
//!
//! - A selection whose module locator is not a whole path segment: matching is
//!   on segments, never on the tail of a longer name.
//! - A second disable: the marker in the body is the evidence.
//! - An unselected module: `NotOwned`, so the caller leaves it alone.
//!
//! Implementation detail: whole-module disabling is blunt. A contribution
//! module that also registers commands the product uses must be narrowed to a
//! registration removal, not selected here.

/// What a selection is about, in the architecture rather than in the tree.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Subject {
	/// A capability the product does not provide.
	Capability(&'static str),

	/// A contribution, named by the identity VS Code itself declares.
	Contribution(&'static str),
}

/// One selected subject and the module that currently realises it.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Selection {
	/// What the selection is about.
	pub Subject:Subject,

	/// Where the subject is realised today, as a path inside the module root.
	pub Module:&'static str,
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
			Subject:Subject::Capability("UpdateDelivery"),

			Module:"workbench/contrib/update/browser/update.contribution.js",
		},
		Selection {
			Subject:Subject::Capability("UpdateDelivery"),

			Module:"workbench/contrib/update/electron-browser/update.\
			        contribution.js",
		},
		Selection {
			Subject:Subject::Capability("IssueReporter"),

			Module:"workbench/contrib/issue/browser/issue.contribution.js",
		},
		Selection {
			Subject:Subject::Capability("IssueReporter"),

			Module:"workbench/contrib/issue/electron-browser/issue.\
			        contribution.js",
		},
		Selection {
			Subject:Subject::Capability("SettingsSync"),

			Module:"workbench/contrib/userDataSync/browser/userDataSync.\
			        contribution.js",
		},
		Selection {
			Subject:Subject::Capability("ProcessExplorer"),

			Module:"workbench/contrib/processExplorer/electron-browser/\
			        processExplorer.contribution.js",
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

	let Owned = Selections.iter().any(|Each| {
		Normalised == Each.Module
			|| Normalised.ends_with(&format!("/{}", Each.Module))
	});

	match Owned {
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
