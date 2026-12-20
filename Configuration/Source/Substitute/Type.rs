//! # Substitute::Type: the shape one module substitution has
//!
//! ## Contract
//!
//! - `ExportBinding`: one exported name before (`Original`) and after
//!   (`Replacement`) substitution.
//! - `Substitution`: the identity, original module, provider module, export
//!   bindings, `IncludeDefault`, `Service` token and `Surface` of one
//!   replacement.
//! - `Surface`: `Export` when the module is consumed through its exports, or
//!   `Registration` when its effect is a registration or initialisation.
//! - `Materialization`: `Ok { Specifier, Source }` or `Refused { Reason }`.
//! - `MUST NOT` declare a relative specifier: placement computes it from the
//!   two module identities (mechanism: no such field).
//!
//! ## Limits
//!
//! - Does not validate module paths, exports or defaults; `Materialize` and
//!   `Infer` own those checks.
//! - Is not a boolean kind: whether a substitution is realisable is the
//!   `Materialization` `Materialize::Fn` returns.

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
