//! # Schema::Inventory::Dts

/// Inventory of `vscode.d.ts` declarations and namespace surfaces.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct InventoryDts {
	/// Top-level namespace declarations in `declare module 'vscode'`, including
	/// ambient declarations without `export`.
	pub Namespaces:usize,

	/// Exported top-level non-namespace declarations.
	pub Declarations:usize,

	/// Exported declarations directly inside any top-level namespace.
	pub Members:usize,

	/// `(Namespace, Name)` pairs for exported members of top-level namespaces,
	/// including ambient namespaces declared without `export`, in source order.
	pub Surface:Vec<(String, String)>,
}

use std::path::Path;

use bbtree::unsync::BBTreeMap;
use Syntactic::TypeScript::{
	Oxc::{
		Allocator,
		Ast::ast::{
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
		},
	},
	Traverse::{Visit, walk},
};
use serde::{Deserialize, Serialize};

use crate::Schema::Collect::Key_Name::Fn as Key_Name;
