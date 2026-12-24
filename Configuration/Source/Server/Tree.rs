//! # Server::Tree: dependency, gate, generated, product and stylesheet leaves
//!
//! ## Contract
//!
//! - Declares the `Tree` children of `Server`: `Gate`, `Dependency`,
//!   `Generated`, `Product` and `Stylesheet`; each is read from
//!   `Server/<Child>.rs`.
//!
//! ## Limits
//!
//! - Declaration file; the leaves own the behaviour.

#[path = "Gate.rs"]
pub mod Gate;

#[path = "Dependency.rs"]
pub mod Dependency;

#[path = "Generated.rs"]
pub mod Generated;

#[path = "Product.rs"]
pub mod Product;

#[path = "Stylesheet.rs"]
pub mod Stylesheet;
