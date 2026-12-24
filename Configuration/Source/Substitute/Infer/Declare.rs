//! # Substitute::Infer::Declare

use bbtree::unsync::BBTreeSet;
use oxc_allocator::Allocator;
use oxc_ast::ast::Declaration;
use oxc_ast::ast::ImportOrExportKind;
use oxc_ast::ast::ModuleExportName;
use oxc_ast::ast::Statement;

use crate::Substitute::Type;
use crate::Substitute::Infer::Surface::Struct as Surface;


/// Record the names one declaration binds.
pub(crate) fn Fn(Each:&Declaration, Surface:&mut Surface) {
	match Each {
		Declaration::VariableDeclaration(Each) => {
			for Declarator in &Each.declarations {
				match &Declarator.id {
					oxc_ast::ast::BindingPattern::BindingIdentifier(Each) => {
						Surface.Names.insert(Each.name.to_string());
					},

					_ => {},
				}
			}
		},

		Declaration::FunctionDeclaration(Each) => {
			match &Each.id {
				Some(Each) => {
					Surface.Names.insert(Each.name.to_string());
				},

				None => {},
			}
		},

		Declaration::ClassDeclaration(Each) => {
			match &Each.id {
				Some(Each) => {
					Surface.Names.insert(Each.name.to_string());
				},

				None => {},
			}
		},

		Declaration::TSEnumDeclaration(Each) => {
			Surface.Names.insert(Each.id.name.to_string());
		},

		Declaration::TSTypeAliasDeclaration(Each) => {
			Surface.Types.insert(Each.id.name.to_string());
		},

		Declaration::TSInterfaceDeclaration(Each) => {
			Surface.Types.insert(Each.id.name.to_string());
		},

		_ => {},
	}
}
