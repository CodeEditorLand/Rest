//! # Fact::EffectClaims::WireRow: one `Variant => "wire"` row of the channel table
//!
//! ## Contract
//!
//! - `Struct`: the wire string literal of one `DefineChannels!` row.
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
pub struct Struct {
	/// The wire string literal.
	pub Wire:syn::LitStr,
}

impl syn::parse::Parse for Struct {
	/// Parse `Variant => "wire"`.
	fn parse(Input:syn::parse::ParseStream) -> syn::Result<Self> {
		let _Variant:syn::Ident = Input.parse()?;

		Input.parse::<syn::Token![=>]>()?;

		Ok(Struct {
			Wire:{
				let Eliminated:syn::LitStr = Input.parse()?;

				Eliminated
			},
		})
	}
}
