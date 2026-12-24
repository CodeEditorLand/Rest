//! # Bundle::Manifest::Constants: the request and manifest schema identifiers
//!
//! ## Contract
//!
//! - `Request_Schema`: `land.rest.bundle.request.v1`, the request schema this
//!   module reads.
//! - `Manifest_Schema`: `land.rest.bundle.v1`, the manifest schema this module
//!   writes.
//!
//! ## Limits
//!
//! - Nothing at this level: declaration file; each child owns one constant.

pub mod Manifest_Schema;

pub mod Request_Schema;
