//! # NLS::Extract::Visit: the `localize` call visitors
//!
//! ## Contract
//!
//! - `Keys`: collects `localize` / `localize2` key-to-default pairs.
//! - `Messages_Keys`: collects the default message of every call in source
//!   order, including repeats.
//! - `Module_Keys`: collects every key and default message of one module in
//!   source order, keeping repeated keys.
//!
//! ## Limits
//!
//! - Nothing at this level: declaration file; each child owns its contract.

pub mod Keys;

pub mod Messages_Keys;

pub mod Module_Keys;
