//! # Configuration::Request::Effective::Model: the effective setting shapes
//!
//! ## Contract
//!
//! - Declares `Origin` (where a value came from), `Effective` (one effective
//!   setting and its provenance) and `Declared` (the upstream settings this
//!   module reads).
//!
//! ## Limits
//!
//! - Nothing at this level: declaration file; each child owns one shape.

pub mod Declared;

pub mod Effective;

pub mod Origin;
