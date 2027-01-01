//! # Fact::Analysis::Match::Entry::From_With: run every declared kind with an enum table
//!
//! ## Contract
//!
//! - `Fn(<Text>, &Program, &[Store::Knowledge::FactKind::Type], &BBTreeMap) ->
//!   Vec<Hit::MatchHit>`: runs every declared kind over one parsed program with
//!   an external key table (`Enum.Member -> value`) preloaded into the constant
//!   map.
//!
//! ## Limits
//!
//! - The preloaded table is merged with the file-local constants as the visitor
//!   walks.

/// The matcher with an external key table (`Enum.Member -> value`) preloaded
/// into the constant map: a cross-file enum member resolves like a file-local
/// constant.
pub fn Fn<'a>(
	Text: &'a str,

	Program: &Syntactic::TypeScript::Oxc::Ast::ast::Program<'a>,

	Kinds: &[Store::Knowledge::FactKind::Type],

	Enums: &bbtree::unsync::BBTreeMap<String, String>,
) -> Vec<super::super::Hit::MatchHit> {
	let mut Consts = bbtree::unsync::BBTreeMap::new();

	for (Key, Value) in Enums.iter() {
		Consts.insert(Key.clone(), Value.clone());
	}

	let Lines = super::super::Extract::Index::ExtractIndexRow::New(Text);

	let Helpers = Helpers_Of::Fn(Text, Program, &Consts, &Lines);

	let mut Collector = Collector {
		Consts,

		Current: None,

		Depth: 0,

		Helpers,

		Kinds,

		Lines,

		Out: Vec::new(),

		Text,
	};

	Syntactic::TypeScript::Traverse::Fn(Program, &mut Collector);

	Collector.Out
}

use Syntactic::TypeScript::Traverse::Visit;

use super::super::{
	Collector::MatchCollectorRow as Collector,
	Helper::Helpers_Of,
};
