//! # Configuration::Stage::Parse: the parser options
//!
//! ## Contract
//!
//! - `StageParse`: what the parser is told before it reads a file: `Target`,
//!   `JSX`, `Decorators` and `TypeScript`.
//! - `Struct::Fn(&Compiler::RequestCompilerRow) -> Self`: copies `Target` and
//!   `JSX` (from `Compiler::RequestCompilerRow::JSX`) from the compiler options
//!   and sets `Decorators` and `TypeScript` true.
//! - `MUST` derive the options from the compiler options, never assemble them
//!   by hand (mechanism: `Struct::Fn`).
//! - Refuses an inferred language: the file extension decides the `SourceType`;
//!   these flags only say what the grammar accepts (mechanism:
//!   `Classify::SourceType`).
//!
//! ## Limits
//!
//! - `JSX` is the compiler-wide gate (`compilerOptions.jsx` or `--JSX`); a
//!   `.tsx`/`.jsx` path is still parsed as JSX through `Classify::SourceType`.
//! - The options are one value per compiler, not one per file.

pub mod Fn;

pub mod ImplDefault;

/// The parser options.
#[derive(Debug, Clone)]
pub struct StageParse {
	/// Target ECMAScript version.
	pub Target: String,

	/// Accept JSX syntax.
	pub JSX: bool,

	/// Accept decorators.
	pub Decorators: bool,

	/// Accept TypeScript syntax.
	pub TypeScript: bool,
}
