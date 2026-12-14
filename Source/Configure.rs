//! # Configure: flipping a registered option's default, by its name
//!
//! ## What this is
//!
//! Finds a `new EditorBooleanOption(<id>, '<name>', <default>, ...)`
//! construction and replaces its default argument with `false`, prepending a
//! marker. The option is selected by its **name string**, not by the numeric id
//! and not by a line of source text.
//!
//! ## Why it exists
//!
//! The transform this replaces flipped `editor.editContext`'s default by
//! matching the emitted text around the registration. The name is the stable
//! part of that registration; the id, the formatting and the surrounding
//! arguments are not. Selecting on the name means an upstream id renumbering is
//! not a silent miss, and a registration that has moved is reported as absent
//! rather than left unpatched.
//!
//! ## What it refuses
//!
//! - A registration whose name is absent: `None`, so the caller can report it.
//! - A default that is already `false`: `None`, because the mutation is done.
//! - A non-boolean default: refused rather than overwritten, because the shape
//!   is not the one this operation understands.
//! - A parse with errors: the diagnostics are returned.
//!
//! Implementation detail: the visitor collects every `NewExpression`, so the
//! registration is found wherever it sits - object literal, call argument or
//! module top level. Only the default argument's span is replaced.

use oxc_allocator::Allocator;
use oxc_ast::ast::{
	Argument,
	Expression,
	NewExpression,
	ObjectProperty,
	PropertyKey,
};
use oxc_ast_visit::{Visit, walk, walk::walk_new_expression};
use oxc_parser::Parser;
use oxc_span::{GetSpan, SourceType};

use crate::Patch;

/// The marker the rewritten module carries.
pub const Marker:&str = "/* __LAND_FORCE_TEXTAREA_INPUT__ */";

/// The option this operation knows how to flip.
pub const EditContext:&str = "editContext";

/// One replacement of a boolean default.
struct Edit {
	Start:usize,

	End:usize,

	Expected:String,
}

/// Collects the default argument of the named option registration.
struct Collector<'a> {
	Text:&'a str,

	Property:&'a str,

	Found:Vec<Edit>,
}

impl<'a, 'ast> Visit<'ast> for Collector<'a> {
	fn visit_new_expression(&mut self, Node:&NewExpression<'ast>) {
		let Named = match &Node.callee {
			Expression::Identifier(Each) => Each.name == "EditorBooleanOption",

			_ => false,
		};

		match Named {
			true => self.Argument(Node),

			false => {},
		}

		walk_new_expression(self, Node);
	}
}

impl<'a> Collector<'a> {
	/// Record the default argument when the option name matches.
	fn Argument(&mut self, Node:&NewExpression) {
		let Arguments = &Node.arguments;

		let Name = match Arguments.get(1) {
			Some(Argument::StringLiteral(Each)) => Each.value.as_str(),

			_ => None,
		};

		match Name {
			Some(Each) => {
				match Each == EditContext {
					true => {},

					false => {
						return;
					},
				}
			},

			None => {
				return;
			},
		}

		let Default = match Arguments.get(2) {
			Some(Each) => Each,

			None => {
				return;
			},
		};

		let Span = Default.span();

		let Start = Span.start as usize;

		let End = Span.end as usize;

		let Expected = match self.Text.get(Start..End) {
			Some(Each) => Each.to_string(),

			None => {
				return;
			},
		};

		self.Found.push(Edit { Start, End, Expected });
	}
}

/// Flip the option's default, or report that there is nothing to flip.
pub fn Fn(Text:&str, FilePath:&str) -> Result<Option<String>, Vec<String>> {
	Flip(Text, EditContext).map_err(|Each| {
		Each.into_iter()
			.map(|Message| format!("{}: {}", FilePath, Message))
			.collect()
	})
}

/// Flip the default of one named property.
pub fn Flip(
	Text:&str,

	Property:&'static str,
) -> Result<Option<String>, Vec<String>> {
	match Text.contains(Marker) {
		true => {
			return Ok(None);
		},

		false => {},
	}

	let Allocator = Allocator::default();

	// `Flip` patches a TypeScript configuration by construction and is given no path,
	// so `ts()` is a fact about its input rather than an assumption - the same answer
	// the other path-less call sites give.
	let Return = Parser::new(&Allocator, Text, crate::Classify::SourceType::ts())
	.parse();

	let Errors:Vec<String> =
		Return.diagnostics.iter().map(|Each| Each.to_string()).collect();

	match Errors.is_empty() {
		true => {},

		false => {
			return Err(Errors);
		},
	}

	let mut Collector = Collector { Text, Property, Found:Vec::new() };

	Collector.visit_program(&Return.program);

	let Edit = match Collector.Found.first() {
		Some(Each) => Each,

		None => {
			return Ok(None);
		},
	};

	match Edit.Expected.as_str() {
		"true" => {},

		"false" => {
			return Ok(None);
		},

		_ => {
			return Err(vec![format!(
				"{}: the default is `{}`, not a boolean literal",
				Property, Edit.Expected
			)]);
		},
	}

	let Edits = vec![Patch::Edit {
		Start:Edit.Start,

		End:Edit.End,

		Expected:Edit.Expected.clone(),

		Replacement:"false".to_string(),
	}];

	match Patch::Fn(Text, &Edits) {
		Ok(Each) => Ok(Some(format!("{}\n{}", Marker, Each))),

		Err(Cause) => Err(vec![format!("{:?}", Cause)]),
	}
}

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
		Property:EditContext,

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

	Flip(Text, Selection.Property)
}

/// The marker the terminal-configuration module carries.
pub const TerminalMarker:&str = "/* [Land] gpuAcceleration default */";

/// The setting whose default is flipped.
pub const TerminalProperty:&str = "terminal.integrated.gpuAcceleration";

/// Flip one schema default, selecting the property by its id string.
///
/// The default is looked for **inside** the property whose id matches, found by
/// walking the syntax tree: the property is an object key, its `default` is a
/// sibling member of the same object, and the value is a string literal. The
/// previous implementation searched the source text for `'<id>'` and then for
/// `default: '<from>'` after it, which patches nothing - and reports success -
/// the moment the formatting differs, and can match the id inside a comment.
///
/// The answer is `Absent` when the property or its default is not there: a
/// registration that moved is a fact, not a silent skip.
pub fn Default(
	Text:&str,

	Property:&str,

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

	let Errors:Vec<String> =
		Parsed.diagnostics.iter().map(|Each| Each.to_string()).collect();

	match Errors.is_empty() {
		true => {},

		false => {
			return Err(Errors);
		},
	}

	let mut Finder = Finder { Property, From, Inside:false, Hit:None };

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
				PropertyKey::StringLiteral(Each) => {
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
				if let Expression::StringLiteral(Each) = &It.value {
					if Each.value.as_str() == Some(self.From) {
						self.Hit = Some((Each.span.start, Each.span.end));
					}
				}
			}
		}

		walk::walk_object_property(self, It);
	}
}
