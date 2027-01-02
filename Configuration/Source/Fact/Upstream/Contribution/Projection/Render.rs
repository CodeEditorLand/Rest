//! # Fact::Upstream::Contribution::Projection::Render: the deterministic Rust and TypeScript registries
//!
//! ## Contract
//!
//! - Declares the render leaves: `Rust` and `TypeScript` (the two artifacts),
//!   `Both` (concurrent render of both), `Header` (the provenance and contract
//!   header), `Rust_Literal` and `Unsigned_Literal` (Rust literal emission),
//!   `TypeScript_Interface` and `TypeScript_String` (TypeScript emit helpers).
//!
//! ## Limits
//!
//! - Pure text rendering; file writing and store publication stay in
//!   `Projection::Store`.

pub mod Both;

pub mod Header;

pub mod Rust;

pub mod Rust_Literal;

pub mod TypeScript;

pub mod TypeScript_Interface;

pub mod TypeScript_String;

pub mod Unsigned_Literal;
