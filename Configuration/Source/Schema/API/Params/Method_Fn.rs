//! # Schema::API::Params::Method_Fn

use oxc_ast::ast::FormalParameters;
use oxc_ast::ast::Function;
use oxc_ast::ast::TSTypeAnnotation;
use oxc_span::GetSpan;

use crate::Schema::Shape::API_Param::Struct as API_Param;
use crate::Schema::Shape::Method_Param::Struct as Method_Param;
use crate::Schema::API::Params::Rows::Fn as Rows;


/// Reads one method's formal parameter list into structured `Method_Param`
/// rows, including the trailing rest parameter.
pub fn Fn(Params:&FormalParameters<'_>, Text:&str) -> Vec<Method_Param> {
	Rows(Params, Text)
		.into_iter()
		.map(|(Name, Type, Optional, Rest)| {
			Method_Param { Name, Type, Optional, Rest }
		})
		.collect()
}
