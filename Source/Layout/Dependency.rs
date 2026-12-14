//! # Layout::Dependency: the editor source tree the build reads
//!
//! ## What this is
//!
//! The upstream VS Code checkout this product compiles: TypeScript under
//! `src/`, and the descriptors, server resources and extension directories at
//! its root.
//!
//! ## Why it exists
//!
//! It was a private `const Dependency` in `Server` and again in
//! `Artifact::Server`, each carrying its own copy of the same relative path.
//!
//! ## What it refuses
//!
//! - A written tree: nothing here is derived or produced, so no build step can
//!   half-fill it and no clean can empty it.
//! - A resolved path: it is relative to the build's working directory
//!   (`Element/Output`), so it is not a path a test can open from the crate
//!   root without joining its own way up first.

/// The dependency the product is built from, relative to the build's working
/// directory (`Element/Output`).
pub const Const:&str = "../../Dependency/Microsoft/Dependency/Editor";
