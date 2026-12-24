//! # Configuration::Stage::Parse::ImplDefault: the parser option defaults
//!
//! ## Contract
//!
//! - `Default`: `Target` `esnext`, `JSX` false, `Decorators` and `TypeScript`
//!   true.
//!
//! ## Limits
//!
//! - `JSX` is always `false` because `Compiler::Struct::JSX` returns false.

use super::Struct;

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
