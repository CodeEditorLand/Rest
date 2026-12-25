//! # Rewrite::Shapes::Program::Render::Output: Output category router
//!
//! ## Contract
//!
//! - Declares the `Output` children of `Rewrite::Shapes::Program::Render`:
//!   `Template`, `Strip_Header`, `Render`, `Render_Program`; each is read from
//!   `Render/<Child>.rs`.
//!
//! ## Limits
//!
//! - Declaration file; the leaves own the behavior.

#[path = "Template.rs"]
pub mod Template;

#[path = "Strip_Header.rs"]
pub mod Strip_Header;

#[path = "Render.rs"]
pub mod Render;

#[path = "Render_Program.rs"]
pub mod Render_Program;
