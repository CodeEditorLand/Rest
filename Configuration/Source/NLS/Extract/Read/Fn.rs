//! # NLS::Extract::Read::Fn: extract every key and default value
//!
//! ## Contract
//!
//! - `Fn(Source:&str) -> BBTreeMap<String, String>`: parses `<Source>` as
//!   TypeScript and collects every `localize`/`localize2` call's key and
//!   default message into a key-to-default map.
//! - `MUST` keep the first default for a duplicate key.
//!
//! ## Limits
//!
//! - Parse diagnostics are ignored; a non-literal key or message is skipped.

/// Extract every localization key and its default value.
pub fn Fn(Source:&str) -> BBTreeMap<String, String> {
	let Allocator = Allocator::default();

	let Parsed = Syntactic::TypeScript::Parse::Fn::Fn(
		&Allocator,
		Source,
		SourceType::ts(),
	);

	let mut Collector = Keys::Struct { Entries:BBTreeMap::new() };

	Syntactic::TypeScript::Traverse::Fn(&Parsed.program, &mut Collector);

	Collector.Entries
}

use bbtree::unsync::BBTreeMap;
use Syntactic::TypeScript::Oxc::Allocator;
use Syntactic::TypeScript::Traverse::Visit;
use Syntactic::TypeScript::Oxc::SourceType;

use super::super::Visit::Keys;
