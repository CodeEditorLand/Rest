//! # Define::Rewriting::Imported: the imported name of a module-export name

/// The imported name of a module-export name.
pub(in crate::Define) fn Fn(It:&ModuleExportName) -> String {

	match It {
		ModuleExportName::IdentifierName(Each) => {
			Each.name.as_str().to_string()
		},

		ModuleExportName::IdentifierReference(Each) => {
			Each.name.as_str().to_string()
		},

		ModuleExportName::StringLiteral(Each) => {
			Each.value.as_str().unwrap_or("").to_string()
		},
	}
}

use Syntactic::TypeScript::Oxc::Ast::ast::ModuleExportName;
