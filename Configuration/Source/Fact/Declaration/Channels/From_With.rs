//! # Fact::Declaration::Channels::From_With: collect registered channels with an enum table
//!
//! ## Contract
//!
//! - `Fn(<Text>, &Program, &[Store::Knowledge::FactKind::Type], &BBTreeMap) ->
//!   Vec<Store::Contract::Channel::Type>`: collects `registerChannel(<Key>,
//!   <handler>)` rows from one parsed program with an external enum table so an
//!   enum-member channel id resolves to its string value.
//! - `MUST` resolve a bare identifier handler to its `const`/`let` initializer
//!   in the same file and take the service from the hit or the first
//!   service-shaped identifier in the handler text.
//! - Refuses a hit whose `ID` is not `Channels` and a `registerChannel` call
//!   whose first argument is not a constant key (mechanism: filter/`Option`).
//!
//! ## Limits
//!
//! - `Module`, `Side` and `SourceSHA256` are left empty; only `ID`, `Line`,
//!   `Target` and `Service` are filled.

/// Collect the registered channels from one parsed program with an external
/// enum table (`Enum.Member -> value`) so a cross-file enum member channel id
/// resolves to its string value.
pub fn Fn<'a>(
	Text: &'a str,

	Program: &Syntactic::TypeScript::Oxc::Ast::ast::Program<'a>,

	Kinds: &[Store::Knowledge::FactKind::Type],

	Enums: &bbtree::unsync::BBTreeMap<String, String>,
) -> Vec<Store::Contract::Channel::Type> {
	crate::Fact::Analysis::Match::Entry::From_With::Fn(
		Text, Program, Kinds, Enums,
	)
	.into_iter()
	.filter(|Hit| Hit.ID == "Channels")
	.map(|Hit| {
		let Target = R!(Take_Some_Or(
			Initializer::From_Program(Text, Program, &Hit.Target),
			Resolved,
			Hit.Target
		));

		let Service = match Hit.Service.is_empty() {
			true => crate::Fact::Analysis::Match::Target::Service::Fn(&Target),

			false => Hit.Service,
		};

		Store::Contract::Channel::Type {
			Derivation: String::from("oxc:registerChannel"),

			ID: Hit.Key,

			Line: Some(Hit.Line),

			Module: String::new(),

			Service,

			Side: String::new(),

			SourceSHA256: None,

			Target,
		}
	})
	.collect()
}

use super::Initializer;
