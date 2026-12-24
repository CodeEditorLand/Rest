//! # Rewrite::Resource::Worker: every worker-entry URL to an origin-based URL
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
use oxc_ast::ast::Argument;
use oxc_ast::ast::Expression;
use oxc_ast::ast::NewExpression;
use oxc_ast_visit::Visit;
use oxc_ast_visit::walk::walk_new_expression;
use oxc_span::GetSpan;

use crate::Rewrite::Contract::Outcome::Enum as Outcome;
use crate::Rewrite::Contract::Witness::Fn as Witness;
use crate::Patch;
use crate::Rewrite::Resource::Worker::Marker::Const as Marker;
use crate::Rewrite::Resource::Worker::Workers::Struct as Workers;

pub mod Marker;

pub mod Modules;

pub mod Workers;

pub mod IsWorkerEntry;

pub mod Resolve;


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

	let Return = Syntactic::TypeScript::Parse::File::Fn(&Allocator, Text, FilePath);

	let Errors:Vec<String> = Syntactic::TypeScript::Parse::Diagnostics::Fn(&Return);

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

	let mut Edits:Vec<Patch::Edit::Struct> = Vec::new();

	for (Start, End, Replaced) in &Workers.Found {
		Edits.push(Patch::Edit::Struct {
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

	match Patch::Fn::Fn(Text, &Edits) {
		Ok(Each) => Ok(Outcome::Rewritten(format!("{}\n{}", Marker, Each))),

		Err(Cause) => Err(vec![format!("{:?}", Cause)]),
	}
}
