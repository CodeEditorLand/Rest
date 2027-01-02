//! # Test::Build::Extension::Report::Model: what one extension test staging pass produced
//!
//! ## Contract
//!
//! - `Struct`: `Modules`, `Fixtures`, `Runner`, `Cached`, `Converted`; methods live in the sibling leaves.
//!
//! ## Limits
//!
//! - Data declaration only; methods are implemented in the sibling leaves.

/// What one extension test staging pass produced.
pub struct Struct {
	pub Modules: Vec<Module_Row>,

	pub Fixtures: Vec<File_Row>,

	pub Runner: Vec<File_Row>,

	pub Cached: usize,

	pub Converted: usize,
}

use super::super::Row::File_Row::Struct as File_Row;
use super::super::Row::Module_Row::Struct as Module_Row;
