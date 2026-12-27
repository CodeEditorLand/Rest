//! # Schema::API::Params::Type_Text

/// Reads one parameter type annotation as compact text.
pub(crate) fn Fn(
	Annotation:Option<&TSTypeAnnotation<'_>>,

	Text:&str,
) -> String {
	Annotation
		.map(|Each| {
			crate::Schema::Collect::Slice::Fn(Text, Each.type_annotation.span())
		})
		.unwrap_or_default()
}

use Syntactic::TypeScript::Oxc::Ast::ast::{FormalParameters, Function, TSTypeAnnotation};
use Syntactic::TypeScript::Oxc::GetSpan;

use crate::Schema::Shape::{
	API_Param::Struct as API_Param,
	Method_Param::Struct as Method_Param,
};
