//! # Patch::Edit: one validated range edit

/// One validated range edit.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Struct {

	/// The first byte of the span.
	pub Start:usize,

	/// The byte after the span.
	pub End:usize,

	/// The bytes the span must hold before the edit applies.
	pub Expected:String,

	/// The bytes that replace the span.
	pub Replacement:String,
}
