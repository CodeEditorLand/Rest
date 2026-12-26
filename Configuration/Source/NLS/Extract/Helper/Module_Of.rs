//! # NLS::Extract::Helper::Module_Of: one module's keys and messages
//!
//! ## Contract
//!
//! - `Fn(<Source>, <Kind>) -> Module_Keys`: the keys and messages one module
//!   declares, parsed with `Kind`, in source order.
//!
//! ## Limits
//!
//! - Parse diagnostics are ignored; a call without a literal key and message is
//!   skipped.

/// The keys and messages one module declares, parsed with `Kind`.
pub(crate) fn Fn(Source:&str, Kind:SourceType) -> Module_Keys::Struct {

	let Allocator = Allocator::default();

	let Parsed = Syntactic::TypeScript::Parse::Fn::Fn(&Allocator, Source, Kind);

	let mut Collector =
		Module_Keys::Struct { Keys:Vec::new(), Messages:Vec::new() };

	Collector.visit_program(&Parsed.program);

	Collector
}

use oxc_allocator::Allocator;

use oxc_ast_visit::Visit;

use oxc_span::SourceType;

use super::super::Visit::Module_Keys;
