//! # Substitute::Type::Surface::TypeSurfaceEnum: which surface of a module the contract is about

/// Which surface of a module the contract is about.
///
/// A module's contract is not always its exports. The desktop search module
/// registers `ISearchService` and exports nothing, so a re-export module
/// preserves nothing that mattered there; the intervention must replace the
/// registration instead.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum TypeSurfaceEnum {
	/// The module is consumed through its exports.
	Export,

	/// The module's effect is a registration or other initialisation.
	Registration,
}
