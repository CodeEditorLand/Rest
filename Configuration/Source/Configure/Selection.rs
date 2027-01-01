//! # Configure::Selection: one selected configuration property
//!
//! ## Contract
//!
//! - `ConfigureSelection`: one selected configuration property (`Subject`,
//!   `Property`) and the module path that registers it (`Module`); `Property`
//!   and `Module` are owned text so a store resolver can build them.
//!
//! ## Limits
//!
//! - A selection carries no desired value, only the property, module and
//!   registration shape.

/// One selected configuration property and the module that registers it.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ConfigureSelection {
	/// The registration shape the property lives in.
	pub Subject: Subject::ConfigureSubject,

	/// The property name the registration declares.
	pub Property: String,

	/// Where the registration lives today, as a path inside the module root.
	pub Module: String,
}

use super::Subject;
