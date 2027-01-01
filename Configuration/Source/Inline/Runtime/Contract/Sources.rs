//! # Inline::Runtime::Contract::Sources: the compiled helper sources
//!
//! ## Contract
//!
//! - `Const: [&str; 4]`: the helper sources, in the order of `Names`.
//!
//! ## Limits
//!
//! - Each is compiled from the typed `.ts` beside this module by the build
//!   script; the build writes them under `OUT_DIR/Inline/Runtime`.

/// The helper sources, in the order of `Names`.
///
/// Each is compiled from the typed `.ts` beside this module by the build
/// script, so what is carried here is JavaScript rather than source with
/// annotations. The build writes them under `OUT_DIR/Inline/Runtime`, which is
/// the module's own address.
pub(crate) const Const:[&str; 4] = [
	include_str!(concat!(env!("OUT_DIR"), "/Inline/Runtime/decorate.js")),

	include_str!(concat!(env!("OUT_DIR"), "/Inline/Runtime/decorateParam.js")),

	include_str!(concat!(
		env!("OUT_DIR"),

		"/Inline/Runtime/decorateMetadata.js"
	)),

	include_str!(concat!(env!("OUT_DIR"), "/Inline/Runtime/usingCtx.js")),
];
