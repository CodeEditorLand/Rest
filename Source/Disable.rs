//! # Disable: whole-module inert bodies, as data
//!
//! ## What this is
//!
//! The five contribution modules Land does not back with a real service, each
//! named by its path inside the module root, and the inert body that replaces
//! it. `Fn` answers `Disabled`, `AlreadyDisabled` or `NotOwned`.
//!
//! ## Why it exists
//!
//! Output matched these paths with a regular expression built from the list and
//! replaced the whole file. The list is the architecture; the regex was only
//! how it was applied. Keeping the segments as data means the decision is
//! reviewable, and matching on a path-segment boundary means
//! `update.contribution.js` under an unrelated directory is not disabled.
//!
//! ## What it refuses
//!
//! - A suffix match that is not a path segment: the module must end with the
//!   whole segment, not with its tail.
//! - A second disable: the marker in the body is the evidence.
//! - A module not in the list: `NotOwned`, so the caller leaves it alone.
//!
//! Implementation detail: whole-module disabling is a blunt instrument. A
//! contribution module that also registers commands the product uses must be
//! narrowed to a registration overlay, not added here.

/// The text every disabled module contains.
pub const Marker:&str = "[Land] disabled by DisableUnusedServices";

/// The inert body that replaces a disabled module.
pub const Body:&str = "// [Land] disabled by DisableUnusedServices \
                       transform.\nexport default {};\n";

/// The modules this product does not back with a real service.
pub fn Segments() -> Vec<&'static str> {
	vec![
		"workbench/contrib/update/browser/update.contribution.js",
		"workbench/contrib/update/electron-browser/update.contribution.js",
		"workbench/contrib/issue/browser/issue.contribution.js",
		"workbench/contrib/issue/electron-browser/issue.contribution.js",
		"workbench/contrib/userDataSync/browser/userDataSync.contribution.js",
		"workbench/contrib/processExplorer/electron-browser/processExplorer.\
		 contribution.js",
	]
}

/// What one module's body should become.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Outcome {
	/// The module is disabled; this is its new body.
	Disabled(String),

	/// The module already carries the marker.
	AlreadyDisabled,

	/// No segment names this module.
	NotOwned,
}

/// Decide one module's body.
pub fn Fn(Module:&str, Text:&str) -> Outcome {
	let Normalised = Module.replace('\\', "/");

	let Owned = Segments().iter().any(|Each| {
		Normalised == *Each || Normalised.ends_with(&format!("/{}", Each))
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
