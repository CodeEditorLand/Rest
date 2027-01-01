//! # Fact::Declaration::Proxies::Declared: proxy rows from the parsed protocol model
//!
//! ## Contract
//!
//! - `Fn(<Protocol>) -> Vec<Store::Contract::Proxy::Type>`: every channel in
//!   the parsed `Schema::Protocol` as a `Store::Contract::Proxy` row with `ID`
//!   the channel name, `Interface` its shape and derivation
//!   `oxc:createProxyIdentifier-declared`.
//!
//! ## Limits
//!
//! - `Schema::Protocol` retains only `MainThread` channels and no source spans,
//!   so declared rows leave `Module`, `Line`, `Side` and `SourceSHA256`
//!   empty/`None`.

/// Collect the declared proxy identifiers from the parsed protocol model.
pub fn Fn(
	Protocol: &crate::Schema::Protocol::SchemaProtocolRow,
) -> Vec<Store::Contract::Proxy::Type> {
	Protocol
		.Channels
		.values()
		.map(|Channel| {
			Store::Contract::Proxy::Type {
				Derivation: String::from("oxc:createProxyIdentifier-declared"),

				ID: Channel.Name.clone(),

				Interface: Channel.Shape.clone(),

				Line: None,

				Module: String::new(),

				Side: String::new(),

				SourceSHA256: None,
			}
		})
		.collect()
}
