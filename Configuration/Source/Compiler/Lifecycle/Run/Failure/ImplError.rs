//! # Compiler::Lifecycle::Run::Failure::ImplError: mark the failure as an error
//!
//! ## Contract
//!
//! - `Error`: marks `Enum` as a `std::error::Error` with no extra methods.
//!
//! ## Limits
//!
//! - It adds no behaviour beyond the marker.

use super::Enum;

impl std::error::Error for Enum {}
