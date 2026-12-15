//! # Facts::Services: the service identifiers VSCode declares, read from its source
//!
//! ## What this is
//!
//! Every `createDecorator<T>('id')` binding in the pinned upstream source: the id the
//! instantiation service resolves by, the symbol that declares it, and the module. The
//! result is `Store::Service::Type` rows for the store's `Service` table.
//!
//! ## Why it exists
//!
//! Mountain and Maintain need VSCode's service ids as data. Hand-written lists are a
//! second declaration of something the source already states, and a text scan cannot
//! tell a real declaration from a comment or a string. OXC answers from the AST, and
//! the answer goes into redb - not into a JSON file that is one `rm` away from gone.
//!
//! ## What it refuses
//!
//! - A file that does not parse: skipped, never guessed at.
//! - A test fixture: `createDecorator('A')` in a test is not part of the product's
//!   service surface.
//! - A `createDecorator` call whose first argument is not a string literal: not a
//!   declared service id.

use std::path::Path;

use oxc_allocator::Allocator;
use oxc_ast::ast::{Argument, BindingPattern, Expression, VariableDeclarator};
use oxc_ast_visit::{Visit, walk};
use oxc_parser::Parser;

use crate::Layout;

/// Derive the service identifiers as store records.
pub fn Fn(Paths:&Layout::Struct) -> anyhow::Result<Vec<Store::Service::Type>> {
	let Root = Path::new(Paths.Dependency).join(Paths.Source);

	let mut Found:Vec<Store::Service::Type> = Vec::new();

	for Each in walkdir::WalkDir::new(&Root) {
		let Entry = match Each {
			Ok(Each) => Each,

			Err(_) => continue,
		};

		if !Entry.file_type().is_file() {
			continue;
		}

		let Path = Entry.path();

		if crate::Classify::Extension::Fn(Path) != Some("ts") {
			continue;
		}

		let Text = match std::fs::read_to_string(Path) {
			Ok(Each) => Each,

			Err(_) => continue,
		};

		let Relative = Path
			.strip_prefix(&Root)
			.map(|Each| Each.to_string_lossy().replace('\\', "/"))
			.unwrap_or_default();

		// Test fixtures declare decorators too (`createDecorator('A')`), and a
		// service id that only a test uses is not part of the product's surface.
		if Relative.contains("/test/") || Relative.starts_with("test/") {
			continue;
		}

		let Allocator = Allocator::default();

		let Kind = crate::Classify::SourceType::Fn(&Path.to_string_lossy());

		let Parsed = Parser::new(&Allocator, &Text, Kind).parse();

		if !Parsed.diagnostics.is_empty() {
			continue;
		}

		let mut Collector = Collector {
			File:Relative,

			Out:Vec::new(),
		};

		Collector.visit_program(&Parsed.program);

		Found.extend(Collector.Out);
	}

	Found.sort_by(|A, B| (A.Id.clone(), A.Module.clone()).cmp(&(B.Id.clone(), B.Module.clone())));

	Found.dedup_by(|A, B| A.Id == B.Id && A.Module == B.Module);

	Ok(Found)
}

/// Collects `createDecorator('...')` bindings from anywhere in a module.
struct Collector {
	File:String,

	Out:Vec<Store::Service::Type>,
}

impl<'a> Visit<'a> for Collector {
	fn visit_variable_declarator(&mut self, It:&VariableDeclarator<'a>) {
		if let Some(Expression::CallExpression(Call)) = &It.init {
			if let Expression::Identifier(Callee) = &Call.callee {
				if Callee.name == "createDecorator" {
					if let Some(Argument::StringLiteral(First)) = Call.arguments.first() {
						if let Some(Id) = First.value.as_str() {
							let Symbol = match &It.id {
								BindingPattern::BindingIdentifier(One) => {
									One.name.to_string()
								}

								_ => String::new(),
							};

							self.Out.push(Store::Service::Type {
								Id:Id.to_string(),

								Symbol,

								Module:self.File.clone(),

								Side:String::from("unknown"),

								Dependents:0,

								Resolution:Store::Service::Resolution {
									Mechanism:String::from("createDecorator"),

									Module:String::from(
										"vs/platform/instantiation/common/instantiation.ts",
									),

									Key:String::from("Id"),

									Evidence:String::from("createDecorator('...')"),
								},

								Derivation:String::from("oxc:createDecorator"),
							});
						}
					}
				}
			}
		}

		walk::walk_variable_declarator(self, It);
	}
}
