//! # Configure::EditContext::Marker: the rewritten-module marker
//!
//! ## Contract
//!
//! - `Const`: the text prepended to a rewritten module.
//!
//! ## Limits
//!
//! - Nothing at this level: one constant.

/// The marker the rewritten module carries.
pub const Const: &str = "/* __LAND_FORCE_TEXTAREA_INPUT__ */";
