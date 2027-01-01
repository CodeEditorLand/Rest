//! # Fact::Upstream::EffectClaims::Wires: the wire strings of the channel table
//!
//! ## Contract
//!
//! - `Fn(<Channel>) -> Result<BBTreeSet<String>, String>`: parses the channel
//!   source with `syn` and collects the wire strings of every `DefineChannels!`
//!   `Variant => "wire"` row.
//! - Refuses an unreadable or unparseable file, and a `DefineChannels!` token
//!   stream that is not a punctuated row list, as `Err` (mechanism: `Result`).
//!
//! ## Limits
//!
//! - Reads only `DefineChannels!` macro items; a wire declared another way is
//!   not collected.
//! - Returns a set, so duplicate wires collapse.

/// The wire strings declared in `Common::IPC::Channel`'s `DefineChannels!`
/// `Variant => "wire"` table.
pub fn Fn(Channel:&Path) -> Result<BBTreeSet<String>, String> {

	let Text = Hosted::Scan::File::Text(Channel).map_err(|Cause| {
		format!("effect claims {}: {Cause}", Channel.display())
	})?;

	let Source = R!((syn::parse_file(&Text)) |> Context(Channel.display()))?;

	let mut Wires:BBTreeSet<String> = BBTreeSet::new();

	for Item in &Source.items {
		let syn::Item::Macro(Each) = Item else {
			continue;
		};

		if !Each.mac.path.is_ident("DefineChannels") {
			continue;
		}

		let Rows = syn::punctuated::Punctuated::<
			super::WireRow::ContractWireRow,

			syn::Token![,],

		>::parse_terminated
			.parse2(Each.mac.tokens.clone())
			.map_err(|Cause| {
				format!("{}: DefineChannels!: {Cause}", Channel.display())
			})?;

		for Row in Rows {
			Wires.insert(Row.Wire.value());
		}
	}

	Ok(Wires)
}

use std::path::Path;

use bbtree::unsync::BBTreeSet;

use syn::parse::Parser as _;
