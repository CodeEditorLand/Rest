//! # Policy::Decision: what a caller may do with one operation

/// What a caller may do with one operation.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum PolicyDecisionEnum {

	/// The operation is an ordinary mutation.
	Allow,

	/// The operation changes a trust boundary; it needs a matching grant.
	Refuse,

	/// Rest does not classify this operation at all.
	Unknown,
}
