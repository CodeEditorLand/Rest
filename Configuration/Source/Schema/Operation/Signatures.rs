//! # Schema::Operation::Signatures: Signatures category router
//!
//! ## Contract
//!
//! - Declares the `Signatures` children of `Schema::Operation`: `API_Params`,
//!   `Fn`, `Fn_With_API`, `Model_Fn`, `Fn_With_Model`; each is read from
//!   `Operation/<Child>.rs`.
//!
//! ## Limits
//!
//! - Declaration file; the leaves own the behavior.

#[path = "API_Params.rs"]
pub mod API_Params;

#[path = "Fn.rs"]
pub mod Fn;

#[path = "Fn_With_API.rs"]
pub mod Fn_With_API;

#[path = "Model_Fn.rs"]
pub mod Model_Fn;

#[path = "Fn_With_Model.rs"]
pub mod Fn_With_Model;
