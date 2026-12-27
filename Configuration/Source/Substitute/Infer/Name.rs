//! # Substitute::Infer::Name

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

use bbtree::unsync::BBTreeSet;
use Syntactic::TypeScript::Oxc::Allocator;
use Syntactic::TypeScript::Oxc::Ast::ast::{
	Declaration,
	ImportOrExportKind,
	ModuleExportName,
	Statement,
};

use crate::Substitute::Type;
