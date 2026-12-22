//! # Fact::Channels: the IPC channels VSCode registers, read from its source
//!
//! ## Contract
//!
//! - `From(<Text>, &Program) -> Vec<Store::Channel::Type>`: collects
//!   `registerChannel(<Key>, <handler>)` rows from one parsed program.
//! - `From_With(<Text>, &Program, &[Store::FactKind::Type], &BBTreeMap) ->
//!   Vec<Store::Channel::Type>`: the same with an external enum table so an
//!   enum-member channel id resolves to its string value.
//! - `MUST` resolve a bare identifier handler to its `const`/`let` initializer
//!   in the same file (whitespace-normalised, capped at 160 chars) and take the
//!   service from the hit or the first service-shaped identifier in the handler
//!   text (mechanism: `Initializer::Fn`/`Match::Target::Service::Fn`).
//! - Refuses a hit whose `ID` is not `Channels` and a `registerChannel` call
//!   whose first argument is not a constant key (mechanism: filter/`Option`).
//!
//! ## Limits
//!
//! - `Module`, `Side` and `SourceSha256` are left empty and the provider is not
//!   recorded here; only `ID`, `Line`, `Target` and `Service` are filled.
//! - Parse failures and test-fixture filtering belong to the caller
//!   (`Fact::Scan`), not this module.
//!
//! Because: the pattern is the `Channels` row in `Fact::Kinds::Defaults()`; the
//! generic `Fact::Match` matcher does the walk and this module maps its hits to
//! `Store::Channel` rows.

pub mod Initializer;

/// Collect the registered channels from one parsed program.
pub fn From<'a>(
	Text:&'a str,

	Program:&oxc_ast::ast::Program<'a>,
) -> Vec<Store::Channel::Type> {
	From_With(
		Text,
		Program,
		crate::Fact::Kinds::Static(),
		&bbtree::unsync::BBTreeMap::new(),
	)
}

/// Collect the registered channels from one parsed program with an external
/// enum table (`Enum.Member -> value`) so a cross-file enum member channel id
/// resolves to its string value.
pub fn From_With<'a>(
	Text:&'a str,

	Program:&oxc_ast::ast::Program<'a>,

	Kinds:&[Store::FactKind::Type],

	Enums:&bbtree::unsync::BBTreeMap<String, String>,
) -> Vec<Store::Channel::Type> {
	crate::Fact::Match::From_With(Text, Program, Kinds, Enums)
		.into_iter()
		.filter(|Hit| Hit.ID == "Channels")
		.map(|Hit| {
			let Target = R!(Take_Some_Or(
				Initializer::Fn(Text, &Hit.Target),
				Resolved,
				Hit.Target
			));

			let Service = match Hit.Service.is_empty() {
				true => crate::Fact::Match::Target::Service::Fn(&Target),

				false => Hit.Service,
			};

			Store::Channel::Type {
				Derivation:String::from("oxc:registerChannel"),

				ID:Hit.Key,

				Line:Some(Hit.Line),

				Module:String::new(),

				Service,

				Side:String::new(),

				SourceSha256:None,

				Target,
			}
		})
		.collect()
}
