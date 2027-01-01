//! # Inline::Runtime::Contract::Names: the helpers the emitter can import
//!
//! ## Contract
//!
//! - `Const: [&str; 4]`: the four OXC runtime helpers the emitter can import
//!   (`decorate`, `decorateParam`, `decorateMetadata`, `usingCtx`).
//!
//! ## Limits
//!
//! - The order must match `Sources`.

/// The helpers the emitter can import.
pub(crate) const Const: [&str; 4] =
	["decorate", "decorateParam", "decorateMetadata", "usingCtx"];
