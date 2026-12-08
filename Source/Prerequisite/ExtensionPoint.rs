//! # Prerequisite::ExtensionPoint: the extension point registry
//!
//! ## What this is
//!
//! Walks a source tree for `...registerExtensionPoint({ extensionPoint: 'name' })`
//! and collects the names into the list upstream commits as
//! `src/vs/workbench/services/extensions/common/extensionPoints.json`.
//!
//! ## Why it exists
//!
//! The registry is a generated prerequisite the workbench imports. Upstream
//! generates it with the TypeScript compiler API (`ts.forEachChild`); this does
//! the same walk over OXC's AST, which is why it uses a visitor rather than a
//! text scan: a regular expression cannot tell a registration from a comment, a
//! string, or a differently-named member.
//!
//! ## What it refuses
//!
//! - A guessed name: only a string-literal `extensionPoint` property counts.
//! - A silently short list: the caller compares against the committed file, so
//!   a missing name is a test failure rather than a smaller registry.
//! - An unresolved reference: a descriptor built from a parameter or variable is
//!   counted as unresolved and reported, not dropped.

use std::{collections::BTreeSet, path::Path};

use oxc_allocator::Allocator;
use oxc_ast::ast;
use oxc_ast_visit::{Visit, walk};
use oxc_parser::Parser;
use oxc_span::SourceType;

/// The property a descriptor names the extension point with.
const PROPERTY:&str = "extensionPoint";

/// The method that registers one.
const METHOD:&str = "registerExtensionPoint";

/// What one pass found.
pub struct Found {
	/// The names it read.
	pub Names:BTreeSet<String>,

	/// Descriptors it saw but could not resolve.
	pub Unresolved:usize,
}

/// Collect every extension point name registered below `Root`.
pub fn Fn(Root:&Path) -> Result<Found, Vec<String>> {
	let mut Found = Found {
		Names:BTreeSet::new(),

		Unresolved:0,
	};

	let mut Files:Vec<std::path::PathBuf> = Vec::new();

	Collect(Root, &mut Files);

	if Files.is_empty() {
		return Err(vec![format!("No TypeScript sources found in {}.", Root.display())]);
	}

	Files.sort();

	for Each in Files {
		let Text = match std::fs::read_to_string(&Each) {
			Ok(Text) => Text,

			Err(Cause) => {
				return Err(vec![format!("Cannot read {}: {}", Each.display(), Cause)]);
			},
		};

		let Allocator = Allocator::default();

		let Parsed = Parser::new(&Allocator, &Text, SourceType::ts()).parse();

		// A file that does not parse is not a registration site; upstream's
		// extractor reads the same tree with the same tolerance.
		if Parsed.diagnostics.has_errors() {
			continue;
		}

		let mut Collector = Collector {
			Names:&mut Found.Names,

			Unresolved:&mut Found.Unresolved,
		};

		Collector.visit_program(&Parsed.program);
	}

	Ok(Found)
}

/// The names as the JSON array upstream commits.
pub fn Json(Names:&BTreeSet<String>, Eol:&str) -> String {
	let Body = Names
		.iter()
		.map(|Each| format!("\t\"{}\"", Each))
		.collect::<Vec<String>>()
		.join(&format!(",{Eol}"));

	format!("[{Eol}{Body}{Eol}]{Eol}")
}

/// Collect the TypeScript files below a directory.
fn Collect(Directory:&Path, Files:&mut Vec<std::path::PathBuf>) {
	let Entries = match std::fs::read_dir(Directory) {
		Ok(Each) => Each,

		Err(_) => return,
	};

	for Each in Entries.flatten() {
		let Path = Each.path();

		match Path.is_dir() {
			true => Collect(&Path, Files),

			false => {
				let Name = Path.to_string_lossy();

				if Name.ends_with(".ts") && !Name.ends_with(".d.ts") {
					Files.push(Path);
				}
			},
		}
	}
}

/// The registration selection pass.
struct Collector<'a> {
	Names:&'a mut BTreeSet<String>,

	Unresolved:&'a mut usize,
}

impl<'a> Visit<'a> for Collector<'_> {
	fn visit_call_expression(&mut self, It:&ast::CallExpression<'a>) {
		let Registers = match &It.callee {
			ast::Expression::StaticMemberExpression(Member) => {
				Member.property.name == METHOD
			},

			_ => false,
		};

		if Registers {
			match It.arguments.first() {
				Some(ast::Argument::ObjectExpression(Object)) => {
					self.Descriptor(Object);
				},

				// A descriptor held in a variable or parameter: upstream
				// resolves these through call sites; this pass records that it
				// could not rather than inventing a name.
				Some(_) => {
					*self.Unresolved += 1;
				},

				None => {},
			}
		}

		walk::walk_call_expression(self, It);
	}
}

impl Collector<'_> {
	/// Read the name from one object literal.
	fn Descriptor(&mut self, Object:&ast::ObjectExpression<'_>) {
		for Each in &Object.properties {
			let Property = match Each {
				ast::ObjectPropertyKind::ObjectProperty(Value) => Value,

				_ => continue,
			};

			let Key = match &Property.key {
				ast::PropertyKey::StaticIdentifier(Ident) => Ident.name.as_str(),

				ast::PropertyKey::StringLiteral(Text) => Text.value.as_str(),

				_ => continue,
			};

			if Key != PROPERTY {
				continue;
			}

			match &Property.value {
				ast::Expression::StringLiteral(Text) => {
					self.Names.insert(Text.value.to_string());
				},

				_ => {
					*self.Unresolved += 1;
				},
			}
		}
	}
}
