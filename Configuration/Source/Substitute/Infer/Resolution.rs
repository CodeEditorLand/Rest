//! # Substitute::Infer::Resolution

use bbtree::unsync::BBTreeSet;
use oxc_allocator::Allocator;
use oxc_ast::ast::Declaration;
use oxc_ast::ast::ImportOrExportKind;
use oxc_ast::ast::ModuleExportName;
use oxc_ast::ast::Statement;

use crate::Substitute::Type;


/// What one name's presence could be established as.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Enum {
	/// The module exports the name.
	Present,

	/// The module's surface is closed and does not export the name.
	Absent,

	/// The module's surface is open, so the name could not be refuted.
	Unresolved,
}
