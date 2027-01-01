//! # Inline::Runtime::Helper::Imported: the helper an import line names
//!
//! ## Contract
//!
//! - `Fn(<Line>) -> Option<(&'static str, String)>`: the helper and local name
//!   an import or require line names, when it names one.
//!
//! ## Limits
//!
//! - Matches single-line default imports and the CommonJS `var/const/let
//!   <Local> = require(...)` form only.

/// The helper and local name an import or require line names, when it names
/// one.
pub(crate) fn Fn(Line:&str) -> Option<(&'static str, String)> {

	let Line = Line.trim();

	// The emitter produces either `import <Local> from "<module>";` or the
	// CommonJS form `var <Local> = require("<module>");` inside ESM output.
	let Local = if let Some(Rest) = Line.strip_prefix("import ") {
		Rest.split_whitespace().next()?.to_string()
	} else if let Some(Rest) = Line
		.strip_prefix("var ")
		.or_else(|| Line.strip_prefix("const "))
		.or_else(|| Line.strip_prefix("let "))

	{
		let mut Parts = Rest.splitn(2, '=');

		let Local = Parts.next()?.trim();

		if !Parts.next()?.trim().starts_with("require(") {
			return None;
		}

		Local.to_string()
	} else {
		return None;
	};

	for Name in Names::Const {
		let mut Quoted = Hosted::Text::Builder::TextBuilderRow::New();

		Quoted.Char('"').Text(&Emitted::Fn(Name)).Char('"');

		if Line.contains(&Quoted.Finish()) {
			return Some((Name, Local));
		}
	}

	None
}

use super::{super::Contract::Names, Emitted};
