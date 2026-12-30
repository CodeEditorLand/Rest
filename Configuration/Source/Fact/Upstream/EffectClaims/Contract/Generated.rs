//! # Fact::Upstream::EffectClaims::Generated: the previous typed effect-claim rows
//!
//! ## Contract
//!
//! - `Fn(<Domains>) -> BBTreeMap<String, Vec<(String, &'static str)>>`: reads
//!   the previous `Store::Upstream::EffectClaim` rows from the knowledge store
//!   (`Target/Knowledge.redb` under the workspace root derived from the domains
//!   directory) and returns `domain -> [(method, kind)]` so a domain whose
//!   predicate delegates to `crate::EffectClaims::{Matches, Claims}` keeps its
//!   reflected claim kind (`Exact`, `Prefix`, `Suffix`, `Gate`) on the next scan.
//! - Refuses a missing store or an unreadable family by returning an empty map
//!   (mechanism: `let ... else` early returns), and skips a row whose kind is not
//!   one of the four spellings or whose domain or method is empty.
//!
//! ## Limits
//!
//! - Reads the committed store only; a cold run with no previous rows yields an
//!   empty map and the scanner falls back to the domain's current source.

/// The `(domain -> [(method, kind)])` rows of the previous typed effect-claim
/// facts under the workspace root derived from `Domains`.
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

	let Some(Root) = Configuration
		.parent()
		.and_then(Path::parent)
		.and_then(Path::parent)
	else {
		return Out;
	};

	let Store_Path = Root.join(Common::Profile::Layout::Build::StoreFile::Const);

	let Ok(Rows) = Store::Upstream::EffectClaim::Read(&Store_Path) else {
		return Out;
	};

	for Each in Rows {
		if Each.Domain.is_empty() || Each.Method.is_empty() {
			continue;
		}

		let Some(Kind) = Kind_From(&Each.Kind) else {
			continue;
		};

		Out.entry(Each.Domain)
			.or_insert_with(Vec::new)
			.push((Each.Method, Kind));
	}

	Out
}

/// One recognised claim kind.
fn Kind_From(Text:&str) -> Option<&'static str> {
	match Text {
		"Exact" => Some("Exact"),

		"Prefix" => Some("Prefix"),

		"Suffix" => Some("Suffix"),

		"Gate" => Some("Gate"),

		_ => None,
	}
}

use std::path::Path;

use bbtree::unsync::BBTreeMap;
