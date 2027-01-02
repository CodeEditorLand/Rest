//! # Schema::Build::Property_Field: adds one `readonly <field>: LanguageFeatureRegistry<T>` field

/// Adds one `readonly <field>: LanguageFeatureRegistry<T>` field.
pub(crate) fn Fn(
	Property: &TSPropertySignature<'_>,

	Text: &str,

	Out: &mut Vec<Field>,
) {
	let Some(Name) = Key_Name(&Property.key) else {
		return;
	};

	let Some(Annotation) = &Property.type_annotation else {
		return;
	};

	if !Property.readonly || !Is_Registry(&Annotation.type_annotation) {
		return;
	}

	Out.push(Field {
		Name,

		Type: Slice(Text, Annotation.type_annotation.span()),

		Readonly: Property.readonly,
	});
}

use std::path::{Path, PathBuf};

use bbtree::unsync::BBTreeMap;
use Syntactic::TypeScript::{
	Oxc::{
		Allocator,
		Ast::{
			ast::{
				BindingPattern,
				BindingRestElement,
				CallExpression,
				Declaration,
				Expression,
				FormalParameter,
				FormalParameterKind,
				FormalParameterRest,
				FormalParameters,
				ObjectExpression,
				ObjectPropertyKind,
				PropertyKey,
				Statement,
				TSInterfaceDeclaration,
				TSMethodSignature,
				TSMethodSignatureKind,
				TSModuleBlock,
				TSNamespaceDeclaration,
				TSNamespaceDeclarationBody,
				TSPropertySignature,
				TSSignature,
				TSType,
				TSTypeAnnotation,
				TSTypeName,
				VariableDeclarator,
			},
			builder::AstBuilder,
		},
		Codegen::{Codegen, Context, Gen},
		GetSpan,
		SPAN,
		SourceType,
	},
	Traverse::{Visit, walk},
};
use serde::{Deserialize, Serialize};

use crate::Schema::{
	Collect::{
		Is_Registry::Fn as Is_Registry,
		Key_Name::Fn as Key_Name,
		Slice::Fn as Slice,
	},
	Shape::Field::ShapeField as Field,
};
