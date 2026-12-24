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

				Bundled:false,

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

use crate::Apply;
use crate::Configure;
use crate::Define;
use crate::Disable;
use crate::Realize;
use crate::Rewrite;
use crate::Sequential;
use crate::Substitute;
use crate::Server::Product::Services::Const as Services;
use super::Struct;
