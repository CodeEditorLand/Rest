//! # Rewrite::Resource::Loader: the workbench loader's base URL, selected by its shape
//!
//! ## Contract
//!
//! - `Fn(Text: &str, FilePath: &str) -> Result<Outcome, Vec<String>>`: parses
//!   `<Text>` as `FilePath`'s source type, finds the first `new URL(...)` whose
//!   first argument is a template literal with `/out/` in its last quasi, and
//!   replaces it with `Replacement()`; prepends `Marker`.
//! - `ReplacementFor(Placement: &Placement) -> String`: the loader base URL
//!   expression for one placement (`new URL(location.origin + <application>)`).
//! - `Replacement() -> String`: the base URL for `Witness::Fn()`.
//! - `MUST` replace only the first matching construction (mechanism:
//!   `Collector.Found` stops after one match).
//! - Refuses parse errors as `Err(Vec<String>)` diagnostics (mechanism:
//!   `Result`/`match`), and a construction span outside the source as `Err`.
//! - Refuses a missing construction as `Ok(Outcome::Absent)` and a present
//!   marker as `Ok(Outcome::AlreadyPresent)` (mechanism: `match`).
//!
//! ## Limits
//!
//! - The shape test is syntactic: any `new URL(<template with /out/>)` matches,
//!   not only the loader's.
//! - Does not validate the replacement expression; it comes from `Program`.
//!
//! Implementation detail: only the first matching `new URL` is replaced. The
//! loader has one, and replacing several would silently rewrite unrelated
//! resolutions of the same shape.
//!
//! Because: matching the emitted text of a template literal skipped the rewrite
//! whenever the argument's formatting changed; the `NewExpression` shape is
//! checkable.

use oxc_allocator::Allocator;
use oxc_ast::ast::Argument;
use oxc_ast::ast::Expression;
use oxc_ast::ast::NewExpression;
use oxc_ast_visit::Visit;
use oxc_ast_visit::walk::walk_new_expression;
use oxc_span::GetSpan;

use crate::Rewrite::Contract::Outcome::Enum as Outcome;
use crate::Rewrite::Contract::Placement::Struct as Placement;
use crate::Rewrite::Contract::Witness::Fn as Witness;
use crate::Patch;
use crate::Rewrite::Resource::Loader::Marker::Const as Marker;
use crate::Rewrite::Resource::Loader::Replacement::Fn as Replacement;
use crate::Rewrite::Resource::Loader::Collector::Struct as Collector;

pub mod Marker;

pub mod ReplacementFor;

pub mod Replacement;

pub mod Module;

pub mod Collector;


/// Rewrite the loader's base URL, or report that it is not there.
///
/// # Errors
///
/// Returns the parse diagnostics, a message when the construction span is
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

	let mut Collector = Collector { Found:None, Text };

	Collector.visit_program(&Return.program);

	let (Start, End) =
		R!(Take_Some_Or(Collector.Found, Each, return Ok(Outcome::Absent)));

	let Expected = match Text.get(Start..End) {
		Some(Each) => Each.to_string(),

		None => {
			return Err(vec![format!(
				"{}: the construction span is outside the source",
				FilePath
			)]);
		},
	};

	// Only the construction is replaced; the declaration around it keeps its
	// own text, and the statement's `;` is outside the node's span.
	match Patch::Fn::Fn(
		Text,
		&[Patch::Edit::Struct { End, Expected, Replacement:Replacement(), Start }],
	) {
		Ok(Each) => Ok(Outcome::Rewritten(format!("{}\n{}", Marker, Each))),

		Err(Cause) => Err(vec![format!("{:?}", Cause)]),
	}
}
