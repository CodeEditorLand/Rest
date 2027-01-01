//! # Configuration::Stage::NLS::Fn: the default localization options
//!
//! ## Contract
//!
//! - `Fn() -> Self`: the default options - `SourceLang` and `Languages` are
//!   `en`, `OutputDir` is `out/nls`, `KeyPattern` is `*.nls.*`, `Inline` is
//!   `false`.
//! - Refuses an inlined translation by default: `Inline` is `false` unless set
//!   (mechanism: `Default`).
//!
//! ## Limits
//!
//! - It delegates to `Default`.

impl StageNLS {

	/// The default localization options.
	pub fn Fn() -> Self { Self::default() }
}

use super::StageNLS;
