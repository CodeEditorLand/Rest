//! # Schema::Inventory::Shape_Digits


/// Whether `Name` ends with `Shape` followed by one or more ASCII digits.
pub(crate) fn Fn(Name:&str) -> bool {
	let Trimmed = Name.trim_end_matches(|Each:char| Each.is_ascii_digit());

	Trimmed.len() < Name.len() && Trimmed.ends_with("Shape")
}

use std::path::Path;

use bbtree::unsync::BBTreeMap;
use oxc_allocator::Allocator;
use oxc_ast::ast::BindingPattern;
use oxc_ast::ast::CallExpression;
use oxc_ast::ast::Declaration;
use oxc_ast::ast::Expression;
use oxc_ast::ast::Statement;
use oxc_ast::ast::TSModuleBlock;
use oxc_ast::ast::TSNamespaceDeclaration;
use oxc_ast::ast::TSNamespaceDeclarationBody;
use oxc_ast::ast::TSSignature;
use oxc_ast::ast::VariableDeclarationKind;
use oxc_ast_visit::Visit;
use oxc_ast_visit::walk;
use serde::Deserialize;
use serde::Serialize;

use crate::Schema::Collect::Key_Name::Fn as Key_Name;
