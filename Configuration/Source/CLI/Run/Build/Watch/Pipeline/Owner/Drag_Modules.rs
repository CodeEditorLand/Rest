//! # CLI::Run::Build::Watch::Pipeline::Owner::Drag_Modules: the drag-owned modules
//!
//! ## Contract
//!
//! - `Const: [&str; 2]`: the tree-relative modules the `Drag` program set owns
//!   - both titlebar parts carry the extracted drag/no-drag selector lists.
//!
//! ## Limits
//!
//! - It is the fixed program-set list; a new titlebar part must be added here.

/// The tree-relative modules the `Drag` program set owns: both titlebar
/// parts carry the extracted drag/no-drag selector lists
/// (`Rewrite::Shapes::Program` `Sets`).
pub(crate) const Const:[&str; 2] = [
	"vs/workbench/browser/parts/titlebar/titlebarPart.js",

	"vs/sessions/browser/parts/titlebarPart.js",
];
