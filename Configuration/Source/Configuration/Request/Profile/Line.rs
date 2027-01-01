//! # Configuration::Request::Profile::Line: render the profile receipt line
//!
//! ## Contract
//!
//! - `Fn(&Struct) -> String`: renders the `profile` receipt line - target and
//!   module with their origin, module format, and sourceMap and comments beside
//!   the declared value (or `undeclared`).
//! - `MUST NOT` dress a default as a declaration: an undeclared setting prints
//!   `undeclared` (mechanism: `match` on `Option`).
//!
//! ## Limits
//!
//! - It renders text; it does not validate the settings.

/// Render the `profile` receipt line: each setting with its origin.
pub fn Fn(Profile:&RequestProfile) -> String {

	match &Profile.Declared {
		Some(Each) => {
			let Target = Configuration::Request::Effective::Resolve::Fn(
				Each.Target.clone(),

				Some(Profile.Config.Target.clone()),

				&Profile.Config.Target,
			);

			let Module = Configuration::Request::Effective::Resolve::Fn(
				Each.Module.clone(),

				Some(Profile.Config.Module.clone()),

				&Profile.Config.Module,
			);

			format!(
				"profile\ttarget={} ({:?})\tmodule={} \
				 ({:?})\tmoduleFormat={}\tsourceMap={} (declared \
				 {})\tcomments={} (declared removeComments {})",
				Target.Value,

				Target.Origin,

				Module.Value,

				Module.Origin,

				Profile.Config.ModuleFormat.As_str(),

				Profile.Config.SourceMap,

				match Each.SourceMap {
					Some(Value) => Value.to_string(),

					None => String::from("undeclared"),
				},

				Profile.Config.Comments,

				match Each.RemoveComments {
					Some(Value) => Value.to_string(),

					None => String::from("undeclared"),
				},
			)
		},

		None => format!("profile\tno pinned tsconfig at {}", Profile.Root),
	}
}

use crate::Configuration;

use super::RequestProfile;
