//! # Layout::Out: the directory a tree keeps its compiled modules in
//!
//! ## What this is
//!
//! The `out` segment: where the compiler writes JavaScript, and where every
//! consumer that serves the tree reads it from.
//!
//! ## Why it exists
//!
//! `Server` composed it five times - the compile output, the dependency scan,
//! the asset carry's destination, the strip root and the generated bundle's
//! directory - and `Reach` held a whole extra copy of the target tree with
//! `/out` already appended, so the two spellings could not be renamed
//! together.
//!
//! ## What it refuses
//!
//! - A position: it is a name, not a path. It is only meaningful joined onto a
//!   tree.
//! - A second output directory: the served layout is upstream's
//!   `resources/app`, so `_VSCODE_FILE_ROOT` and the `/oss-dev/static/out/`
//!   mount both depend on this being the only one.

/// The compiled-module directory inside a tree.
pub const Const:&str = "out";
