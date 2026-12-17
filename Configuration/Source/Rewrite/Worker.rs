//! # Rewrite::Worker: every worker-entry URL to an origin-based URL
//!
//! ## What this is
//!
//! Collects every `new URL("<worker entry>", import.meta.url)` construction
//! (a `WorkerMain.ts`/`.tsx`/`.js` or `Iframe.html` target) and rewrites it to
//! `new URL("<application>/<resolved entry>", location.origin)`.
//!
//! ## Why it exists
//!
//! A worker entry resolved against `import.meta.url` resolves against the
//! module's own location - the wrong origin for the served product. The entry
//! is resolved relative to the module that names it and rebased on
//! `location.origin` under the application path.
//!
//! ## What it refuses
//!
//! - A second rewrite: the marker is the evidence.
//! - A parse with errors: the diagnostics are returned.
//! - A construction whose span is outside the source: refused by name.
//! - A relative URL that names no worker entry: left alone.

use oxc_allocator::Allocator;
use oxc_ast::ast::{Argument, Expression, NewExpression};
use oxc_ast_visit::{Visit, walk::walk_new_expression};
use oxc_parser::Parser;
use oxc_span::GetSpan;

use super::{Outcome, Witness};
use crate::Patch;

/// The marker the worker-URL rewrite leaves behind.
pub const Marker:&str = "/* __LAND_WORKER_URLS_REWRITTEN__ */";

/// Collects every `new URL("<worker entry>", import.meta.url)` construction.
struct Workers<'a> {
	Text:&'a str,

	File:&'a str,

	Found:Vec<(usize, usize, String)>,
}

impl<'a, 'ast> Visit<'ast> for Workers<'a> {
	fn visit_new_expression(&mut self, Node:&NewExpression<'ast>) {
		self.Match(Node);

		walk_new_expression(self, Node);
	}
}

impl<'a> Workers<'a> {
	/// Record one construction when it names a worker entry.
	fn Match(&mut self, Node:&NewExpression) {
		let Callee = match &Node.callee {
			Expression::Identifier(Each) => Each.name == "URL",

			_ => false,
		};

		match Callee {
			true => {},

			false => {
				return;
			},
		}

		let Relative = match Node.arguments.first() {
			Some(Argument::StringLiteral(Each)) => {
				match Each.value.as_str() {
					Some(Each) => Each.to_string(),

					None => {
						return;
					},
				}
			},

			_ => {
				return;
			},
		};

		let Second = match Node.arguments.get(1) {
			Some(Each) => Each,

			None => {
				return;
			},
		};

		let Base = match self
			.Text
			.get(Second.span().start as usize..Second.span().end as usize)
		{
			Some(Each) => Each.trim(),

			None => {
				return;
			},
		};

		match Base == "import.meta.url" {
			true => {},

			false => {
				return;
			},
		}

		let Entry = IsWorkerEntry(&Relative);

		match Entry {
			true => {},

			false => {
				return;
			},
		}

		let Span = Node.span();

		match Resolve(self.File, &Relative) {
			Some(Each) => {
				self.Found.push((
					Span.start as usize,
					Span.end as usize,
					format!(
						"new URL(\"{}{}\", location.origin)",
						Witness().Application,
						Each
					),
				))
			},

			None => {},
		}
	}
}

/// Whether a relative URL names a worker entry.
fn IsWorkerEntry(Relative:&str) -> bool {
	let Path = Relative.split('?').next().unwrap_or("");

	Path.ends_with("WorkerMain.ts")
		|| Path.ends_with("WorkerMain.tsx")
		|| Path.ends_with("WorkerMain.js")
		|| Path.ends_with("Iframe.html")
}

/// Resolve a relative worker entry against the module that names it.
fn Resolve(File:&str, Relative:&str) -> Option<String> {
	let Path = Relative.split('?').next().unwrap_or("");

	let Path = match Path.strip_suffix(".ts") {
		Some(Each) => format!("{}.js", Each),

		None => {
			match Path.strip_suffix(".tsx") {
				Some(Each) => format!("{}.js", Each),

				None => Path.to_string(),
			}
		},
	};

	let Directory = File.replace('\\', "/");

	let Directory = match Directory.rfind('/') {
		Some(Each) => Directory[..Each].to_string(),

		None => String::new(),
	};

	let mut Segments:Vec<&str> = Vec::new();

	let Joined = Join!(Directory, Path);

	for Each in Joined.split('/') {
		match Each {
			"" | "." => {},

			".." => {
				Segments.pop();
			},

			_ => Segments.push(Each),
		}
	}

	let Joined = Segments.join("/");

	let Trimmed = match Joined.find("Target/Microsoft/VSCode/") {
		Some(Each) => {
			Joined[Each + "Target/Microsoft/VSCode/".len()..].to_string()
		},

		None => Joined,
	};

	match Trimmed.is_empty() {
		true => None,

		false => Some(Trimmed),
	}
}

/// Rewrite every worker-entry URL to an absolute origin-based URL.
pub fn Fn(Text:&str, FilePath:&str) -> Result<Outcome, Vec<String>> {
	match Text.contains(Marker) {
		true => {
			return Ok(Outcome::AlreadyPresent);
		},

		false => {},
	}

	let Allocator = Allocator::default();

	let Return = Parser::new(
		&Allocator,
		Text,
		crate::Classify::SourceType::Fn(FilePath),
	)
	.parse();

	let Errors:Vec<String> = R!(Texted_List(Return.diagnostics));

	match Errors.is_empty() {
		true => {},

		false => {
			return Err(Errors);
		},
	}

	let mut Workers = Workers { Text, File:FilePath, Found:Vec::new() };

	Workers.visit_program(&Return.program);

	match Workers.Found.is_empty() {
		true => {
			return Ok(Outcome::Absent);
		},

		false => {},
	}

	let mut Edits:Vec<Patch::Edit> = Vec::new();

	for (Start, End, Replaced) in &Workers.Found {
		let Expected = match Text.get(*Start..*End) {
			Some(Each) => Each.to_string(),

			None => {
				return Err(vec![format!(
					"{}: a construction span is outside the source",
					FilePath
				)]);
			},
		};

		Edits.push(Patch::Edit {
			Start:*Start,

			End:*End,

			Expected,

			Replacement:Replaced.clone(),
		});
	}

	match Patch::Fn(Text, &Edits) {
		Ok(Each) => Ok(Outcome::Rewritten(format!("{}\n{}", Marker, Each))),

		Err(Cause) => Err(vec![format!("{:?}", Cause)]),
	}
}
