//! # Configuration::Stage::Parse::ImplDefault: the parser option defaults
//!
//! ## Contract
//!
//! - `Default`: `Target` `esnext`, `JSX` false, `Decorators` and `TypeScript`
//!   true.
//!
//! ## Limits
//!
//! - `JSX` defaults to `false`; a `.tsx`/`.jsx` path is still JSX.

impl Default for StageParse {
	fn default() -> Self {
		Self {
			Decorators: true,

			JSX: false,

			Target: "esnext".to_string(),

			TypeScript: true,
		}
	}
}

use super::StageParse;
