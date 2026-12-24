//! # Rewrite::Shapes::Drag::Scanning: Scanning category router
//!
//! ## Contract
//!
//! - Declares the `Scanning` children of `Rewrite::Shapes::Drag`: `Extract`,
//!   `Visit_Rules`, `Collect_Rule`, `Region_Value`; each is read from
//!   `Drag/<Child>.rs`.
//!
//! ## Limits
//!
//! - Declaration file; the leaves own the behavior.

#[path = "Extract.rs"]
pub mod Extract;

#[path = "Visit_Rules.rs"]
pub mod Visit_Rules;

#[path = "Collect_Rule.rs"]
pub mod Collect_Rule;

#[path = "Region_Value.rs"]
pub mod Region_Value;
