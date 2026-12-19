//! # Configuration::Profile: the compiler options one tree is compiled under
//!
//! ## What this is
//!
//! Resolves `Compiler::Struct` for a tree: reads the pinned tsconfig the tree
//! carries (`Effective::Fn`), inherits its values (`Compiler::Struct::From`,
//! or the standalone default when the tree declares none), and applies the
//! `SourceMaps` gate as the one explicit override. `Line` renders the receipt
//! line for the declared settings: target and module with their origin
//! (`Declared`/`Override`), sourceMap and comments beside the value the
//! declaration named.
//!
//! ## Why it exists
//!
//! `Server` and `Land` compiled two trees and carried the same resolution
//! block twice - the same `Effective::Fn` call, the same match over
//! `Declared`, the same origin rendering. One owner means a second consumer
//! cannot resolve the options differently, and no stage re-derives a value the
//! profile already answered.
//!
//! ## What it refuses
//!
//! - A second default: the fallback is `Compiler::Struct::default()`, stated
//!   once there.
//! - A hidden override: the gate is applied here, after the inheritance, and
//!   `Line` prints the declared value beside the one in force.
//! - A guessed origin: an undeclared setting prints `undeclared`, never a
//!   default dressed as a declaration.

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

/// Resolve the options for the tree at `Root`; `SourceMaps` is the gate.
pub fn Fn(Root:&str, SourceMaps:bool) -> Struct {
	let Declared = Configuration::Effective::Fn(std::path::Path::new(Root));

	let mut Config = match &Declared {
		Some(Each) => Configuration::Compiler::Struct::From(Each),

		None => Configuration::Compiler::Struct::default(),
	};

	Config.SourceMap = SourceMaps;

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
