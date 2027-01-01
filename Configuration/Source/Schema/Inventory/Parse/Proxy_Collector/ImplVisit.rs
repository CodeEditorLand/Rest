//! # Schema::Inventory::Parse::Proxy_Collector::ImplVisit: Visit for Struct

impl<'a> Visit<'a> for ParseProxy_Collector {

	fn visit_call_expression(&mut self, It:&CallExpression<'a>) {
		if let Expression::Identifier(ID) = &It.callee {
			if ID.name.as_str() == "createProxyIdentifier" {
				self.Count += 1;
			}
		}

		walk::walk_call_expression(self, It);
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

use crate::Schema::Collect::Key_Name::Fn as Key_Name;

use super::ParseProxy_Collector;
