//! # Substitute::Infer::Resolution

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

use bbtree::unsync::BBTreeSet;
use Syntactic::TypeScript::Oxc::Allocator;
use Syntactic::TypeScript::Oxc::Ast::ast::{
	Declaration,
	ImportOrExportKind,
	ModuleExportName,
	Statement,
};

use crate::Substitute::Type;
