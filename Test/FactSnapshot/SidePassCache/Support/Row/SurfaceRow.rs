//! # Test::FactSnapshot::SidePassCache::Support::Row::SurfaceRow: surface inventory store row fixture
//!
//! ## Contract
//!
//! - `Fn() -> Store::Inventory::Surface::Type`: the
//!   `RendererMain/registerChannel/surface.demo` surface row.

/// The `RendererMain/registerChannel/surface.demo` surface row.
pub(crate) fn Fn() -> Store::Inventory::Surface::Type {
	Store::Inventory::Surface::Type {
		ID: String::from("RendererMain/registerChannel/surface.demo"),

		Plane: String::from("RendererMain"),

		Mechanism: String::from("registerChannel"),

		Key: String::from("surface.demo"),

		Method: String::new(),

		Signature: String::new(),

		Owner: String::from("test"),

		Provider: String::from("Native"),

		Source: String::from("test:1"),

		Status: String::from("Derived"),

		Derivation: String::from("test"),
	}
}
