//! # NLS::Replace::Rewrite: replace every known localization call
//!
//! ## Contract
//!
//! - `Fn(Source: &str, Bundle: &BBTreeMap<String, String>) -> String`: parses
//!   `<Source>` as TypeScript and rewrites every known localization call.
//! - `Collector`: collects the calls whose key the bundle translates.
//!
//! ## Limits
//!
//! - Nothing at this level: declaration file; each child owns its contract.

pub mod Collector;

pub mod Fn;
