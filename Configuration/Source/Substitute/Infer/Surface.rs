//! # Substitute::Infer::Surface

/// The runtime export surface of one module.
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct Struct {
	/// Names exported as values.
	pub Names:BBTreeSet<String>,

	/// Names exported as types only.
	pub Types:BBTreeSet<String>,

	/// Whether the module forwards a `default` export.
	pub Default:bool,

	/// Whether an `export *` makes the surface open.
	pub Opaque:bool,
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
