//! # Schema::Inventory::Dts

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


/// Inventory of `vscode.d.ts` declarations and namespace surfaces.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Struct {
	/// Exported top-level namespace declarations in `declare module 'vscode'`.
	pub Namespaces:usize,

	/// Exported top-level non-namespace declarations.
	pub Declarations:usize,

	/// Exported declarations directly inside any top-level namespace.
	pub Members:usize,

	/// `(Namespace, Name)` pairs for members of exported namespaces, in source
	/// order.
	pub Surface:Vec<(String, String)>,
}
