//! # Configuration::Request::Profile::Fn: resolve the options for one tree
//!
//! ## Contract
//!
//! - `Fn(Root, SourceMaps, Minify, StripComments) -> Struct`: reads the pinned
//!   tsconfig the tree carries (`Effective::Fn`), inherits its values
//!   (`Compiler::RequestCompilerRow::From`, or
//!   `Compiler::RequestCompilerRow::default()` when none is declared), and
//!   applies the explicit gates: `Config.SourceMap` to `SourceMaps`,
//!   `Config.Minify` to `Minify`, and `Config.Comments` off when
//!   `StripComments` is set.
//! - `MUST` apply `SourceMaps` after the inheritance (mechanism: assignment in
//!   `Fn`).
//!
//! ## Limits
//!
//! - `Root` is a string path; a tree with no readable `src/tsconfig.base.json`
//!   gets the standalone default and `Declared: None`.
//!
//! Because: one owner for the resolution means a second consumer cannot
//! resolve the options differently.

/// Resolve the options for the tree at `Root`; `SourceMaps`, `Minify` and
/// `StripComments` are the gates.
pub fn Fn(
	Root: &str,

	SourceMaps: bool,

	Minify: bool,

	StripComments: bool,

	Mangle: bool,
) -> RequestProfile {
	let Declared =
		Configuration::Request::Effective::Fn::Fn(std::path::Path::new(Root));

	let mut Config = match &Declared {
		Some(Each) => {
			Configuration::Request::Compiler::RequestCompilerRow::From(Each)
		},

		None => Configuration::Request::Compiler::RequestCompilerRow::default(),
	};

	Config.SourceMap = SourceMaps;

	Config.Minify = Minify;

	Config.Mangle = Mangle;

	if StripComments {
		Config.Comments = false;
	}

	RequestProfile { Config, Declared, Root: Root.to_string() }
}

use crate::Configuration;
use super::RequestProfile;
