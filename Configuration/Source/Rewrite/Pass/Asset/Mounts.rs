//! # Rewrite::Pass::Asset::Mounts: Mounts category router
//!
//! ## Contract
//!
//! - Declares the `Mounts` children of `Rewrite::Pass::Asset`: `Mount`, `User`,
//!   `UserMount`, `Files`; each is read from `Asset/<Child>.rs`.
//!
//! ## Limits
//!
//! - Declaration file; the leaves own the behavior.

#[path = "Mount.rs"]
pub mod Mount;

#[path = "User.rs"]
pub mod User;

#[path = "UserMount.rs"]
pub mod UserMount;

#[path = "Files.rs"]
pub mod Files;
