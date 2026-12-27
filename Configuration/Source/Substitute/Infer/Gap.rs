//! # Substitute::Infer::Gap

/// One name a contract requires and a module does not establish.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Struct {
	/// `Original` or `Provider`.
	pub Side:&'static str,

	/// The export name in question.
	pub Name:String,

	/// Whether the name is absent or merely unresolved.
	pub Resolution:Resolution,
}

use bbtree::unsync::BBTreeSet;
use Syntactic::TypeScript::Oxc::Allocator;
use Syntactic::TypeScript::Oxc::Ast::ast::{
	Declaration,
	ImportOrExportKind,
	ModuleExportName,
	Statement,
};

use crate::Substitute::{
	Infer::{Name::Fn as Name, Resolution::Enum as Resolution},
	Type,
};
