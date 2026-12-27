//! # NLS::Replace::Rewrite::Fn: replace every known localization call
//!
//! ## Contract
//!
//! - `Fn(Source: &str, Bundle: &BBTreeMap<String, String>) -> String`: parses
//!   `<Source>` as TypeScript and rewrites every known localization call from
//!   the end of the source so earlier byte spans keep their offsets.
//! - `MUST` keep only the outermost replaced call.
//!
//! ## Limits
//!
//! - Parse diagnostics are ignored.
//! - A nested call in a trailing argument of a replaced call is rewritten
//!   through this same function before the outer replacement embeds the
//!   argument text; a nested call in a position the outer call leaves unchanged
//!   is found by this walk and replaced on its own.

/// Replace every known localization call with its translated value.
pub fn Fn(Source:&str, Bundle:&BBTreeMap<String, String>) -> String {
	let Allocator = Allocator::default();

	let Parsed = Syntactic::TypeScript::Parse::Fn::Fn(
		&Allocator,
		Source,
		SourceType::ts(),
	);

	let mut Collector = Collector { Source, Bundle, Hits:Vec::new() };

	Syntactic::TypeScript::Traverse::Fn(&Parsed.program, &mut Collector);

	let mut Hits = Collector.Hits;

	Hits.sort_by_key(|Each| Each.Start);

	// Keep only the outermost replaced call: a replacement covers its whole
	// span, so an inner hit would be overwritten by the outer replacement.
	let mut Kept:Vec<Hit> = Vec::new();

	for Each in Hits {
		let Nested =
			Kept.last().map(|Last| Each.Start < Last.End).unwrap_or(false);

		if !Nested {
			Kept.push(Each);
		}
	}

	let mut Out = Source.to_string();

	for Each in Kept.iter().rev() {
		Out.replace_range(Each.Start..Each.End, &Each.Replacement);
	}

	Out
}

use bbtree::unsync::BBTreeMap;
use Syntactic::TypeScript::Oxc::Allocator;
use Syntactic::TypeScript::Traverse::Visit;
use Syntactic::TypeScript::Oxc::SourceType;

use super::{
	super::Contract::Hit::Struct as Hit,
	Collector::Struct as Collector,
};
