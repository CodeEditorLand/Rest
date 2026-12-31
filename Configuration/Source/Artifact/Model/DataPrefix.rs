//! # Artifact::Model::DataPrefix: the inline JavaScript prefix
//!
//! ## Contract
//!
//! - `Const`: the `data:text/javascript,` prefix that marks a candidate as an
//!   inline JavaScript body.
//!
//! ## Limits
//!
//! - Nothing at this level: one constant.

/// The prefix that marks a candidate as an inline JavaScript body.
pub const Const: &str = "data:text/javascript,";
