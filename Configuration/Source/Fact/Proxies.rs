//! # Fact::Proxies: the extension-host RPC proxies VSCode declares
//!
//! ## What this is
//!
//! Every `createProxyIdentifier<Shape>('Name')` declaration in the pinned
//! upstream source: the proxy name, the shape interface it names, the module,
//! line, file digest and side.
//!
//! ## Why it exists
//!
//! The extension-host RPC surface (ext host <-> main thread) is what the IPC
//! component mirrors. Deriving the proxy identifiers from source replaces
//! hand-written lists and lets a coverage check compare `Vine.proto` against
//! the source.
//!
//! ## What it refuses
//!
//! - A file that does not parse: counted as skipped by the Scan, never guessed
//!   at.
//! - A proxy without a string-literal name: not a declared proxy id.
//!
//! The pattern is the `Proxies` row in `crate::Fact::Kinds::Defaults()`; the
//! generic `Fact::Match` matcher does the walk and the type-argument text.

/// Collect the proxy identifiers from one parsed program.
pub fn From<'a>(
	Text:&'a str,

	Program:&oxc_ast::ast::Program<'a>,
) -> Vec<Store::Proxy::Type> {
	let Kinds = crate::Fact::Kinds::Defaults();

	crate::Fact::Match::From(Text, Program, &Kinds)
		.into_iter()
		.filter(|Hit| Hit.ID == "Proxies")
		.map(|Hit| {
			Store::Proxy::Type {
				Derivation:String::from("oxc:createProxyIdentifier"),

				Id:Hit.Key,

				Interface:Hit.Interface,

				Line:Some(Hit.Line),

				Module:String::new(),

				Side:String::new(),

				SourceSha256:None,
			}
		})
		.collect()
}
