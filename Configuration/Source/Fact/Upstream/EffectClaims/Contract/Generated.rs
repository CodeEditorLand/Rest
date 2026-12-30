//! # Fact::Upstream::EffectClaims::Generated: the committed generated rows table
//!
//! ## Contract
//!
//! - `Fn(<Domains>) -> BBTreeMap<String, Vec<(String, &'static str)>>`: reads
//!   the `Generated/Rest/EffectClaims.rs` module under the domains'
//!   `Configuration` ancestor and returns the `Rows` table as `domain ->
//!   [(method, kind)]`.
//! - Refuses a missing or unparseable generated module by returning an empty
//!   map (mechanism: `let ... else` early returns), and skips a row whose tuple
//!   is not three literals or whose kind is not one of the four spellings
//!   (mechanism: `continue`).
//!
//! ## Limits
//!
//! - Reads only the `Rows` const of the generated module; a differently named
//!   table is ignored.
//! - The generated module is optional: an absent one yields no rows.

/// The `(domain -> [(method, kind)])` rows of the committed generated module
/// under the domains' `Configuration` ancestor, when it exists.
pub fn Fn(Domains:&Path) -> BBTreeMap<String, Vec<(String, &'static str)>> {
	let mut Out:BBTreeMap<String, Vec<(String, &'static str)>> =
		BBTreeMap::new();

	let Some(Configuration) = Domains
		.parent()
		.and_then(Path::parent)
		.and_then(Path::parent)
		.and_then(Path::parent)
	else {
		return Out;
	};

	let Ok(Text) = Hosted::Scan::File::Text(
		&Configuration.join("Generated/Rest/EffectClaims.rs"),
	) else {
		return Out;
	};

	let Ok(Parsed) = syn::parse_file(&Text) else {
		return Out;
	};

	for Item in &Parsed.items {
		let Item::Const(Constant) = Item else {
			continue;
		};

		if Constant.ident != "Rows" {
			continue;
		}

		let Some(Array) = super::super::Syntax::Array::Fn(&Constant.expr)
		else {
			continue;
		};

		for Element in &Array.elems {
			let Expr::Tuple(Tuple) = Element else {
				continue;
			};

			let Parts:Vec<String> = Tuple
				.elems
				.iter()
				.filter_map(super::super::Pattern::Literal::Fn)
				.collect();

			if Parts.len() != 3 {
				continue;
			}

			let Kind:&'static str = match Parts[2].as_str() {
				"Exact" => "Exact",

				"Prefix" => "Prefix",

				"Suffix" => "Suffix",

				"Gate" => "Gate",

				_ => continue,
			};

			Out.entry(Parts[0].clone())
				.or_insert_with(Vec::new)
				.push((Parts[1].clone(), Kind));
		}
	}

	Out
}

use std::path::Path;

use bbtree::unsync::BBTreeMap;
use syn::{Expr, Item};
