//! # Schema::Inventory::Parse::Proxy_Collector::ImplVisit: Visit for Struct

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
use super::Struct;


	impl<'a> Visit<'a> for Struct {
		fn visit_call_expression(&mut self, It:&CallExpression<'a>) {
			if let Expression::Identifier(ID) = &It.callee {
				if ID.name.as_str() == "createProxyIdentifier" {
					self.Count += 1;
				}
			}

			walk::walk_call_expression(self, It);
		}
	
}
