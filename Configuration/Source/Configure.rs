//! # Configure: flipping a registered option's default, by its name
//!
//! ## Contract
//!
//! - `Selection`: one selected configuration property (`Subject`, `Property`)
//!   and the module path that registers it (`Module`); `Property` and `Module`
//!   are owned text so a store resolver can build them.
//! - `Subject`: the registration shape the selection names - `Boolean` for a
//!   `new EditorBooleanOption(...)` default, `Schema` for a schema property's
//!   string `default`.
//! - `Witness() -> Vec<Selection>`: the one historic selection for
//!   `editContext`, kept as a differential witness.
//! - `Selected(&[Selection], <Module>, <Text>) -> Result<Option<String>,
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
//! - `Property` and `Module` are owned `String`s so a resolver can build them;
//!   the flip target is fixed by `EditContext::Flip` / `Terminal::Default`, so
//!   a selection carries no desired value, only the property, module and
//!   registration shape.
//! - The module comparison normalises `\` to `/` and accepts a path suffix on a
//!   segment boundary, not an arbitrary substring.
//!
//! Because: a product can flip a default without editing upstream source, and
//! an upstream renumbering or reformat is reported as absent rather than left
//! unpatched.

pub mod EditContext;

pub mod Terminal;

/// Which kind of configuration registration a selection names.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Subject {
	/// A `new EditorBooleanOption(...)` registration whose default is boolean.
	Boolean,

	/// A schema object property whose `default` is a string literal.
	Schema,
}

/// One selected configuration property and the module that registers it.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Selection {
	/// The registration shape the property lives in.
	pub Subject:Subject,

	/// The property name the registration declares.
	pub Property:String,

	/// Where the registration lives today, as a path inside the module root.
	pub Module:String,
}

/// The one historic selection, kept as a differential witness.
pub fn Witness() -> Vec<Selection> {
	vec![Selection {
		Subject:Subject::Boolean,

		Property:EditContext::Property.to_string(),

		Module:"vs/editor/common/config/editorOptions.js".to_string(),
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

	match Selection.Subject {
		Subject::Boolean => EditContext::Flip(Text, &Selection.Property),

		Subject::Schema => {
			Terminal::Default(
				Text,
				&Selection.Property,
				Terminal::Default_From,
				Terminal::Default_To,
				Terminal::Marker,
			)
		},
	}
}
