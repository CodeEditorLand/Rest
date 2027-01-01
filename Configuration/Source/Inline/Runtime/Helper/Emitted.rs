//! # Inline::Runtime::Helper::Emitted: the module name OXC emits
//!
//! ## Contract
//!
//! - `Fn(<Name>) -> String`: the module name OXC emits per helper,
//!   `@oxc-project/runtime/helpers/<Name>`.
//!
//! ## Limits
//!
//! - It builds a string; it does not check that the module exists.

/// The module name OXC emits, per helper.
pub(crate) fn Fn(Name: &str) -> String {
	let mut Out = Hosted::Text::Builder::TextBuilderRow::New();

	Out.Text("@oxc-project/runtime/helpers/").Text(Name);

	Out.Finish()
}
