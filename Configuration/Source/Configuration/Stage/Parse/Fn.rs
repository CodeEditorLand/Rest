//! # Configuration::Stage::Parse::Fn: parser options from the compiler options
//!
//! ## Contract
//!
//! - `Fn(&Compiler::RequestCompilerRow) -> Self`: copies `Target` and `JSX`
//!   (from `Compiler::RequestCompilerRow::JSX`) from the compiler options and
//!   sets `Decorators` and `TypeScript` true.
//! - `MUST` derive the options from the compiler options, never assemble them
//!   by hand (mechanism: `Struct::Fn`).
//!
//! ## Limits
//!
//! - `JSX` is the compiler-wide gate; `.tsx`/`.jsx` paths are JSX regardless.

impl StageParse {
	/// Derive the parser options from the compiler options.
	pub fn Fn(Config: &Compiler::RequestCompilerRow) -> Self {
		Self {
			Decorators: true,

			JSX: Config.JSX(),

			Target: Config.Target.clone(),

			TypeScript: true,
		}
	}
}

use crate::Configuration::Request::Compiler;
use super::StageParse;
