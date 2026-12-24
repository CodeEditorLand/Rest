//! # Schema::API::Params::Type_Text


/// Reads one parameter type annotation as compact text.
pub(crate) fn Fn(Annotation:Option<&TSTypeAnnotation<'_>>, Text:&str) -> String {
	Annotation
		.map(|Each| crate::Schema::Collect::Slice::Fn(Text, Each.type_annotation.span()))
		.unwrap_or_default()
}

use oxc_ast::ast::FormalParameters;
use oxc_ast::ast::Function;
use oxc_ast::ast::TSTypeAnnotation;
use oxc_span::GetSpan;

use crate::Schema::Shape::API_Param::Struct as API_Param;
use crate::Schema::Shape::Method_Param::Struct as Method_Param;
