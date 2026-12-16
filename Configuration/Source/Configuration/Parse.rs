//! # Configuration::Parse: the parser options
//!
//! ## What this is
//!
//! What the parser is told before it reads a file: the target, whether JSX
//! and decorators are accepted, and whether the file is TypeScript.
//!
//! ## Why it exists
//!
//! The parser is one call in `Compiler::Parse::Fn`; its options are derived
//! here from the compiler options, so a caller never assembles them by
//! hand and a new option is one field plus one line.
//!
//! ## What it refuses
//!
//! - A per-file option: the options are one value per compiler, not one per
//!   file.
//! - A default target: `Fn` copies the compiler's target, and `Default` states
//!   the fallback once.
//! - An inferred language: the extension decides the `SourceType`; these flags
//!   only say what the grammar accepts.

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
			Target:"esnext".to_string(),

			JSX:false,

			Decorators:true,

			TypeScript:true,
		}
	}
}

impl Struct {
	/// Derive the parser options from the compiler options.
	pub fn Fn(Config:&Compiler::Struct) -> Self {
		Self {
			Target:Config.Target.clone(),

			JSX:Config.JSX(),

			Decorators:true,

			TypeScript:true,
		}
	}
}
