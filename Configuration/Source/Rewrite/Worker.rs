//! # Rewrite::Worker: every worker-entry URL to an origin-based URL
//!
//! ## Contract
//!
//! - `Fn(Text: &str, FilePath: &str) -> Result<Outcome, Vec<String>>`: parses
//!   `<Text>` as `FilePath`'s source type and replaces every `new URL("<worker
//!   entry>", import.meta.url)` (a string literal or a static template literal)
//!   whose first argument names a `WorkerMain.ts`/`.tsx`/`.js` or `Iframe.html`
//!   target with `new URL("<application><resolved entry>", location.origin)`;
//!   prepends `Marker`.
//! - `MUST` resolve each entry relative to the module that names it and convert
//!   `.ts`/`.tsx` to `.js` (mechanism: `Resolve`).
//! - `MUST` leave a relative URL that names no worker entry alone (mechanism:
//!   `IsWorkerEntry`).
//! - Refuses parse errors and out-of-source spans as `Err(Vec<String>)`
//!   (mechanism: `Result`/`match`).
//! - Refuses a missing construction as `Ok(Outcome::Absent)` and a present
//!   marker as `Ok(Outcome::AlreadyPresent)` (mechanism: `match`).
//! - `Modules`: the tree-relative caller modules this rewrite owns, for a live
//!   watch to recompile from source before realising.
//!
//! ## Limits
//!
//! - Only a string-literal or static template-literal first argument and the
//!   literal `import.meta.url` second argument are matched; computed URLs are
//!   ignored.
//! - Strips a leading path up to the tree root (`Target/Microsoft/VSCode`,
//!   including the `.staging` sibling) and its `out/` directory when present;
//!   it does not verify the file exists.
//!
//! Because: a worker entry resolved against `import.meta.url` uses the
//! module's location, the wrong origin for the served product.

use oxc_allocator::Allocator;
use oxc_ast::ast::{Argument, Expression, NewExpression};
use oxc_ast_visit::{Visit, walk::walk_new_expression};
use oxc_parser::Parser;
use oxc_span::GetSpan;

use super::{Outcome, Witness};
use crate::Patch;

/// The marker the worker-URL rewrite leaves behind.
pub const Marker:&str = Store::Vocabulary::Marker::Worker;

/// The tree-relative caller modules this rewrite owns, for a live watch to
/// recompile from source before realising.
pub const Modules:&[&str] = &[
	"vs/editor/browser/services/editorWorkerService.js",
	"vs/workbench/services/extensions/browser/webWorkerExtensionHost.js",
];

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
		match match &Node.callee {
			Expression::Identifier(Each) => Each.name == "URL",

			_ => false,
		} {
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

			Some(Argument::TemplateLiteral(Each)) => {
				match (Each.expressions.is_empty(), Each.quasis.len()) {
					(true, 1) => Each.quasis[0].value.raw.as_str().to_string(),

					_ => {
						return;
					},
				}
			},

			_ => {
				return;
			},
		};

		let Second = R!(Take_Some_Or(Node.arguments.get(1), Each, {
			return;
		}));

		match (match self
			.Text
			.get(Second.span().start as usize..Second.span().end as usize)
		{
			Some(Each) => Each.trim(),

			None => {
				return;
			},
		}) == "import.meta.url"
		{
			true => {},

			false => {
				return;
			},
		}

		match IsWorkerEntry(&Relative) {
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
					crate::Rewrite::Program::Worker_URL_For(
						Witness().Application,
						&Each,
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

	// `Join!` renders the host separator; the segments below are split on
	// `/`, so normalise the joined text before splitting.
	let Joined = Join!(Directory, Path);

	let Joined = Joined.replace('\\', "/");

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

	let Trimmed = match Joined.strip_prefix("out/") {
		Some(After) => After.to_string(),

		None => {
			match Joined.find("/out/") {
				Some(Each) => Joined[Each + "/out/".len()..].to_string(),

				None => {
					match Joined.find("Target/Microsoft/VSCode") {
						Some(Each) => {
							let After = &Joined
								[Each + "Target/Microsoft/VSCode".len()..];

							match After.find('/') {
								Some(At) => After[At + 1..].to_string(),

								None => After.to_string(),
							}
						},

						None => Joined,
					}
				},
			}
		},
	};

	match Trimmed.is_empty() {
		true => None,

		false => Some(Trimmed),
	}
}

/// Rewrite every worker-entry URL to an absolute origin-based URL.
///
/// # Errors
///
/// Returns the parse diagnostics, a message when a construction span is
/// outside the source, or the `Patch` refusal formatted with `Debug`.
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

	let mut Workers = Workers { File:FilePath, Found:Vec::new(), Text };

	Workers.visit_program(&Return.program);

	match Workers.Found.is_empty() {
		true => {
			return Ok(Outcome::Absent);
		},

		false => {},
	}

	let mut Edits:Vec<Patch::Edit> = Vec::new();

	for (Start, End, Replaced) in &Workers.Found {
		Edits.push(Patch::Edit {
			End:*End,

			Expected:match Text.get(*Start..*End) {
				Some(Each) => Each.to_string(),

				None => {
					return Err(vec![format!(
						"{}: a construction span is outside the source",
						FilePath
					)]);
				},
			},

			Replacement:Replaced.clone(),

			Start:*Start,
		});
	}

	match Patch::Fn(Text, &Edits) {
		Ok(Each) => Ok(Outcome::Rewritten(format!("{}\n{}", Marker, Each))),

		Err(Cause) => Err(vec![format!("{:?}", Cause)]),
	}
}
