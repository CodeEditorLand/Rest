//! # Layout::Default: Rest's own product layout
//!
//! ## What this is
//!
//! The two trees and three directory names Rest itself builds with: upstream's
//! editor checkout as the input, and `Element/Rest/Target/Microsoft/VSCode` as
//! the tree it hands on.
//!
//! ## Why it exists
//!
//! So that `Layout::Struct` can be a value. Every other Element that compiles a
//! tree supplies its own; this is the one Rest supplies for its own product,
//! and it is the only place these five strings appear in the crate.
//!
//! ## What it refuses
//!
//! - A sibling Element's tree: the product segment is kept because it names
//!   what the tree is, but the package it sits in is Rest's own. The state
//!   machine stays one-directional - Rest writes here and hands the tree on,
//!   and nothing reads another Element's `Target`.
//! - A resolved path: every value is relative to the run's working directory
//!   (`Element/Output` for a build, the crate root for a test).

use super::Struct;

/// Where Rest's derivations are written down: beside the tree, never inside it.
///
/// Inside would put a derivation into the product's digest, so the tree would change
/// every time the mechanism changed - and the tree's identity would stop meaning "the
/// bytes a consumer runs".
pub const Projection:&str = "../Rest/Target/Store";

/// The layout Rest's own product is built with.
pub fn Fn() -> Struct {
	Struct {
		Dependency:"../../Dependency/Microsoft/Dependency/Editor",

		Target:"../Rest/Target/Microsoft/VSCode",

		Source:"src",

		Out:"out",

		Extension:"extensions",
	}
}
