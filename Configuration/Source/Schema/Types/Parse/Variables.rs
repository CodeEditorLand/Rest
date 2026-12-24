//! # Schema::Types::Parse::Variables


	/// Records `const` variable names and the subset whose type references
	/// `Event`.
	pub(crate) fn Fn(Variable:&VariableDeclaration<'_>, Text:&str, Out:&mut Types) {
		if Variable.kind != VariableDeclarationKind::Const {
			return;
		}

		for Declarator in &Variable.declarations {
			let Name =
				crate::Schema::API::Pattern_Name::Fn(&Declarator.id, Text);

			if Declarator
				.type_annotation
				.as_deref()
				.is_some_and(|Annotation| Is_Event(&Annotation.type_annotation))
			{
				Out.Events.push(Name.clone());
			}

			Out.Variables.push(Name);
		}
	}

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
use crate::Schema::Types::Parse::Is_Event::Fn as Is_Event;
use crate::Schema::Types::Struct as Types;
