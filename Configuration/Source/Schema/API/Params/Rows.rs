//! # Schema::API::Params::Rows


/// Reads one formal parameter list as `(name, type, optional, rest)` rows.
pub(crate) fn Fn(
	Params:&FormalParameters<'_>,

	Text:&str,
) -> Vec<(String, String, bool, bool)> {
	let mut Rows:Vec<(String, String, bool, bool)> = Vec::new();

	for Param in &Params.items {
		Rows.push((
			crate::Schema::API::Pattern_Name::Fn(&Param.pattern, Text),
			Type_Text(Param.type_annotation.as_deref(), Text),
			Param.optional,
			false,
		));
	}

	if let Some(Rest) = &Params.rest {
		Rows.push((
			crate::Schema::API::Pattern_Name::Fn(&Rest.rest.argument, Text),
			Type_Text(Rest.type_annotation.as_deref(), Text),
			// A rest parameter accepts zero or more arguments, so callers may
			// omit it.
			true,
			true,
		));
	}

	Rows
}

use oxc_ast::ast::FormalParameters;
use oxc_ast::ast::Function;
use oxc_ast::ast::TSTypeAnnotation;
use oxc_span::GetSpan;

use crate::Schema::Shape::API_Param::Struct as API_Param;
use crate::Schema::Shape::Method_Param::Struct as Method_Param;
use crate::Schema::API::Params::Type_Text::Fn as Type_Text;
