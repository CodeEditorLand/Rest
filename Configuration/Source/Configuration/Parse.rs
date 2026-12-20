//! # Configuration::Parse: the parser options
//!
//! ## Contract
//!
//! - `Struct`: what the parser is told before it reads a file: `Target`, `JSX`,
//!   `Decorators` and `TypeScript`.
//! - `Struct::Fn(&Compiler::Struct) -> Self`: copies `Target` and `JSX` (from
//!   `Compiler::Struct::JSX`) from the compiler options and sets `Decorators`
//!   and `TypeScript` true.
//! - `MUST` derive the options from the compiler options, never assemble them
//!   by hand (mechanism: `Struct::Fn`).
//! - Refuses an inferred language: the file extension decides the `SourceType`;
//!   these flags only say what the grammar accepts (mechanism:
//!   `Classify::SourceType`).
//!
//! ## Limits
//!
//! - `JSX` is always `false` because `Compiler::Struct::JSX` returns false.
//! - The options are one value per compiler, not one per file.

use crate::Configuration::Compiler;

/// The parser options.
#[derive(Debug, Clone)]
pub struct Struct {

	/// Target ECMAScript version.
	pub Target:String,

	/// Accept JSX syntax.
	pub JSX:bool,

	/// Accept decorators.
	pub Decorators:bool,

	/// Accept TypeScript syntax.
	pub TypeScript:bool,
}

impl Default for Struct {

	fn default() -> Self {
		Self {
			Decorators:true,

			JSX:false,

			Target:"esnext".to_string(),

			TypeScript:true,
		}
	}
}

impl Struct {

	/// Derive the parser options from the compiler options.
	pub fn Fn(Config:&Compiler::Struct) -> Self {
		Self {
			Decorators:true,

			JSX:Config.JSX(),

			Target:Config.Target.clone(),

			TypeScript:true,
		}
	}
}
