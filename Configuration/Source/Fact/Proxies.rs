//! # Fact::Proxies: the extension-host RPC proxies VSCode declares
//!
//! ## Contract
//!
//! - `From(<Text>, &Program) -> Vec<Store::Proxy::Type>`: every
//!   `createProxyIdentifier<Shape>('Name')` hit from `Fact::Match` with the
//!   `Proxies` row, with `ID`, `Interface` (type arguments), `Line` and
//!   derivation `oxc:createProxyIdentifier`.
//! - `From_With(<Text>, &Program, &[Store::FactKind::Type])`: the same with the
//!   caller's declared fact kinds, so a per-file scan does not rebuild the
//!   table.
//! - `Declared(<Protocol>) -> Vec<Store::Proxy::Type>`: every channel in the
//!   parsed `Schema::Protocol` as a `Store::Proxy` row with `ID` the channel
//!   name, `Interface` its shape and derivation
//!   `oxc:createProxyIdentifier-declared`.
//! - `MUST` keep the `Proxies` pattern in `Fact::Kinds::Defaults()` as the
//!   source of the match; this module only maps its hits (mechanism:
//!   `Fact::Match`).
//! - Refuses a hit whose `ID` is not `Proxies` and a proxy without a constant
//!   key by emitting no row (mechanism: filter/`Option`).
//!
//! ## Limits
//!
//! - `Module`, `Side` and `SourceSha256` are left empty; only `ID`,
//!   `Interface`, `Line` and `Derivation` are filled.
//! - `Schema::Protocol` retains only `MainThread` channels and no source spans,
//!   so declared rows leave `Module`, `Line`, `Side` and `SourceSha256`
//!   empty/`None`.
//! - Parse failures are the caller's (`Fact::Scan`) responsibility.
//!
//! Because: the extension-host RPC surface is what the IPC component mirrors,
//! so deriving proxy identifiers from source replaces hand-written lists.

/// Collect the proxy identifiers from one parsed program.
pub fn From<'a>(
	Text:&'a str,

	Program:&oxc_ast::ast::Program<'a>,
) -> Vec<Store::Proxy::Type> {
	From_With(Text, Program, crate::Fact::Kinds::Static())
}

/// Collect the proxy identifiers from one parsed program with the caller's
/// declared fact kinds, so a per-file scan does not rebuild the table.
pub fn From_With<'a>(
	Text:&'a str,

	Program:&oxc_ast::ast::Program<'a>,

	Kinds:&[Store::FactKind::Type],
) -> Vec<Store::Proxy::Type> {
	crate::Fact::Match::From(Text, Program, Kinds)
		.into_iter()
		.filter(|Hit| Hit.ID == "Proxies")
		.map(|Hit| {
			Store::Proxy::Type {
				Derivation:String::from("oxc:createProxyIdentifier"),

				ID:Hit.Key,

				Interface:Hit.Interface,

				Line:Some(Hit.Line),

				Module:String::new(),

				Side:String::new(),

				SourceSha256:None,
			}
		})
		.collect()
}

/// Collect the declared proxy identifiers from the parsed protocol model.
pub fn Declared(
	Protocol:&crate::Schema::Protocol::Protocol,
) -> Vec<Store::Proxy::Type> {
	Protocol
		.Channels
		.values()
		.map(|Channel| {
			Store::Proxy::Type {
				Derivation:String::from("oxc:createProxyIdentifier-declared"),

				ID:Channel.Name.clone(),

				Interface:Channel.Shape.clone(),

				Line:None,

				Module:String::new(),

				Side:String::new(),

				SourceSha256:None,
			}
		})
		.collect()
}
