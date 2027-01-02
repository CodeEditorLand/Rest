//! # Test::FactSnapshot::SidePassCache::Support::Row::ExtensionRow: extension catalog store row fixture
//!
//! ## Contract
//!
//! - `Fn() -> Store::Interface::Extension::Type`: the `pub.ext` extension
//!   catalog row in `ext.a`.

/// The `pub.ext` extension catalog row in `ext.a`.
pub(crate) fn Fn() -> Store::Interface::Extension::Type {
	Store::Interface::Extension::Type {
		ID: String::from("pub.ext"),

		Directory: String::from("ext.a"),

		Publisher: String::from("pub"),

		Name: String::from("ext"),

		Version: String::from("1.0.0"),

		Main: None,

		Browser: None,

		Dependencies: Vec::new(),

		Derivation: String::from("rest:extension-catalog"),
	}
}
