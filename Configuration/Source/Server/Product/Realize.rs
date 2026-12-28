//! # Server::Product::Realize: Realize

impl Struct {

	/// Realise one module through the same policy the tree build applies.
	pub fn Realize(&self, Module:&str, Text:&str) -> Realize::Outcome::Enum {
		Realize::Fn::Fn(
			Module,

			Text,

			&Realize::Context::Struct {
				Contracts:&self.Contracts,

				MapExists:false,

				Bundled:self.Bundled,

				Disable:&self.Disabled,

				Configure:&self.Configure_Selections,

				Defines:&self.Defines,

				Sequential:&self.Sequential_Selections,

				Services:self.Applied_Services(),

				Skip:self.Disable,

				SkipUI:self.DisableUIFixes,

				Drag:Some(&self.Drag),
			},
		)
	}
}

use std::path::Path;

use crate::{
	Apply,
	Configure,
	Define,
	Disable,
	Realize,
	Rewrite,
	Sequential,
	Server::Product::Services::Const as Services,
	Substitute,
};

use super::Struct;
