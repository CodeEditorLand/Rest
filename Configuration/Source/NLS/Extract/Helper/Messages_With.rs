//! # NLS::Extract::Helper::Messages_With: default messages parsed with a kind
//!
//! ## Contract
//!
//! - `Fn(<Source>, <Kind>) -> Vec<String>`: every default message one module
//!   declares, parsed with `Kind`, in source order.
//!
//! ## Limits
//!
//! - Parse diagnostics are ignored; a message that is not a string literal is
//!   skipped.

/// Every default message one module declares, parsed with `Kind`.
pub(crate) fn Fn(Source:&str, Kind:SourceType) -> Vec<String> {
	let Allocator = Allocator::default();

	let Parsed = Syntactic::TypeScript::Parse::Fn::Fn(&Allocator, Source, Kind);

	let mut Collector = Messages_Keys::Struct { Entries:Vec::new() };

	Syntactic::TypeScript::Traverse::Fn(&Parsed.program, &mut Collector);

	Collector.Entries
}

use Syntactic::TypeScript::Oxc::Allocator;
use Syntactic::TypeScript::Traverse::Visit;
use Syntactic::TypeScript::Oxc::SourceType;

use super::super::Visit::Messages_Keys;
