//! # Schema::API::Params: API function parameters
//!
//! ## Contract
//!
//! - `Fn(<Function>, <Text>) -> Vec<API_Param>`: returns the formal parameters
//!   in source order with their names, exact type text and `?` optionality,
//!   then any trailing rest parameter marked `Optional: true`.
//! - `Method_Fn(<FormalParameters>, <Text>) -> Vec<Method_Param>`: reads one
//!   method's formal parameter list into structured `Method_Param` rows,
//!   carrying the trailing rest flag as well as optionality.
//! - Both entry points share one OXC formal-parameter reader (`Rows`); the
//!   parameter list is read from the AST and each type text is sliced from its
//!   annotation span, never hand-tokenized.
//!
//! ## Limits
//!
//! - Pure extraction: no errors or refusals.
//! - A parameter without a type annotation yields an empty `Type` string.
//! - A rest parameter is always marked optional, regardless of its annotation.
//! - Destructured parameters keep their pattern text as `Name`.

use oxc_ast::ast::{FormalParameters, Function, TSTypeAnnotation};
use oxc_span::GetSpan;

use super::super::{API_Param, Method_Param};

/// Reads the parameters of one API function, including a rest parameter.
pub fn Fn(Function:&Function<'_>, Text:&str) -> Vec<API_Param> {
	Rows(&Function.params, Text)
		.into_iter()
		.map(|(Name, Type, Optional, _)| API_Param { Name, Type, Optional })
		.collect()
}

/// Reads one method's formal parameter list into structured `Method_Param`
/// rows, including the trailing rest parameter.
pub fn Method_Fn(Params:&FormalParameters<'_>, Text:&str) -> Vec<Method_Param> {
	Rows(Params, Text)
		.into_iter()
		.map(|(Name, Type, Optional, Rest)| {
			Method_Param { Name, Type, Optional, Rest }
		})
		.collect()
}

/// Reads one formal parameter list as `(name, type, optional, rest)` rows.
fn Rows(
	Params:&FormalParameters<'_>,

	Text:&str,
) -> Vec<(String, String, bool, bool)> {
	let mut Rows:Vec<(String, String, bool, bool)> = Vec::new();

	for Param in &Params.items {
		Rows.push((
			super::Pattern_Name::Fn(&Param.pattern, Text),
			Type_Text(Param.type_annotation.as_deref(), Text),
			Param.optional,
			false,
		));
	}

	if let Some(Rest) = &Params.rest {
		Rows.push((
			super::Pattern_Name::Fn(&Rest.rest.argument, Text),
			Type_Text(Rest.type_annotation.as_deref(), Text),
			// A rest parameter accepts zero or more arguments, so callers may
			// omit it.
			true,
			true,
		));
	}

	Rows
}

/// Reads one parameter type annotation as compact text.
fn Type_Text(Annotation:Option<&TSTypeAnnotation<'_>>, Text:&str) -> String {
	Annotation
		.map(|Each| super::super::Slice(Text, Each.type_annotation.span()))
		.unwrap_or_default()
}
