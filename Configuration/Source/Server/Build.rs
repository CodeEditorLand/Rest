//! # Server::Build: build run, staging and tree-shaping phase leaves
//!
//! ## Contract
//!
//! - Declares the `Build` children of `Server`: `Run`, `Staging`, `Carry`,
//!   `File`, `Map` and `Polyfill`; each is read from `Server/<Child>.rs`.
//!
//! ## Limits
//!
//! - Declaration file; the leaves own the behaviour.

#[path = "Run.rs"]
pub mod Run;

#[path = "Staging.rs"]
pub mod Staging;

#[path = "Carry.rs"]
pub mod Carry;

#[path = "File.rs"]
pub mod File;

#[path = "Map.rs"]
pub mod Map;

#[path = "Polyfill.rs"]
pub mod Polyfill;
