//! # Configure::Selected: flip the default a selection names
//!
//! ## Contract
//!
//! - `Fn(&[Selection], <Module>, <Text>) -> Result<Option<String>,
//!   Vec<String>>`: finds the selection whose `Module` equals `<Module>` or is
//!   a path suffix of it, then dispatches by `Subject` to `EditContext::Flip`
//!   (`Boolean`) or `Terminal::Default` (`Schema`).
//! - `MUST` select by property name, never by a line of source text (mechanism:
//!   `EditContext::Flip` matches the registration's name argument, and
//!   `Terminal::Default` matches the schema property key).
//! - Refuses an unselected module with `Ok(None)`, and returns parse or patch
//!   diagnostics as `Err` (mechanism: `Result`).
//!
//! ## Limits
//!
//! - Only `EditorBooleanOption` registrations (`Boolean`) and schema string
//!   defaults (`Schema`) are flipped; other registration shapes are refused as
//!   unselected.
//! - The module comparison normalises `\` to `/` and accepts a path suffix on a
//!   segment boundary, not an arbitrary substring.

/// Flip the default of the property a selection names, if it owns this module.
///
/// # Errors
///
/// Returns the parser or patch diagnostics when the selected module's text
/// cannot be parsed or patched.
pub fn Fn(
	Selections:&[Selection],

	Module:&str,

	Text:&str,
) -> Result<Option<String>, Vec<String>> {

	let Normalised = Hosted::Path::Slash::Fn(Module);

	let Chosen = Selections.iter().find(|Each| {
		Normalised == Each.Module
			|| Normalised.ends_with(&format!("/{}", Each.Module))
	});

	let Selection = R!(Take_Some_Or(Chosen, Each, {
		return Ok(None);
	}));

	match Selection.Subject {
		Subject::Boolean => EditContext::Flip::Fn(Text, &Selection.Property),

		Subject::Schema => {
			Terminal::Default::Fn(
				Text,

				&Selection.Property,

				Terminal::Default_From::Const,

				Terminal::Default_To::Const,

				Terminal::Marker::Const,
			)
		},
	}
}

use super::{
	EditContext,
	Selection::ConfigureSelection as Selection,
	Subject::ConfigureSubject as Subject,
	Terminal,
};
