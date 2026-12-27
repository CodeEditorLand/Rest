//! # Schema::Inventory::Dts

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

use std::path::Path;

use bbtree::unsync::BBTreeMap;
use Syntactic::TypeScript::Oxc::Allocator;
use Syntactic::TypeScript::Oxc::Ast::ast::{
	BindingPattern,
	CallExpression,
	Declaration,
	Expression,
	Statement,
	TSModuleBlock,
	TSNamespaceDeclaration,
	TSNamespaceDeclarationBody,
	TSSignature,
	VariableDeclarationKind,
};
use Syntactic::TypeScript::Traverse::{Visit, walk};
use serde::{Deserialize, Serialize};

use crate::Schema::Collect::Key_Name::Fn as Key_Name;
