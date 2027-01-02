//! # Fact::Upstream::Contribution::Projection::Test::Store: artifact freshness check tests
//!
//! ## Contract
//!
//! - Declares the leaf: `Check_Accepts_Fresh_Bytes_And_Refuses_Stale_Bytes`
//!   (check accepts matching committed bytes and refuses a stale artifact).
//!
//! ## Limits
//!
//! - Nothing at this level: declaration file; the child owns one test.

pub mod Check_Accepts_Fresh_Bytes_And_Refuses_Stale_Bytes;
