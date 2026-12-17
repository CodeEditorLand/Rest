//! # Substitute::Type: the shape one module substitution has
//!
//! ## What this is
//!
//! The original module identity, the provider that replaces it, the export
//! bindings between them, and whether the default export is forwarded.
//!
//! ## Why it exists
//!
//! The retired pipeline declared this contract in TypeScript and then materialised it with
//! a function that computed the relative specifier from the two module
//! identities. The declaration was already data; only the language of the
//! consumer was not. This is the same contract as typed data, so the
//! compiler - not a plugin callback - decides what replaces what.
//!
//! The relative specifier is deliberately absent. It is a consequence of the
//! two module locations, and declaring it here as well would be the
//! duplication this contract exists to remove.
//!
//! ## What it refuses
//!
//! - A specifier field: the placement computes it, and a second spelling would
//!   drift from the first.
//! - A boolean kind: one struct is a substitution, and whether it is realisable
//!   is the answer `Materialize` returns.

/// One exported name, before and after the substitution.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ExportBinding {
	/// The name the upstream module exports.
	pub Original:String,

	/// The name the provider module exports.
	pub Replacement:String,
}

/// One selected module substitution.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Substitution {
	/// The substitution's identity, for a receipt.
	pub Identity:String,

	/// The upstream module being replaced, as a path inside the module root.
	pub OriginalModule:String,

	/// The provider module, as a path inside the module root.
	pub ProviderModule:String,

	/// The exports the original module must keep.
	pub Exports:Vec<ExportBinding>,

	/// Whether `default` is forwarded as well.
	pub IncludeDefault:bool,

	/// The upstream service token this contract is about.
	///
	/// A module path is where the service is realised today; the token is what
	/// the service *is*. Selection by token survives a module move.
	pub Service:&'static str,

	/// What the module's contract actually is.
	pub Surface:Surface,
}

/// Which surface of a module the contract is about.
///
/// A module's contract is not always its exports. The desktop search module
/// registers `ISearchService` and exports nothing, so a re-export module
/// preserves nothing that mattered there; the intervention must replace the
/// registration instead.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Surface {
	/// The module is consumed through its exports.
	Export,

	/// The module's effect is a registration or other initialisation.
	Registration,
}

/// The result of materialising one substitution.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Materialization {
	/// The module was produced.
	Ok {
		/// The relative specifier the module imports from.
		Specifier:String,

		/// The deterministic ESM text.
		Source:String,
	},

	/// The module was refused.
	Refused {
		/// Why, in the contract's own vocabulary.
		Reason:String,
	},
}
