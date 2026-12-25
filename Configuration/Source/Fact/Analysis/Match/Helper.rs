//! # Fact::Analysis::Match::Helper: the same-file helper pre-pass
//!
//! ## Contract
//!
//! - `Site`: one same-file call site of a helper function - its line and each
//!   argument resolved to a string key.
//! - `Helpers`: same-file top-level helper functions - each parameter name list
//!   and the call sites that pass a key into it.
//! - `Helpers_Of`: collects the parameter names and call sites per helper.
//! - `Site_Collector`: the call-site visitor for the helper pre-pass.
//!
//! ## Limits
//!
//! - Same-file top-level `FunctionDeclaration`s only; no cross-file calls and
//!   no nested functions.

pub mod Helpers;

pub mod Helpers_Of;

pub mod Site;

pub mod Site_Collector;
