//! # Substitute::Infer::Name

use bbtree::unsync::BBTreeSet;
use oxc_allocator::Allocator;
use oxc_ast::ast::Declaration;
use oxc_ast::ast::ImportOrExportKind;
use oxc_ast::ast::ModuleExportName;
use oxc_ast::ast::Statement;

use crate::Substitute::Type;


/// The text of one export name.
pub(crate) fn Fn(Each:&ModuleExportName) -> String {
	match Each {
		ModuleExportName::IdentifierName(Each) => Each.name.to_string(),

		ModuleExportName::IdentifierReference(Each) => Each.name.to_string(),

		ModuleExportName::StringLiteral(Each) => {
			Each.value.as_str().unwrap_or("").to_string()
		},
	}
}
