//! # Rewrite::Contract::Placement: where the realized product puts its resources, and under which schemes

/// Where the realized product puts its resources, and under which schemes.
///
/// These are deployment facts, not compiler facts; one value keeps a layout
/// change from being applied in only one rewrite.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ContractPlacementRow {
	/// Where application resources are served from.
	pub Application: &'static str,

	/// Where extension resources are served from.
	pub Extension: &'static str,

	/// The scheme upstream uses for its own resources.
	pub Scheme: &'static str,

	/// The host file-URI representation.
	pub FileScheme: &'static str,
}
