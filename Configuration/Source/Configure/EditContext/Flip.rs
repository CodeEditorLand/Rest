//! # Configure::EditContext::Flip: flip one named boolean option default
//!
//! ## Contract
//!
//! - `Flip(<Text>, <Name>) -> Result<Option<String>, Vec<String>>`: finds the
//!   first `new EditorBooleanOption(<id>, '<Name>', <default>, ...)` and
//!   replaces the default argument with `false`, prepending `Marker`.
//! - `MUST NOT` rewrite twice: a module already containing `Marker` answers
//!   `Ok(None)` (mechanism: `Text.contains`).
//! - Refuses a registration whose name is absent or a default already `false`
//!   with `Ok(None)`, a non-boolean-literal default with `Err`, and parse or
//!   patch errors with `Err` (mechanism: `Result`/`match`).
//!
//! ## Limits
//!
//! - Only the first matching registration is flipped; later matches in the same
//!   text are left unchanged.
//! - Only a `new EditorBooleanOption(...)` whose second argument is a string
//!   literal is recognised.
//! - `Flip` has no path and parses the text as TypeScript (`SourceType::ts()`).

/// Flip the default of one named property.
///
/// # Errors
///
/// Returns the parser or patch diagnostics when the text cannot be parsed or
/// patched, or one message when the default is not a boolean literal.
pub fn Fn(Text: &str, Name: &str) -> Result<Option<String>, Vec<String>> {
	match Text.contains(Marker::Const) {
		true => {
			return Ok(None);
		},

		false => {},
	}

	let Allocator = Allocator::default();

	// `Flip` patches a TypeScript configuration by construction and is given no
	// path, so `ts()` is a fact about its input rather than an assumption - the
	// same answer the other path-less call sites give.
	let Return = Syntactic::TypeScript::Parse::Fn::Fn(
		&Allocator,
		Text,
		Syntactic::TypeScript::Oxc::SourceType::ts(),
	);

	let Errors: Vec<String> =
		Syntactic::TypeScript::Parse::Diagnostics::Fn(&Return);

	match Errors.is_empty() {
		true => {},

		false => {
			return Err(Errors);
		},
	}

	let mut Collector = Collector { Found: Vec::new(), Property: Name, Text };

	Syntactic::TypeScript::Traverse::Fn(&Return.program, &mut Collector);

	let Edit = R!(Take_Some_Or(Collector.Found.first(), Each, {
		return Ok(None);
	}));

	match Edit.Expected.as_str() {
		"true" => {},

		"false" => {
			return Ok(None);
		},

		_ => {
			return Err(vec![format!(
				"{}: the default is `{}`, not a boolean literal",
				Name, Edit.Expected
			)]);
		},
	}

	let Edits = vec![Patch::Edit::PatchEdit {
		Start: Edit.Start,

		End: Edit.End,

		Expected: Edit.Expected.clone(),

		Replacement: "false".to_string(),
	}];

	match Patch::Fn::Fn(Text, &Edits) {
		Ok(Each) => Ok(Some(format!("{}\n{}", Marker::Const, Each))),

		Err(Cause) => Err(vec![format!("{:?}", Cause)]),
	}
}

use Syntactic::{
	Text::Patch,
	TypeScript::{Oxc::Allocator, Traverse::Visit},
};

use super::{Collector::EditContextCollectorRow as Collector, Marker};
