//! # Configure: flipping a registered option's default, by its name
//!
//! ## What this is
//!
//! The two configuration flips, each its own module: `EditContext` (a
//! `new EditorBooleanOption(<id>, '<name>', <default>, ...)` default, selected
//! by its name string) and `Terminal` (one schema `default:` inside the
//! property whose id matches). Shared here: `Selection`/`Witness`/`Selected`,
//! the product policy that says which property a module registers.
//!
//! ## Why it exists
//!
//! A product should be able to flip a default without editing upstream source:
//! the option is selected by its name or id string, never by a line of text, so
//! an upstream renumbering or reformat is reported as absent rather than left
//! unpatched.
//!
//! ## What it refuses
//!
//! - A registration whose name is absent: `None`, so the caller can report it.
//! - A default that is already the target value: `None`, because the mutation
//!   is done.
//! - A parse with errors: the diagnostics are returned.
//!
//! ## Schema index
//!
//! `Configure` declares the product selection and two children: `EditContext`,
//! `Terminal`.

pub mod EditContext;

pub mod Terminal;

/// One selected configuration property and the module that registers it.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Selection {
	/// The property name the registration declares.
	pub Property:&'static str,

	/// Where the registration lives today, as a path inside the module root.
	pub Module:&'static str,
}

/// The one historic selection, kept as a differential witness.
pub fn Witness() -> Vec<Selection> {
	vec![Selection {
		Property:EditContext::Property,

		Module:"vs/editor/common/config/editorOptions.js",
	}]
}

/// Flip the default of the property a selection names, if it owns this module.
pub fn Selected(
	Selections:&[Selection],

	Module:&str,

	Text:&str,
) -> Result<Option<String>, Vec<String>> {
	let Normalised = Module.replace('\\', "/");

	let Chosen = Selections.iter().find(|Each| {
		Normalised == Each.Module
			|| Normalised.ends_with(&format!("/{}", Each.Module))
	});

	let Selection = match Chosen {
		Some(Each) => Each,

		None => {
			return Ok(None);
		},
	};

	EditContext::Flip(Text, Selection.Property)
}
