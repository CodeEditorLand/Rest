//! # Configure::Terminal::Default: flip one schema default
//!
//! ## Contract
//!
//! - `Default(<Text>, <Name>, <From>, <To>, <Stamp>) -> Result<Option<String>,
//!   Vec<String>>`: finds the `default: '<From>'` member inside the object
//!   property whose key is `<Name>` and replaces it with `'<To>'`, prepending
//!   `<Stamp>`.
//! - `MUST NOT` rewrite twice: a text already containing `<Stamp>` answers
//!   `Ok(None)` (mechanism: `Text.contains`).
//! - Refuses a missing property or default with `Ok(None)`, and parse or patch
//!   errors with `Err` (mechanism: `Result`/`Option`).
//!
//! ## Limits
//!
//! - The default must be a string literal equal to `<From>`; any other value
//!   answers `Ok(None)`.

/// Flip one schema default, selecting the property by its id string.
///
/// # Errors
///
/// Returns the parser or patch diagnostics when the text cannot be parsed or
/// patched.
pub fn Fn(
	Text:&str,

	Name:&str,

	From:&str,

	To:&str,

	Stamp:&str,
) -> Result<Option<String>, Vec<String>> {
	match Text.contains(Stamp) {
		true => {
			return Ok(None);
		},

		false => {},
	}

	let Allocator = Allocator::default();

	let Parsed = Syntactic::TypeScript::Parse::Fn::Fn(
		&Allocator,
		Text,
		SourceType::ts(),
	);

	let Errors:Vec<String> =
		Syntactic::TypeScript::Parse::Diagnostics::Fn(&Parsed);

	match Errors.is_empty() {
		true => {},

		false => {
			return Err(Errors);
		},
	}

	let mut Finder = Finder { From, Hit:None, Inside:false, Property:Name };

	Syntactic::TypeScript::Traverse::Fn(&Parsed.program, &mut Finder);

	let (Start, End) = R!(Take_Some_Or(Finder.Hit, Each, {
		return Ok(None);
	}));

	let Replacement = format!("'{}'", To);

	match Patch::Fn::Fn(
		Text,
		&[Patch::Edit::Struct {
			End:End as usize,

			Expected:Text[Start as usize..End as usize].to_string(),

			Replacement,

			Start:Start as usize,
		}],
	) {
		Ok(Each) => Ok(Some(format!("{}\n{}", Stamp, Each))),

		Err(Cause) => Err(vec![format!("{:?}", Cause)]),
	}
}

use Syntactic::TypeScript::Oxc::Allocator;
use Syntactic::TypeScript::Traverse::Visit;
use Syntactic::TypeScript::Oxc::SourceType;

use crate::Patch;
use super::Finder::Struct as Finder;
