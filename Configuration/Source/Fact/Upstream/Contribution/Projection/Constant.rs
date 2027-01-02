//! # Fact::Upstream::Contribution::Projection::Constant: the schema, artifact and provenance constants
//!
//! ## Contract
//!
//! - Declares the constant leaves: `Schema` (registry schema tag),
//!   `Artifact_Name` and `TypeScript_Name` (generated file names),
//!   `Rust_Artifact_Path` and `TypeScript_Artifact_Path` (repository-relative
//!   generated artifact paths), `Source_Path` (shared knowledge store) and
//!   `Derived_Provenance` (stamped provenance).
//!
//! ## Limits
//!
//! - Literal constants only; no runtime behavior.

pub mod Artifact_Name;

pub mod Derived_Provenance;

pub mod Rust_Artifact_Path;

pub mod Schema;

pub mod Source_Path;

pub mod TypeScript_Artifact_Path;

pub mod TypeScript_Name;
