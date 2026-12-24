//! # Substitute::Infer::Gap

use bbtree::unsync::BBTreeSet;
use oxc_allocator::Allocator;
use oxc_ast::ast::Declaration;
use oxc_ast::ast::ImportOrExportKind;
use oxc_ast::ast::ModuleExportName;
use oxc_ast::ast::Statement;

use crate::Substitute::Type;
use crate::Substitute::Infer::Resolution::Enum as Resolution;
use crate::Substitute::Infer::Name::Fn as Name;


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
