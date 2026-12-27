//! # Schema::API::Params::Method_Fn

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

use Syntactic::TypeScript::Oxc::Ast::ast::{FormalParameters, Function, TSTypeAnnotation};
use Syntactic::TypeScript::Oxc::GetSpan;

use crate::Schema::{
	API::Params::Rows::Fn as Rows,
	Shape::{
		API_Param::Struct as API_Param,
		Method_Param::Struct as Method_Param,
	},
};
