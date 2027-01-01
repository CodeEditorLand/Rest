//! # Sequential::Selection: one selected entry module

/// One selected entry module, named by what it is rather than by its path.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SequentialSelectionRow {
	/// The entry the loader stands in for; metadata for callers, not read by
	/// `Fn`.
	pub Entry: String,

	/// Where that entry is realised today, as a path inside the module root.
	pub Module: String,
}
