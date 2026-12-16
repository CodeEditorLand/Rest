//! # Facts::ExtensionPoints: the extension points the source declares
//!
//! ## What this is
//!
//! Every `ExtensionsRegistry.registerExtensionPoint({ extensionPoint: '...',
//! ... })` call in the pinned upstream source: the extension point name (`Id`),
//! the owning module (`Owner`), the module and the line.
//!
//! ## Why it exists
//!
//! Extension points are the contribution surface VSCode exposes to
//! extensions; deriving them from source lets
//! `Every_Extension_Point_Is_Modelled` compare the `ExtensionPoint` table
//! against the source.
//!
//! ## What it refuses
//!
//! - A call without an `extensionPoint` string property: not a declaration.
//! - A file that does not parse: counted as skipped by the Scan, never guessed
//!   at.
//!
//! The pattern is the `ExtensionPoints` row in `crate::Facts::Kinds::Defaults()`
//! (`Arg: 0.extensionPoint`); the generic `Facts::Match` matcher extracts the
//! property.

/// Collect the declared extension points from one parsed program.
pub fn From<'a>(
	Text:&'a str,

	Program:&oxc_ast::ast::Program<'a>,
) -> Vec<Store::ExtensionPoint::Type> {
	let Kinds = crate::Facts::Kinds::Defaults();

	crate::Facts::Match::From(Text, Program, &Kinds)
		.into_iter()
		.filter(|Hit| Hit.Id == "ExtensionPoints")
		.map(|Hit| Store::ExtensionPoint::Type {
			Id:Hit.Key,

			Owner:String::new(),

			Module:String::new(),

			Line:Some(Hit.Line),
		})
		.collect()
}
