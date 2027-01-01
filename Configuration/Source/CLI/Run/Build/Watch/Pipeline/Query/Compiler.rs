//! # CLI::Run::Build::Watch::Pipeline::Query::Compiler: the tree's compiler
//!
//! ## Contract
//!
//! - `Compiler(&self) -> Compiler::Struct`: the compiler the tree is built
//!   with, using the same profile as `Server::Run::Fn::Fn`.
//!
//! ## Limits
//!
//! - The profile reads its tsconfig from the pinned Editor root.

impl Runner {

	/// The compiler the tree is built with (same profile as
	/// `Server::Run::Fn::Fn`).
	pub(crate) fn Compiler(&self) -> Compiler::RestCompiler {
		let Dependency = self.Dependency();

		let Profile = Configuration::Request::Profile::Fn::Fn(
			&Dependency.to_string_lossy(),

			Flag!("SourceMaps"),

			Flag!("Minify"),

			Flag!("StripComments"),

			Flag!("Mangle"),
		);

		Compiler::RestCompiler::Fn(Profile.Config)
	}
}

use crate::{Compiler, Configuration};

use super::super::Runner;
