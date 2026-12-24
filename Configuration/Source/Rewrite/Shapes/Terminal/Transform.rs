//! # Rewrite::Shapes::Terminal::Transform: Transform category router
//!
//! ## Contract
//!
//! - Declares the `Transform` children of `Rewrite::Shapes::Terminal`:
//!   `Effect`, `Apply`, `Land_Body`, `Block_End`; each is read from
//!   `Terminal/<Child>.rs`.
//!
//! ## Limits
//!
//! - Declaration file; the leaves own the behavior.

#[path = "Effect.rs"]
pub mod Effect;

#[path = "Apply.rs"]
pub mod Apply;

#[path = "Land_Body.rs"]
pub mod Land_Body;

#[path = "Block_End.rs"]
pub mod Block_End;
