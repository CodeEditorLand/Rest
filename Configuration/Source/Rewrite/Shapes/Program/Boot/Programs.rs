//! # Rewrite::Shapes::Program::Boot::Programs: Programs category router
//!
//! ## Contract
//!
//! - Declares the `Programs` children of `Rewrite::Shapes::Program::Boot`:
//!   `Live`, `Boot`, `Boot_Steps`, `Boot_Main`, `Apply_Boot`; each is read from
//!   `Boot/<Child>.rs`.
//!
//! ## Limits
//!
//! - Declaration file; the leaves own the behavior.

#[path = "Live.rs"]
pub mod Live;

#[path = "Boot.rs"]
pub mod Boot;

#[path = "Boot_Steps.rs"]
pub mod Boot_Steps;

#[path = "Boot_Main.rs"]
pub mod Boot_Main;

#[path = "Apply_Boot.rs"]
pub mod Apply_Boot;
