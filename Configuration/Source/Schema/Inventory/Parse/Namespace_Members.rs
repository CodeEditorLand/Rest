//! # Schema::Inventory::Parse::Namespace_Members: walks one top-level namespace's immediate exported declarations

/// Walks one top-level namespace's immediate exported declarations.
pub(crate) fn Fn(
	Namespace: &TSNamespaceDeclaration<'_>,

	Current: &str,

	Surface: bool,

	Text: &str,

	Out: &mut Dts,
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
			Out.Surface.push(SurfaceMember {
				Namespace: Current.to_string(),

				Name,

				Kind: super::Decl_Kind::Fn(&Export.declaration).to_string(),

				Documentation: super::Leading_Doc::Fn(
					Text,
					Export.span.start as usize,
				),
			});
		}
	}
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

use crate::Schema::{
	Collect::Key_Name::Fn as Key_Name,
	Inventory::{
		Dts::{InventoryDts as Dts, SurfaceMember},
		Parse::Decl_Name::Fn as Decl_Name,
	},
};
