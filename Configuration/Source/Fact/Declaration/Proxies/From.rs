//! # Fact::Declaration::Proxies::From: collect proxy identifiers from one program
//!
//! ## Contract
//!
//! - `Fn(<Text>, &Program) -> Vec<Store::Contract::Proxy::Type>`: every
//!   `createProxyIdentifier<Shape>('Name')` hit with the `Proxies` row, with
//!   `ID`, `Interface` (type arguments), `Line` and derivation
//!   `oxc:createProxyIdentifier`.
//!
//! ## Limits
//!
//! - Delegates to `From_With` with the default fact kinds.

/// Collect the proxy identifiers from one parsed program.
pub fn Fn<'a>(
	Text: &'a str,

	Program: &Syntactic::TypeScript::Oxc::Ast::ast::Program<'a>,
) -> Vec<Store::Contract::Proxy::Type> {
	From_With::Fn(Text, Program, crate::Fact::Analysis::Kinds::Static::Fn())
}

use super::From_With;
