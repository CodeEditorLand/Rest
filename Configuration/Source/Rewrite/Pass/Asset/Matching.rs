//! # Rewrite::Pass::Asset::Matching: Matching category router
//!
//! ## Contract
//!
//! - Declares the `Matching` children of `Rewrite::Pass::Asset`: `Report`,
//!   `Marker`, `Original`, `Tree`; each is read from `Asset/<Child>.rs`.
//!
//! ## Limits
//!
//! - Declaration file; the leaves own the behavior.

#[path = "Report.rs"]
pub mod Report;

#[path = "Marker.rs"]
pub mod Marker;

#[path = "Original.rs"]
pub mod Original;

#[path = "Tree.rs"]
pub mod Tree;
