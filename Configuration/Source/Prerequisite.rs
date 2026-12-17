//! # Prerequisite: the artifacts upstream generates before it compiles
//!
//! ## What this is
//!
//! The inputs a TypeScript compile of the editor depends on but does not
//! produce itself: today, the API proposal registry.
//!
//! ## Why it exists
//!
//! `compile-client` in Microsoft's build runs several generators before it
//! transpiles anything - API proposal names, extension points, standalone
//! enums, codicons. A compiler that walks `src/**/*.ts` and emits JavaScript
//! cannot replace that task, because the task produces files the sources
//! import.
//!
//! ## What it refuses
//!
//! - A silent empty result: a declarations directory with no proposals is an
//!   error, not an empty registry, so a wrong path cannot look like a project
//!   with no proposals.
//! - A guessed name: only `vscode.proposed.<name>.d.ts` yields a proposal; the
//!   pattern is the identity, not a substring search.
//!
//! Schema index: `Prerequisite` declares its child modules.

pub mod Proposal;

pub mod ExtensionPoint;
