//! # Layout: the five path facts a build of this product rests on
//!
//! ## What this is
//!
//! Two tree locations and three directory names. The dependency tree the build
//! reads, the target tree it writes, and the `src`, `out` and `extensions`
//! directories that more than one operation has to reach inside them.
//!
//! ## Why it exists
//!
//! Every one of these was declared where it was first needed, then copied.
//! `../Rest/Target/Microsoft/VSCode` was a private `const Root` in `Extensions`,
//! `Server` and `Artifact::Server`; `../../Dependency/Microsoft/Dependency/Editor`
//! a private `const Dependency` in `Server` and `Artifact::Server`; `extensions`
//! a bare literal in four places across two different layouts. `Reach` spelled
//! the same target tree a fourth time with `/out` already appended.
//!
//! A tree renamed in one module and not another is a build that reads one tree
//! and writes another, and it fails at run time rather than at compile time.
//! `Server`'s own doc claimed "`Dependency` and `Root` are the only paths here"
//! while both were spelled three times in the tree.
//!
//! One address per fact means a rename is one edit and the compiler finds every
//! reader.
//!
//! ## What it refuses
//!
//! - A derived path: this family names the facts, not the compositions. A
//!   caller that needs `out/vs` joins `Out` onto `Target` itself, so no module
//!   can invent a position that `Layout` does not name.
//! - An absolute path: every value stays relative to the build's working
//!   directory, so nothing here outlives the run that resolved it. `Test/` runs
//!   from the crate root and a build runs from `Element/Output`; a caller that
//!   needs an absolute path resolves one at the point it knows the directory.
//!
//! ## Schema index
//!
//! `Layout` declares the two trees, `Dependency` and `Target`, and the three
//! directory names, `Source`, `Out` and `Extension`.

pub mod Dependency;

pub mod Target;

pub mod Source;

pub mod Out;

pub mod Extension;
