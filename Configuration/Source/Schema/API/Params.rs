//! # Schema::Schema::API::Params: API function parameters
//!
//! ## Contract
//!
//! - `Fn(<Function>, <Text>) -> Vec<API_Param>`: returns the formal parameters
//!   in source order with their names, exact type text and `?` optionality,
//!   then any trailing rest parameter marked `Optional: true`.
//!
//! ## Limits
//!
//! - Pure extraction: no errors or refusals.
//! - A parameter without a type annotation yields an empty `Type` string.
//! - A rest parameter is always marked optional, regardless of its annotation.

use oxc_ast::ast::Function;
use oxc_span::GetSpan;

use super::super::API_Param;

/// Reads the parameters of one API function, including a rest parameter.
pub fn Fn(Function:&Function<'_>, Text:&str) -> Vec<API_Param> {
	let mut Params:Vec<API_Param> = Vec::new();

	for Param in &Function.params.items {
		Params.push(API_Param {
			Name:super::Pattern_Name::Fn(&Param.pattern, Text),

			Type:Param
				.type_annotation
				.as_deref()
				.map(|Annotation| {
					super::super::Slice(Text, Annotation.type_annotation.span())
				})
				.unwrap_or_default(),

			Optional:Param.optional,
		});
	}

	if let Some(Rest) = &Function.params.rest {
		Params.push(API_Param {
			Name:super::Pattern_Name::Fn(&Rest.rest.argument, Text),

			Type:Rest
				.type_annotation
				.as_deref()
				.map(|Annotation| {
					super::super::Slice(Text, Annotation.type_annotation.span())
				})
				.unwrap_or_default(),

			// A rest parameter accepts zero or more arguments, so callers may
			// omit it.
			Optional:true,
		});
	}

	Params
}
