//! # Rewrite::Shapes::Payload::Contract::Asset: one standalone stylesheet asset Rest emits into the compiled workbench tree beside the upstream media sheets

/// One standalone stylesheet asset Rest emits into the compiled workbench
/// tree beside the upstream media sheets.
pub(crate) struct ContractAssetRow {
	/// The asset name; the live override file is `Style/<Name>.css`.
	pub(crate) Name: &'static str,

	/// The compiled-tree-relative destination of the emitted stylesheet.
	pub(crate) File: &'static str,

	/// The build-time marker that proves the asset already landed.
	pub(crate) Marker: &'static str,

	/// The stylesheet text.
	pub(crate) Text: &'static str,

	/// Whether this is a UI/rendering asset, skipped under `DisableUIFixes`.
	pub(crate) UI: bool,
}
