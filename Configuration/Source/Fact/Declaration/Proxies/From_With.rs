//! # Fact::Declaration::Proxies::From_With: collect proxy identifiers with declared kinds
//!
//! ## Contract
//!
//! - `Fn(<Text>, &Program, &[Store::Knowledge::FactKind::Type]) ->
//!   Vec<Store::Contract::Proxy::Type>`: every
//!   `createProxyIdentifier<Shape>('Name')` hit with the caller's declared fact
//!   kinds, so a per-file scan does not rebuild the table.
//! - Refuses a hit whose `ID` is not `Proxies` and a proxy without a constant
//!   key by emitting no row (mechanism: filter/`Option`).
//!
//! ## Limits
//!
//! - `Module`, `Side` and `SourceSHA256` are left empty; only `ID`,
//!   `Interface`, `Line` and `Derivation` are filled.

/// Collect the proxy identifiers from one parsed program with the caller's
/// declared fact kinds, so a per-file scan does not rebuild the table.
pub fn Fn<'a>(
	Text: &'a str,

	Program: &Syntactic::TypeScript::Oxc::Ast::ast::Program<'a>,

	Kinds: &[Store::Knowledge::FactKind::Type],
) -> Vec<Store::Contract::Proxy::Type> {
	crate::Fact::Analysis::Match::Entry::From::Fn(Text, Program, Kinds)
		.into_iter()
		.filter(|Hit| Hit.ID == "Proxies")
		.map(|Hit| {
			Store::Contract::Proxy::Type {
				Derivation: String::from("oxc:createProxyIdentifier"),

				ID: Hit.Key,

				Interface: Hit.Interface,

				Line: Some(Hit.Line),

				Module: String::new(),

				Side: String::new(),

				SourceSHA256: None,
			}
		})
		.collect()
}
