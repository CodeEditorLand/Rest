//! # NLS::Replace::Contract: the replaced span and inline formatter shapes
//!
//! ## Contract
//!
//! - `Hit`: one replaced call span (`Start`, `End`, `Replacement`).
//! - `Format_One`: the self-contained formatter for one `localize` call with a
//!   non-literal trailing argument.
//! - `Format_Two`: the self-contained formatter for one `localize2` call with a
//!   non-literal trailing argument.
//!
//! ## Limits
//!
//! - Nothing at this level: declaration file; each child owns its contract.

pub mod Format_One;

pub mod Format_Two;

pub mod Hit;
