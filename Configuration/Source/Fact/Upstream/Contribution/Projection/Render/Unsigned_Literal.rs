//! # Fact::Upstream::Contribution::Projection::Render::Unsigned_Literal: parse one unsigned count as a Rust literal
//!
//! ## Contract
//!
//! - `Fn(usize) -> syn::LitInt`: parses the decimal count into one Rust
//!   integer literal token.
//!
//! ## Limits
//!
//! - Unsigned counts only; panics only when the decimal text is not a literal.

/// Parse one unsigned count into a Rust literal token.
pub(super) fn Fn(Value: usize) -> syn::LitInt {
	syn::parse_str::<syn::LitInt>(&Value.to_string())
		.expect("unsigned count parses as one Rust literal")
}
