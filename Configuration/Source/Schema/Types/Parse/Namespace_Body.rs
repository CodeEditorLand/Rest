//! # Schema::Types::Parse::Namespace_Body

use std::path::Path;

use oxc_allocator::Allocator;
use oxc_ast::ast::Declaration;
use oxc_ast::ast::Statement;
use oxc_ast::ast::TSModuleBlock;
use oxc_ast::ast::TSNamespaceDeclarationBody;
use oxc_ast::ast::TSType;
use oxc_ast::ast::VariableDeclaration;
use oxc_ast::ast::VariableDeclarationKind;
use serde::Deserialize;
use serde::Serialize;
use crate::Schema::Types::Parse::Variables::Fn as Variables;
use crate::Schema::Types::Struct as Types;


	/// Walks one namespace's exported declarations for variables and
	/// functions.
	pub(crate) fn Fn(
		Body:&TSNamespaceDeclarationBody<'_>,

		Text:&str,

		Out:&mut Types,
	) {
		let TSNamespaceDeclarationBody::TSModuleBlock(Block) = Body else {
			return;
		};

		for Statement in &Block.body {
			let Statement::ExportDeclaration(Export) = Statement else {
				continue;
			};

			match &Export.declaration {
				Declaration::VariableDeclaration(Variable) => {
					Variables(Variable, Text, Out);
				},

				Declaration::FunctionDeclaration(Function) => {
					if let Some(ID) = &Function.id {
						Out.Functions.push(ID.name.to_string());
					}
				},

				_ => {},
			}
		}
	}
