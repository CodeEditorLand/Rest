//! # Fact::Upstream::EffectClaims::WireRow::ImplParse: parse one wire row
//!
//! ## Contract
//!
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

impl syn::parse::Parse for ContractWireRow {
	/// Parse `Variant => "wire"`.
	fn parse(Input: syn::parse::ParseStream) -> syn::Result<Self> {
		let _Variant: syn::Ident = Input.parse()?;

		Input.parse::<syn::Token![=>]>()?;

		Ok(ContractWireRow {
			Wire: {
				let Eliminated: syn::LitStr = Input.parse()?;

				Eliminated
			},
		})
	}
}

use super::ContractWireRow;
