//! # Layout::Source: the directory a tree keeps its TypeScript in
//!
//! ## What this is
//!
//! The `src` segment. Under `Dependency` it is the compile's input; under
//! `Target` it is where carried assets land before they are placed.
//!
//! ## Why it exists
//!
//! `Server` composed it twice by hand - once as the compile entry, once as the
//! asset carry's origin - each time as the literal `"{}/src"` against its own
//! copy of the dependency path.
//!
//! ## What it refuses
//!
//! - A position: it is a name, not a path. It is only meaningful joined onto a
//!   tree, so it cannot be opened on its own and cannot be mistaken for one.
//! - A source-map or declaration suffix: `src` names the directory, and a
//!   caller that wants `.d.ts` or `.map` filtering filters by pattern, as the
//!   compile options already do.

/// The TypeScript source directory inside a tree.
pub const Const:&str = "src";
