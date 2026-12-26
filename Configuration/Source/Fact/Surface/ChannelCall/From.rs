//! # Fact::Surface::ChannelCall::From: collect the channel-call sites
//!
//! ## Contract
//!
//! - `Fn(<Text>, &Program, <Relative>, &BBTreeMap) ->
//!   Vec<Store::Inventory::Surface::Type>`: every `X.call(<Key>, ...)` where
//!   `X` is a channel-shaped identifier, as surface rows.
//!
//! ## Limits
//!
//! - The row's method and owner are left empty, and the provider is `Unknown`.

/// Collect the channel-call sites from one parsed program.
pub fn Fn(
	Text:&str,

	Program:&oxc_ast::ast::Program<'_>,

	Relative:&str,

	Enums:&bbtree::unsync::BBTreeMap<String, String>,
) -> Vec<Store::Inventory::Surface::Type> {

	let mut Collector = Collector {
		Enums,

		Lines:crate::Fact::Analysis::Match::Extract::Index::Struct::New(Text),

		Out:Vec::new(),

		Relative,

		Text,
	};

	Collector.visit_program(Program);

	Collector.Out
}

use oxc_ast_visit::Visit;

use super::Collector::Struct as Collector;
