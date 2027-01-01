//! # Policy::Grant: one statement of authority

/// One statement of authority: this operation, on this target, in this scope.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct PolicyGrant {
	/// The operation the grant is for.
	pub Operation: &'static str,

	/// What it may be applied to.
	pub Target: &'static str,

	/// The boundary or product scope it was granted in.
	pub Scope: &'static str,
}
