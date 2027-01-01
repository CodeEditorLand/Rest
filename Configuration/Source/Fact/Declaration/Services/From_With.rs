//! # Fact::Declaration::Services::From_With: collect service declarations with declared kinds
//!
//! ## Contract
//!
//! - `Fn(<Text>, <Program>, &[Store::Knowledge::FactKind::Type]) ->
//!   (Vec<Store::Contract::Service::Type>, BBTreeSet<String>)`: every
//!   `createDecorator<T>('id')` binding with id, symbol, type, line and
//!   resolution evidence, plus the referenced identifier names.
//! - Refuses a `createDecorator` call whose first argument is neither a string
//!   literal nor a file-local string constant as a service id.
//!
//! ## Limits
//!
//! - Does not filter test fixtures; leaves `Module`, `Side` and `SourceSHA256`
//!   empty or `None` for the scan to fill.

/// Collect the service declarations and referenced identifier names from one
/// parsed program with the caller's declared fact kinds.
pub fn Fn<'a>(
	Text: &'a str,

	Program: &Syntactic::TypeScript::Oxc::Ast::ast::Program<'a>,

	Kinds: &[Store::Knowledge::FactKind::Type],
) -> (Vec<Store::Contract::Service::Type>, BBTreeSet<String>) {
	let mut Names =
		Names_Collector::ServicesNames_Collector { Names: BBTreeSet::new() };

	Syntactic::TypeScript::Traverse::Fn(Program, &mut Names);

	(
		crate::Fact::Analysis::Match::Entry::From::Fn(Text, Program, Kinds)
			.into_iter()
			.filter(|Hit| Hit.ID == "Services")
			.map(|Hit| {
				Store::Contract::Service::Type {
					Dependents: 0,

					Derivation: String::from("oxc:createDecorator"),

					ID: Hit.Key,

					Line: Some(Hit.Line),

					Module: String::new(),

					Resolution: Store::Contract::Service::Resolution {
						Evidence: String::from("createDecorator('...')"),

						Key: String::from("ID"),

						Mechanism: String::from("createDecorator"),

						Module: String::from(
							"vs/platform/instantiation/common/instantiation.ts",
						),
					},

					Side: String::new(),

					SourceSHA256: None,

					Symbol: Hit.Symbol,

					Type: Hit.Interface,
				}
			})
			.collect(),
		Names.Names,
	)
}

use bbtree::unsync::BBTreeSet;
use Syntactic::TypeScript::Traverse::Visit;

use super::Names_Collector;
