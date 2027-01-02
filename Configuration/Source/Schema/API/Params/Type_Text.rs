//! # Schema::API::Params::Type_Text: reads one parameter type annotation as compact text

/// Reads one parameter type annotation as compact text.
pub(crate) fn Fn(
	Annotation: Option<&TSTypeAnnotation<'_>>,

	Text: &str,
) -> String {
	Annotation
		.map(|Each| {
			crate::Schema::Collect::Slice::Fn(Text, Each.type_annotation.span())
		})
		.unwrap_or_default()
}

use Syntactic::TypeScript::Oxc::{
	Ast::ast::{FormalParameters, Function, TSTypeAnnotation},
	GetSpan,
};

use crate::Schema::Shape::{
	API_Param::ShapeAPI_Param as API_Param,
	Method_Param::ShapeMethod_Param as Method_Param,
};
