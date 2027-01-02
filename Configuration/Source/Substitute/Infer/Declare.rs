//! # Substitute::Infer::Declare: record the names one declaration binds

/// Record the names one declaration binds.
pub(crate) fn Fn(Each: &Declaration, Surface: &mut Surface) {
	match Each {
		Declaration::VariableDeclaration(Each) => {
			for Declarator in &Each.declarations {
				match &Declarator.id {
					Syntactic::TypeScript::Oxc::Ast::ast::BindingPattern::BindingIdentifier(Each) => {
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

use bbtree::unsync::BBTreeSet;
use Syntactic::TypeScript::Oxc::{
	Allocator,
	Ast::ast::{Declaration, ImportOrExportKind, ModuleExportName, Statement},
};

use crate::Substitute::{Infer::Surface::InferSurface as Surface, Type};
