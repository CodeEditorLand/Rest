//! # NLS::Extract::Contract: the key and module shapes
//!
//! ## Contract
//!
//! - `Key`: one localization key as it is written: a string literal or an info
//!   object with an optional translator comment; `As_str` reads the key text
//!   and `To_JSON` renders it as the metadata document does.
//! - `Module`: one module's localization keys and default messages.
//!
//! ## Limits
//!
//! - Nothing at this level: declaration file; each child owns its contract.

pub mod Key;

pub mod Module;
