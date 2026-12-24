//! # Rewrite::Shapes::Payload::Entry::Optimizations: Optimizations category router
//!
//! ## Contract
//!
//! - Declares the `Optimizations` children of
//!   `Rewrite::Shapes::Payload::Entry`: `Lazy_Paint`, `Interactivity`,
//!   `Paint_Prime`, `Telemetry_Off`; each is read from `Entry/<Child>.rs`.
//!
//! ## Limits
//!
//! - Declaration file; the leaves own the behavior.

#[path = "Lazy_Paint.rs"]
pub mod Lazy_Paint;

#[path = "Interactivity.rs"]
pub mod Interactivity;

#[path = "Paint_Prime.rs"]
pub mod Paint_Prime;

#[path = "Telemetry_Off.rs"]
pub mod Telemetry_Off;
