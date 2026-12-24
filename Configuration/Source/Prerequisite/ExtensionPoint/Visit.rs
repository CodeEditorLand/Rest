//! # Prerequisite::ExtensionPoint::Visit: the registration selection pass
//!
//! ## Contract
//!
//! - `Collector`: owns only strings: the tree is walked file by file, and a
//!   registration in one file can only be resolved against declarations and
//!   call sites in others.
//!
//! ## Limits
//!
//! - Nothing at this level: declaration file; each child owns its contract.

pub mod Collector;
