//! # Rewrite::Shapes::Terminal::Matching: Matching category router
//!
//! ## Contract
//!
//! - Declares the `Matching` children of `Rewrite::Shapes::Terminal`: `Marker`,
//!   `Signature`, `Module_Suffix`, `Owned`, `Land_Program_Embedded`; each is
//!   read from `Terminal/<Child>.rs`.
//!
//! ## Limits
//!
//! - Declaration file; the leaves own the behavior.

#[path = "Marker.rs"]
pub mod Marker;

#[path = "Signature.rs"]
pub mod Signature;

#[path = "Module_Suffix.rs"]
pub mod Module_Suffix;

#[path = "Owned.rs"]
pub mod Owned;

#[path = "Land_Program_Embedded.rs"]
pub mod Land_Program_Embedded;
