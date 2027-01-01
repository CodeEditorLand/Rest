//! # Schema::API::Add: add one exported function
//!
//! ## Contract
//!
//! - `Fn(<Namespace>, <Function>, <Text>, <Out>)`: pushes one `API::SchemaAPI`
//!   with the function name, parameters from `Params::Fn`, and return type text
//!   sliced from `Text`; leaves `Returns` empty when there is no return
//!   annotation.
//! - Refuses an anonymous function declaration by skipping it (mechanism: `let
//!   ... else return`).
//!
//! ## Limits
//!
//! - Does not validate or normalize the name, parameters or return type.
//! - Appends to `Out` without sorting or deduplication.

/// Adds one exported function declaration as an `API` entry.
pub fn Fn(
	Namespace: &str,

	Function: &Function<'_>,

	Text: &str,

	Out: &mut Vec<SchemaAPI>,
) {
	let Some(Name) = &Function.id else {
		return;
	};

	let Params = crate::Schema::API::Params::Fn(Function, Text);

	Out.push(SchemaAPI {
		Namespace: Namespace.to_string(),

		Name: Name.name.to_string(),

		Params,

		Returns: Function
			.return_type
			.as_deref()
			.map(|Annotation| {
				crate::Schema::Collect::Slice::Fn(
					Text,
					Annotation.type_annotation.span(),
				)
			})
			.unwrap_or_default(),
	});
}

use Syntactic::TypeScript::Oxc::{Ast::ast::Function, GetSpan};

use crate::Schema::API::SchemaAPI;
