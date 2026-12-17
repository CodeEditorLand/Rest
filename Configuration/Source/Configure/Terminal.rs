//! # Configure::Terminal: flip one schema default, selected by its id string
//!
//! ## What this is
//!
//! Finds the `default: '<from>'` member inside the object property whose id is
//! `Property` (the terminal's `gpuAcceleration` setting) and replaces it with
//! `'<to>'`, prepending the marker.
//!
//! ## Why it exists
//!
//! The default is looked for **inside** the property whose id matches, found by
//! walking the syntax tree: the property is an object key, its `default` is a
//! sibling member of the same object, and the value is a string literal. The
//! previous implementation searched the source text for `'<id>'` and then for
//! `default: '<from>'` after it, which patches nothing - and reports success -
//! the moment the formatting differs, and can match the id inside a comment.
//!
//! ## What it refuses
//!
//! - A property or default that is not there: `None` (`Absent`), because a
//!   registration that moved is a fact, not a silent skip.
//! - A second rewrite: the marker is the evidence.
//! - A parse with errors: the diagnostics are returned.

use oxc_allocator::Allocator;
use oxc_ast::ast::{Expression, ObjectProperty, PropertyKey};
use oxc_ast_visit::{Visit, walk};
use oxc_parser::Parser;
use oxc_span::SourceType;

use crate::Patch;

/// The marker the terminal-configuration module carries.
pub const Marker:&str = "/* [Land] gpuAcceleration default */";

/// The setting whose default is flipped.
pub const Property:&str = "terminal.integrated.gpuAcceleration";

/// Flip one schema default, selecting the property by its id string.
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

	let Parsed = Parser::new(&Allocator, Text, SourceType::ts()).parse();

	let Errors:Vec<String> = R!(Texted_List(Parsed.diagnostics));

	match Errors.is_empty() {
		true => {},

		false => {
			return Err(Errors);
		},
	}

	let mut Finder = Finder { Property:Name, From, Inside:false, Hit:None };

	Finder.visit_program(&Parsed.program);

	let (Start, End) = match Finder.Hit {
		Some(Each) => Each,

		None => {
			return Ok(None);
		},
	};

	let Replacement = format!("'{}'", To);

	match Patch::Fn(
		Text,
		&[Patch::Edit {
			Start:Start as usize,

			End:End as usize,

			Expected:Text[Start as usize..End as usize].to_string(),

			Replacement,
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
