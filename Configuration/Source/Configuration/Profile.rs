//! # Configuration::Profile: the compiler options one tree is compiled under
//!
//! ## Contract
//!
//! - `Fn(Root, SourceMaps, Minify, StripComments) -> Struct`: reads the pinned
//!   tsconfig the tree carries (`Effective::Fn`), inherits its values
//!   (`Compiler::Struct::From`, or `Compiler::Struct::default()` when none is
//!   declared), and applies the explicit gates: `Config.SourceMap` to
//!   `SourceMaps`, `Config.Minify` to `Minify`, and `Config.Comments` off when
//!   `StripComments` is set.
//! - `Line(&Struct) -> String`: renders the `profile` receipt line - target and
//!   module with their origin, module format, and sourceMap and comments beside
//!   the declared value (or `undeclared`).
//! - `MUST` apply `SourceMaps` after the inheritance (mechanism: assignment in
//!   `Fn`).
//! - `MUST NOT` dress a default as a declaration: an undeclared setting prints
//!   `undeclared` (mechanism: `match` on `Option`).
//!
//! ## Limits
//!
//! - `Root` is a string path; a tree with no readable `src/tsconfig.base.json`
//!   gets the standalone default and `Declared: None`.
//! - `Line` renders text; it does not validate the settings.
//!
//! Because: one owner for the resolution means a second consumer cannot
//! resolve the options differently.

use crate::Configuration;

/// The compiler options for one tree, with the declaration they came from.
pub struct Struct {
	/// The tree the profile was resolved for.
	pub Root:String,

	/// The options in force.
	pub Config:Configuration::Compiler::Struct,

	/// The pinned declaration the tree carries, when it has one.
	pub Declared:Option<Configuration::Effective::Declared>,
}

/// Resolve the options for the tree at `Root`; `SourceMaps`, `Minify` and
/// `StripComments` are the gates.
pub fn Fn(
	Root:&str,

	SourceMaps:bool,

	Minify:bool,

	StripComments:bool,

	Mangle:bool,
) -> Struct {
	let Declared = Configuration::Effective::Fn(std::path::Path::new(Root));

	let mut Config = match &Declared {
		Some(Each) => Configuration::Compiler::Struct::From(Each),

		None => Configuration::Compiler::Struct::default(),
	};

	Config.SourceMap = SourceMaps;

	Config.Minify = Minify;

	Config.Mangle = Mangle;

	if StripComments {
		Config.Comments = false;
	}

	Struct { Config, Declared, Root:Root.to_string() }
}

/// Render the `profile` receipt line: each setting with its origin.
pub fn Line(Profile:&Struct) -> String {
	match &Profile.Declared {
		Some(Each) => {
			let Target = Configuration::Effective::Resolve(
				Each.Target.clone(),
				Some(Profile.Config.Target.clone()),
				&Profile.Config.Target,
			);

			let Module = Configuration::Effective::Resolve(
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
