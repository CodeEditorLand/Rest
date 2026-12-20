//! # Configure: flipping a registered option's default, by its name
//!
//! ## Contract
//!
//! - `Selection`: one selected configuration property (`Property`) and the
//!   module path that registers it (`Module`).
//! - `Witness() -> Vec<Selection>`: the one historic selection for
//!   `editContext`, kept as a differential witness.
//! - `Selected(&[Selection], <Module>, <Text>) -> Result<Option<String>,
//!   Vec<String>>`: finds the selection whose `Module` equals `<Module>` or is
//!   a path suffix of it, then delegates to `EditContext::Flip`.
//! - `MUST` select by property name, never by a line of source text (mechanism:
//!   `EditContext::Flip` matches the registration's name argument).
//! - Refuses an unselected module with `Ok(None)`, and returns parse or patch
//!   diagnostics as `Err` (mechanism: `Result`).
//!
//! ## Limits
//!
//! - Only `EditorBooleanOption` registrations are flipped; the `Terminal` child
//!   is declared here but `Selected` never dispatches to it.
//! - The module comparison normalises `\` to `/` and accepts a path suffix on a
//!   segment boundary, not an arbitrary substring.
//!
//! Because: a product can flip a default without editing upstream source, and
//! an upstream renumbering or reformat is reported as absent rather than left
//! unpatched.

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
///
/// # Errors
///
/// Returns the parser or patch diagnostics when the selected module's text
/// cannot be parsed or patched.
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

	let Selection = R!(Take_Some_Or(Chosen, Each, {
		return Ok(None);
	}));

	EditContext::Flip(Text, Selection.Property)
}
