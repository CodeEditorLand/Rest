//! # Server::Dependency::Package::Struct: the runtime packages the compiled tree actually references

use bbtree::unsync::BBTreeSet;

/// The runtime packages the compiled tree actually references.
///
/// # Errors
///
/// Returns an error when the manifest cannot be read or parsed, or has no
/// `dependencies` object.
/// One runtime package the compiled tree references.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Struct {
	/// The package name (`@scope/name` for a scoped package).
	pub Name:String,

	/// The declared range from the dependency manifest, or empty.
	pub Version:String,

	/// The sides whose modules reference it (`Node`, `Webview`, `Desktop`,
	/// `Worker`, `Shared` for a `common`/`base` module).
	pub Sides:BBTreeSet<String>,
}
