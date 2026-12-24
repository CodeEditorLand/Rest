//! # Rewrite::Shapes::Drag::Tokens: Tokens category router
//!
//! ## Contract
//!
//! - Declares the `Tokens` children of `Rewrite::Shapes::Drag`: `Drag_Token`,
//!   `No_Drag_Token`, `Selectors`, `Values`, `JSON`; each is read from
//!   `Drag/<Child>.rs`.
//!
//! ## Limits
//!
//! - Declaration file; the leaves own the behavior.

#[path = "Drag_Token.rs"]
pub mod Drag_Token;

#[path = "No_Drag_Token.rs"]
pub mod No_Drag_Token;

#[path = "Selectors.rs"]
pub mod Selectors;

#[path = "Values.rs"]
pub mod Values;

#[path = "JSON.rs"]
pub mod JSON;
