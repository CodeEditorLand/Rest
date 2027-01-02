//! # Fact::Upstream::Contribution::Projection::Render::Rust_Literal: quote one Rust string literal
//!
//! ## Contract
//!
//! - `Fn(&str) -> syn::LitStr`: quotes one string through the canonical
//!   `Hosted::Code::Literal::Fn` owner.
//!
//! ## Limits
//!
//! - Panics only when the canonical literal owner emits non-literal text.

/// Quote one Rust string literal through the canonical literal owner.
pub(super) fn Fn(Value: &str) -> syn::LitStr {
	syn::parse_str::<syn::LitStr>(&Hosted::Code::Literal::Fn(Value))
		.expect("Hosted::Code::Literal produces one Rust string literal")
}
