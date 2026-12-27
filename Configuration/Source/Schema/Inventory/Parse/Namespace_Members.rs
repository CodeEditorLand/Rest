//! # Schema::Inventory::Parse::Namespace_Members

/// Walks one top-level namespace's immediate exported declarations.
pub(crate) fn Fn(
	Namespace:&TSNamespaceDeclaration<'_>,

	Current:&str,

	Surface:bool,

	Out:&mut Dts,
) {
	let TSNamespaceDeclarationBody::TSModuleBlock(Block) = &Namespace.body
	else {
		return;
	};

	for Statement in &Block.body {
		let Statement::ExportDeclaration(Export) = Statement else {
			continue;
		};

		let Some(Name) = Decl_Name(&Export.declaration) else {
			continue;
		};

		Out.Members += 1;

		if Surface {
			Out.Surface.push((Current.to_string(), Name));
		}
	}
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

use crate::Schema::{
	Collect::Key_Name::Fn as Key_Name,
	Inventory::{Dts::Struct as Dts, Parse::Decl_Name::Fn as Decl_Name},
};
