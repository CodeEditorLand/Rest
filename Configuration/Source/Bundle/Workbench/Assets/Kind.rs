//! # Bundle::Workbench::Assets::Kind: the runtime assets worth copying
//!
//! ## Contract
//!
//! - `Fn(Relative: &str) -> Option<&'static str>`: delegates to the one
//!   `Bundle::ResourceTable::Classify::Runtime_Kind` selector, so the bundle
//!   mirror, the asset graph and the resource table share one runtime-asset
//!   classification.
//!
//! ## Limits
//!
//! - The path, suffix and media-asset rules live in `ResourceTable::Classify`;
//!   this module owns no second list.

/// The manifest kind of one compiled-tree-relative path when it is a runtime
/// asset to copy, or `None`.
pub fn Fn(Relative: &str) -> Option<&'static str> {
	Common::Bundle::ResourceTable::Classify::Runtime_Kind(Relative)
}
