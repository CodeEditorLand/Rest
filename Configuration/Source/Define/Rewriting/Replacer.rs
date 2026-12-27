//! # Define::Rewriting::Replacer: the visitor that replaces rule-bound references

/// The visitor that replaces references resolving to a rule-bound symbol.
pub(in crate::Define) struct Struct<'s> {
	pub(in crate::Define) Symbols:&'s [(SymbolId, String)],

	pub(in crate::Define) Members:&'s [(SymbolId, String, String)],

	pub(in crate::Define) Receivers:&'s [(String, String, String)],

	pub(in crate::Define) Globals:&'s [(String, String)],

	pub(in crate::Define) Scoping:&'s Scoping,

	pub(in crate::Define) Text:&'s str,

	pub(in crate::Define) Edits:Vec<Patch::Edit::Struct>,

	/// Set when a bound name is used where a literal cannot stand, so the
	/// import is kept.
	pub(in crate::Define) Unhandled:bool,
}

pub mod ImplVisit;

use Syntactic::TypeScript::Oxc::Semantic::Scoping;
use Syntactic::TypeScript::Oxc::Syntax::symbol::SymbolId;

use crate::Patch;
