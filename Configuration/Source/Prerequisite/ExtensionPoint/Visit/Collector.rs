//! # Prerequisite::ExtensionPoint::Visit::Collector: the registration selection pass
//!
//! ## Contract
//!
//! - `VisitCollectorRow`: owns only strings: the tree is walked file by file,
//!   and a registration in one file can only be resolved against declarations
//!   and call sites in others.
//!
//! ## Limits
//!
//! - It is private to the `ExtensionPoint` module tree.

pub mod Descriptor;

pub mod ImplVisit;

pub mod Parameter;

pub mod Resolve;

/// The registration selection pass.
///
/// Owns only strings: the tree is walked file by file, and a registration in
/// one file can only be resolved against declarations and call sites in others.
#[derive(Default)]
pub(crate) struct VisitCollectorRow {
	pub(crate) Names: bbtree::unsync::BBTreeSet<String>,

	pub(crate) Unresolved: usize,

	/// Extension point names by the constant they are declared under.
	pub(crate) Constants: std::sync::Arc<BBTreeMap<String, String>>,

	/// The enclosing functions, innermost last: name and parameter names.
	pub(crate) Stack: Vec<(Option<String>, Vec<String>)>,

	/// Registrations whose name comes from a parameter: function and index.
	pub(crate) Pending: Vec<(String, usize)>,

	/// Arguments of every call to a named function, in call order.
	pub(crate) Calls: BBTreeMap<String, Vec<Vec<String>>>,
}

use bbtree::unsync::BBTreeMap;
