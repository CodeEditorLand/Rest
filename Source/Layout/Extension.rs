//! # Layout::Extension: the directory an extension tree keeps its members in
//!
//! ## What this is
//!
//! The `extensions` segment. It appears in two layouts this product reads: the
//! built-in extensions inside `Target`, and the user's own roots under the home
//! directory (`.land`, `.fiddee`, `.vscode`).
//!
//! ## Why it exists
//!
//! It was a bare literal in four places across those two layouts -
//! `Path::new(Root).join("extensions")` twice, once more with the manifest name
//! appended, and `Path::new(&Home).join(Each).join("extensions")` for the user
//! roots. The segment is one fact about what an extension tree looks like; the
//! roots it hangs off are the differing part.
//!
//! ## What it refuses
//!
//! - A position: it is a name, not a path, because it belongs to more than one
//!   layout. Each caller joins it onto the tree it already knows.
//! - A manifest or descriptor: those live inside a member directory, not in
//!   this one, so the name stays the directory and never grows a suffix.

/// The extension directory inside an extension tree.
pub const Const:&str = "extensions";
