//! # Fact::Surface::VSCodeAPI::Declared_Signature: build one declared signature
//!
//! ## Contract
//!
//! - `Fn(<API>) -> String`: builds the declared signature `name(params):
//!   returns` from one API entry; omits `: returns` when the return type is
//!   empty.
//!
//! ## Limits
//!
//! - The parameter text is `name? : type` joined with `, `.

/// Build the declared signature `name(params): returns` from one API entry.
pub(super) fn Fn(API:&crate::Schema::API::SchemaAPI) -> String {

	let Params = API
		.Params
		.iter()
		.map(|Param| {
			format!(
				"{}{}: {}",

				Param.Name,

				if Param.Optional { "?" } else { "" },

				Param.Type
			)
		})
		.collect::<Vec<_>>()
		.join(", ");

	if API.Returns.is_empty() {
		format!("{}({Params})", API.Name)
	} else {
		format!("{}({Params}): {}", API.Name, API.Returns)
	}
}
