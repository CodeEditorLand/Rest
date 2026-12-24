//! # Inline::Runtime::Helper: the import, definition and module-name helpers
//!
//! ## Contract
//!
//! - `Emitted(<Name>) -> String`: the module name OXC emits, per helper.
//! - `Imported(<Line>) -> Option<(&'static str, String)>`: the helper and local
//!   name an import or require line names.
//! - `Definition(<Name>, <Local>) -> String`: the definition of one helper,
//!   under the local name the emitter chose.
//!
//! ## Limits
//!
//! - Nothing at this level: declaration file; each child owns its contract.

pub mod Definition;

pub mod Emitted;

pub mod Imported;
