//! # Facts::Services: the service identifiers VSCode declares, read from its source
//!
//! ## What this is
//!
//! Every `createDecorator<T>('id')` call in the pinned upstream source: the id the
//! instantiation service resolves by, and the file and line that declare it.
//!
//! ## Why it exists
//!
//! Mountain and Maintain need VSCode's service ids as data. Hand-written lists are a
//! second declaration of something the source already states, and a text scan cannot
//! tell a real declaration from a comment or a string. OXC answers from the AST.
//!
//! ## What it refuses
//!
//! - A file that does not parse: skipped, never guessed at.
//! - A `createDecorator` call whose first argument is not a string literal: not a
//!   declared service id.

use std::path::Path;

use oxc_allocator::Allocator;
use oxc_ast::ast::{Argument, CallExpression, Expression};
use oxc_ast_visit::{Visit, walk};
use oxc_parser::Parser;
use oxc_span::GetSpan;

use crate::Layout;

/// Derive the service identifiers as a JSON document.
pub fn Fn(Paths:&Layout::Struct) -> anyhow::Result<String> {
	let Root = Path::new(Paths.Dependency).join(Paths.Source);

	let mut Found:Vec<serde_json::Value> = Vec::new();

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

			Source:&Text,

			Out:Vec::new(),
		};

		Collector.visit_program(&Parsed.program);

		Found.extend(Collector.Out);
	}

	Found.sort_by(|A, B| {
		let Key = |V:&serde_json::Value| {
			(
				V["Id"].as_str().unwrap_or("").to_string(),
				V["File"].as_str().unwrap_or("").to_string(),
				V["Line"].as_u64().unwrap_or(0),
			)
		};

		Key(A).cmp(&Key(B))
	});

	Found.dedup_by(|A, B| A["Id"] == B["Id"] && A["File"] == B["File"] && A["Line"] == B["Line"]);

	Ok(format!(
		"{}\n",
		serde_json::to_string_pretty(&serde_json::json!({
			"Schema":"Land.Facts.Services/0",
			"Count":Found.len(),
			"Services":Found,
		}))?
	))
}

/// Collects `createDecorator('...')` sites from anywhere in a module.
struct Collector<'a> {
	File:String,

	Source:&'a str,

	Out:Vec<serde_json::Value>,
}

impl<'a> Visit<'a> for Collector<'a> {
	fn visit_call_expression(&mut self, It:&CallExpression<'a>) {
		if let Expression::Identifier(Callee) = &It.callee {
			if Callee.name == "createDecorator" {
				if let Some(Argument::StringLiteral(First)) = It.arguments.first() {
					if let Some(Id) = First.value.as_str() {
						let Start = (It.span.start as usize).min(self.Source.len());

						let Line = self.Source[..Start]
							.bytes()
							.filter(|Each| *Each == b'\n')
							.count() as u64
							+ 1;

						self.Out.push(serde_json::json!({
							"Id":Id,
							"File":self.File,
							"Line":Line,
						}));
					}
				}
			}
		}

		walk::walk_call_expression(self, It);
	}
}
