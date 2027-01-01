//! # Configure::Terminal::Property: the setting this operation flips
//!
//! ## Contract
//!
//! - `Const`: `terminal.integrated.gpuAcceleration`, the setting this operation
//!   flips.
//!
//! ## Limits
//!
//! - Nothing at this level: one constant.

/// The setting whose default is flipped.
pub const Const: &str = "terminal.integrated.gpuAcceleration";
