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

#[path = "Params/Method_Fn.rs"]
pub mod Method_Fn;

#[path = "Params/Rows.rs"]
pub mod Rows;

#[path = "Params/Type_Text.rs"]
pub mod Type_Text;


/// Reads the parameters of one API function, including a rest parameter.
pub fn Fn(Function:&Function<'_>, Text:&str) -> Vec<API_Param> {
	Rows(&Function.params, Text)
		.into_iter()
		.map(|(Name, Type, Optional, _)| API_Param { Name, Type, Optional })
		.collect()
}

use oxc_ast::ast::FormalParameters;
use oxc_ast::ast::Function;
use oxc_ast::ast::TSTypeAnnotation;
use oxc_span::GetSpan;

use crate::Schema::Shape::API_Param::Struct as API_Param;
use crate::Schema::Shape::Method_Param::Struct as Method_Param;
use crate::Schema::API::Params::Rows::Fn as Rows;
