//! # Configure::Subject: which kind of configuration registration a selection names
//!
//! ## Contract
//!
//! - `ConfigureSubject`: the registration shape the selection names - `Boolean` for a `new
//!   EditorBooleanOption(...)` default, `Schema` for a schema property's string
//!   `default`.
//!
//! ## Limits
//!
//! - Nothing beyond the two shapes.

/// Which kind of configuration registration a selection names.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ConfigureSubject {

	/// A `new EditorBooleanOption(...)` registration whose default is boolean.
	Boolean,

	/// A schema object property whose `default` is a string literal.
	Schema,
}
