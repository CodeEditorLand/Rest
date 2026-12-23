//! # Sequential: side-effect imports as a sequential loader
//!
//! ## Contract
//!
//! - `Fn(Text: &str, Bundled: bool) -> Result<Outcome, Vec<String>>`: returns
//!   `Unchanged` when `<Bundled>` is true or `<Text>` declares no side-effect
//!   imports; otherwise returns `Rewritten` with the loader from
//!   `Program::Sequential_Loader_For` over the side-effect import specifiers.
//! - `Selected(Selections: &[Selection], Module: &str, Text: &str, Bundled:
//!   bool) -> Option<Result<Outcome, Vec<String>>>`: `None` when `<Module>`
//!   matches no selection exactly or by a `/<Module>` suffix; otherwise
//!   `Some(Fn(...))`. `Selection.Entry` and `Selection.Module` are owned text
//!   so a store resolver can build them.
//! - `Witness() -> Vec<Selection>`: the one selection kept as a differential
//!   witness.
//! - `MUST` parse with `SourceType::unambiguous()` and return parse diagnostics
//!   as `Err(Vec<String>)` (mechanism: `Result`/`match`).
//! - Refuses a bundled product: `Unchanged`, because the rewrite would defeat
//!   the bundler's static analysis (mechanism: `match` on `Bundled`).
//! - Refuses a module with no side-effect imports: `Unchanged`, because there
//!   is no loader to build (mechanism: `Imports.is_empty()` match).
//!
//! ## Limits
//!
//! - `Fn` collects only side-effect import declarations and ignores other
//!   statements; it does not require the whole body to be imports.
//! - The generated loader comes from `Sequential/Loader.ts`; it awaits each
//!   import in turn, logs progress, registers `UserDataInitializationService`
//!   and re-exports `main` from `./electron-browser/desktop.main.js`.
//! - `Fn` never returns `Outcome::Refused`; parse failures are `Err`
//!   diagnostics.
//! - `Entry` and `Module` are owned `String`s so a resolver can build them; a
//!   `Sequential` Freeze row resolves these selections from the store through
//!   `Server::Product` (`Sequential_Row`).
//!
//! Implementation detail: the generated program is derived from the import
//! list, not copied from a hand-written file. `Selection.Entry` is metadata
//! for callers; `Fn` does not read it.
//!
//! Because: static imports serialise on the main thread and throttle hard past
//! roughly a thousand; sequential dynamic imports surface per-module failures.

use oxc_allocator::Allocator;
use oxc_ast::ast::Statement;
use oxc_span::SourceType;

/// The first line of the generated loader.
pub const Marker:&str = Store::Vocabulary::Marker::Sequential_Loader;

/// What one rewrite did.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Outcome {
	/// The module replaced by a sequential loader.
	Rewritten(String),

	/// Nothing to do: bundled, or no side-effect imports.
	Unchanged,

	/// The module could not be rewritten.
	Refused(String),
}

/// One selected entry module, named by what it is rather than by its path.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Selection {
	/// The entry the loader stands in for; metadata for callers, not read by
	/// `Fn`.
	pub Entry:String,

	/// Where that entry is realised today, as a path inside the module root.
	pub Module:String,
}

/// The one historic selection, kept as a differential witness.
pub fn Witness() -> Vec<Selection> {
	vec![Selection {
		Entry:"workbench.desktop.main".to_string(),

		Module:"workbench/workbench.desktop.main.js".to_string(),
	}]
}

/// Replace the loader for the entry a selection names, if it owns this module.
///
/// # Errors
///
/// Returns the parse diagnostics from `Fn` when the selected module fails to
/// parse.
pub fn Selected(
	Selections:&[Selection],

	Module:&str,

	Text:&str,

	Bundled:bool,
) -> Option<Result<Outcome, Vec<String>>> {
	let Normalised = Module.replace('\\', "/");

	match Selections.iter().any(|Each| {
		Normalised == Each.Module
			|| Normalised.ends_with(&format!("/{}", Each.Module))
	}) {
		true => Some(Fn(Text, Bundled)),

		false => None,
	}
}

/// Replace the side-effect imports with a sequential loader.
///
/// # Errors
///
/// Returns the parse diagnostics when `<Text>` fails to parse.
pub fn Fn(Text:&str, Bundled:bool) -> Result<Outcome, Vec<String>> {
	match Bundled {
		true => {
			return Ok(Outcome::Unchanged);
		},

		false => {},
	}

	let Allocator = Allocator::default();

	let Return = Syntactic::TypeScript::Parse::Fn(
		&Allocator,
		Text,
		SourceType::unambiguous(),
	);

	let Errors:Vec<String> = Syntactic::TypeScript::Parse::Diagnostics(&Return);

	match Errors.is_empty() {
		true => {},

		false => {
			return Err(Errors);
		},
	}

	let mut Imports:Vec<String> = Vec::new();

	for Each in &Return.program.body {
		let Declaration = match Each {
			Statement::ImportDeclaration(Each) => Each,

			_ => {
				continue;
			},
		};

		match Declaration
			.specifiers
			.as_ref()
			.map(|Each| Each.is_empty())
			.unwrap_or(true)
		{
			true => {},

			false => {
				continue;
			},
		}

		match Declaration.source.value.as_str() {
			Some(Each) => Imports.push(Each.to_string()),

			None => {},
		}
	}

	match Imports.is_empty() {
		true => {
			return Ok(Outcome::Unchanged);
		},

		false => {},
	}

	Ok(Outcome::Rewritten(Loader(&Imports)))
}

/// The loader program for one import list.
fn Loader(Imports:&[String]) -> String {
	crate::Rewrite::Program::Sequential_Loader_For(Imports)
}
