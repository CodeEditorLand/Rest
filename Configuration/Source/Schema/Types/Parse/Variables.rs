//! # Schema::Types::Parse::Variables: records `const` variable names and the subset whose type references `Event`

/// Records `const` variable names and the subset whose type references
/// `Event`.
pub(crate) fn Fn(
	Variable: &VariableDeclaration<'_>,

	Text: &str,

	Out: &mut Types,
) {
	if Variable.kind != VariableDeclarationKind::Const {
		return;
	}

	for Declarator in &Variable.declarations {
		let Name = crate::Schema::API::Pattern_Name::Fn(&Declarator.id, Text);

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

use Syntactic::TypeScript::Oxc::{
	Allocator,
	Ast::ast::{
		Declaration,
		Statement,
		TSModuleBlock,
		TSNamespaceDeclarationBody,
		TSType,
		VariableDeclaration,
		VariableDeclarationKind,
	},
};
use serde::{Deserialize, Serialize};

use crate::Schema::Types::{
	Parse::Is_Event::Fn as Is_Event,
	SchemaTypes as Types,
};
