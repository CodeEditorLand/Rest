//! # Configure::Terminal: flip one schema default, selected by its id string
//!
//! ## Contract
//!
//! - `Marker`: the marker a rewritten terminal-configuration module carries.
//! - `Property`: `terminal.integrated.gpuAcceleration`, the setting this
//!   operation flips.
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
//! - Only a static string literal key for `<Name>` and a static `default`
//!   identifier are recognised.
//!
//! Because: the default is found by walking the property's syntax tree, so a
//! reformatted schema or the id inside a comment cannot cause a false patch.

use oxc_allocator::Allocator;
use oxc_ast::ast::{Expression, ObjectProperty, PropertyKey};
use oxc_ast_visit::{Visit, walk};
use oxc_span::SourceType;

use crate::Patch;

/// The marker the terminal-configuration module carries.
pub const Marker:&str = "/* [Land] gpuAcceleration default */";

/// The setting whose default is flipped.
pub const Property:&str = "terminal.integrated.gpuAcceleration";

/// The schema default the flip replaces.
pub const Default_From:&str = "auto";

/// The schema default the flip writes.
pub const Default_To:&str = "off";

/// Flip one schema default, selecting the property by its id string.
///
/// # Errors
///
/// Returns the parser or patch diagnostics when the text cannot be parsed or
/// patched.
pub fn Default(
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

	let Parsed =
		Syntactic::TypeScript::Parse::Fn(&Allocator, Text, SourceType::ts());

	let Errors:Vec<String> = Syntactic::TypeScript::Parse::Diagnostics(&Parsed);

	match Errors.is_empty() {
		true => {},

		false => {
			return Err(Errors);
		},
	}

	let mut Finder = Finder { From, Hit:None, Inside:false, Property:Name };

	Finder.visit_program(&Parsed.program);

	let (Start, End) = R!(Take_Some_Or(Finder.Hit, Each, {
		return Ok(None);
	}));

	let Replacement = format!("'{}'", To);

	match Patch::Fn(
		Text,
		&[Patch::Edit {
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

/// Finds the `default` literal inside the property whose id matches.
struct Finder<'a> {
	Property:&'a str,

	From:&'a str,

	Inside:bool,

	Hit:Option<(u32, u32)>,
}

impl<'a> Visit<'a> for Finder<'_> {
	fn visit_object_property(&mut self, It:&ObjectProperty<'a>) {
		if !self.Inside {
			let Matches = match &It.key {
				PropertyKey::StaticStringLiteral(Each) => {
					Each.value.as_str() == Some(self.Property)
				},

				_ => false,
			};

			if Matches {
				self.Inside = true;

				walk::walk_object_property(self, It);

				self.Inside = false;

				return;
			}
		} else {
			let Named = match &It.key {
				PropertyKey::StaticIdentifier(Each) => {
					Each.name.as_str() == "default"
				},

				_ => false,
			};

			if Named {
				match &It.value {
					Expression::StringLiteral(Each) => {
						if Each.value.as_str() == Some(self.From) {
							self.Hit = Some((Each.span.start, Each.span.end));
						}
					},

					_ => {},
				}
			}
		}

		walk::walk_object_property(self, It);
	}
}
