//! # Facts::Services: the service identifiers VSCode declares, read from its source
//!
//! ## What this is
//!
//! Every `createDecorator<T>('id')` binding in the pinned upstream source: the
//! id the instantiation service resolves by, the symbol that declares it, the
//! module, the line and the file digest - plus the two model fields that make
//! it more than a parse result: the side the module belongs to and how many
//! modules reference the symbol.
//!
//! ## Why it exists
//!
//! Mountain and Maintain need VSCode's service ids as data. Hand-written lists
//! are a second declaration of something the source already states, and a text
//! scan cannot tell a real declaration from a comment or a string. OXC answers
//! from the AST, and the answer goes into redb - not into a JSON file that is
//! one `rm` away from gone.
//!
//! The record carries evidence (module, line, file digest) and model (side,
//! dependents) together; `Scanned` and `Skipped` are the coverage of the
//! derivation, so a reader knows how much of the tree the claim rests on.
//!
//! ## What it refuses
//!
//! - A file that does not parse: counted as skipped, never guessed at.
//! - A test fixture: `createDecorator('A')` in a test is not part of the
//!   product's service surface.
//! - A `createDecorator` call whose first argument is not a string literal: not
//!   a declared service id.

use std::{
	collections::{HashMap, HashSet},
	path::Path,
};

use oxc_allocator::Allocator;
use oxc_ast::ast::{
	Argument,
	BindingPattern,
	Expression,
	IdentifierReference,
	VariableDeclarator,
};
use oxc_ast_visit::{Visit, walk};
use oxc_parser::Parser;
use oxc_span::GetSpan;

use crate::Layout;

/// The derived records and how much of the tree they rest on.
pub struct Outcome {
	pub Services:Vec<Store::Service::Type>,

	pub Scanned:usize,

	pub Skipped:usize,
}

/// Derive the service identifiers as store records.
pub fn Fn(Paths:&Layout::Struct) -> anyhow::Result<Outcome> {
	let Root = Path::new(Paths.Dependency).join(Paths.Source);

	let mut Declared:Vec<(String, String, String, u32, String)> = Vec::new();

	// One set of referencing files per identifier name: the substitution cost
	// of a service is how many modules name its symbol.
	let mut References:HashMap<String, HashSet<String>> = HashMap::new();

	let mut Scanned = 0usize;

	let mut Skipped = 0usize;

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

		let Relative = Path
			.strip_prefix(&Root)
			.map(|Each| Each.to_string_lossy().replace('\\', "/"))
			.unwrap_or_default();

		// Test fixtures declare decorators too (`createDecorator('A')`), and a
		// service id that only a test uses is not part of the product's
		// surface.
		if Relative.contains("/test/") || Relative.starts_with("test/") {
			continue;
		}

		let Text = match std::fs::read_to_string(Path) {
			Ok(Each) => Each,

			Err(_) => {
				Skipped += 1;

				continue;
			},
		};

		let Sha = match Store::Publish::Digest(Path) {
			Ok(Each) => Each,

			Err(_) => {
				Skipped += 1;

				continue;
			},
		};

		let Allocator = Allocator::default();

		let Kind = crate::Classify::SourceType::Fn(&Path.to_string_lossy());

		let Parsed = Parser::new(&Allocator, &Text, Kind).parse();

		if !Parsed.diagnostics.is_empty() {
			Skipped += 1;

			continue;
		}

		Scanned += 1;

		let mut Collector =
			Collector { Text:&Text, Services:Vec::new(), Names:HashSet::new() };

		Collector.visit_program(&Parsed.program);

		for (Id, Symbol, Line) in Collector.Services {
			Declared.push((Id, Symbol, Relative.clone(), Line, Sha.clone()));
		}

		for Name in Collector.Names {
			References.entry(Name).or_default().insert(Relative.clone());
		}
	}

	let mut Services:Vec<Store::Service::Type> = Declared
		.into_iter()
		.map(|(Id, Symbol, Module, Line, SourceSha256)| {
			let Dependents = References
				.get(&Symbol)
				.map(|Files| {
					let Own = if Files.contains(&Module) { 1 } else { 0 };

					Files.len().saturating_sub(Own)
				})
				.unwrap_or(0);

			Store::Service::Type {
				Id,

				Symbol,

				Module:Module.clone(),

				Line:Some(Line),

				SourceSha256:Some(SourceSha256),

				Side:Side_Of(&Module),

				Dependents,

				Resolution:Store::Service::Resolution {
					Mechanism:String::from("createDecorator"),

					Module:String::from(
						"vs/platform/instantiation/common/instantiation.ts",
					),

					Key:String::from("Id"),

					Evidence:String::from("createDecorator('...')"),
				},

				Derivation:String::from("oxc:createDecorator"),
			}
		})
		.collect();

	Services.sort_by(|A, B| {
		(A.Id.clone(), A.Module.clone()).cmp(&(B.Id.clone(), B.Module.clone()))
	});

	Services.dedup_by(|A, B| A.Id == B.Id && A.Module == B.Module);

	Ok(Outcome { Services, Scanned, Skipped })
}

/// Which side a module belongs to, by VSCode's own directory convention.
///
/// A convention, not a proof: a module under `/browser/` is browser-side, one
/// under `/node/` is node-side, one under `/common/` runs on both; anything
/// else is `unknown` and is reported as such rather than defaulted.
pub(crate) fn Side_Of(Module:&str) -> String {
	if Module.contains("/browser/") {
		String::from("browser")
	} else if Module.contains("/node/") {
		String::from("node")
	} else if Module.contains("/common/") {
		String::from("both")
	} else {
		String::from("unknown")
	}
}

/// Collects `createDecorator('...')` bindings and referenced identifiers in one
/// walk.
struct Collector<'a> {
	Text:&'a str,

	Services:Vec<(String, String, u32)>,

	Names:HashSet<String>,
}

impl<'a> Visit<'a> for Collector<'a> {
	fn visit_variable_declarator(&mut self, It:&VariableDeclarator<'a>) {
		if let Some(Expression::CallExpression(Call)) = &It.init {
			if let Expression::Identifier(Callee) = &Call.callee {
				if Callee.name == "createDecorator" {
					if let Some(Argument::StringLiteral(First)) =
						Call.arguments.first()
					{
						if let Some(Id) = First.value.as_str() {
							let Symbol = match &It.id {
								BindingPattern::BindingIdentifier(One) => {
									One.name.to_string()
								},

								_ => String::new(),
							};

							let Start =
								(It.span.start as usize).min(self.Text.len());

							let Line = self.Text[..Start]
								.bytes()
								.filter(|Each| *Each == b'\n')
								.count()
								as u32
								+ 1;

							self.Services.push((Id.to_string(), Symbol, Line));
						}
					}
				}
			}
		}

		walk::walk_variable_declarator(self, It);
	}

	fn visit_identifier_reference(&mut self, It:&IdentifierReference<'a>) {
		self.Names.insert(It.name.to_string());

		walk::walk_identifier_reference(self, It);
	}
}
