//! # Fact::Upstream::EffectClaims::WireRow: one `Variant => "wire"` row of the channel table
//!
//! ## Contract
//!
//! - `ContractWireRow`: the wire string literal of one `DefineChannels!` row.
//! - `Parse::parse`: parses `Variant => "wire"` from a parse stream (mechanism:
//!   `syn::parse::Parse`).
//! - Refuses a row without an identifier, the `=>` token or a string literal as
//!   a parse error (mechanism: `Result`).
//!
//! ## Limits
//!
//! - Keeps the wire string only; the variant identifier is parsed and
//!   discarded.
//! - A trailing comma is consumed by the punctuated list, not this parser.

/// One `Variant => "wire"` row of the `DefineChannels!` table.
pub struct ContractWireRow {
	/// The wire string literal.
	pub Wire: syn::LitStr,
}

pub mod ImplParse;
