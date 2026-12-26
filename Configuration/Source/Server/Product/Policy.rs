//! # Server::Product::Policy: Policy

impl Struct {

	/// The whole-tree policy `Apply::Configured::Fn` takes.
	pub fn Policy(&self) -> Apply::Policy::Struct<'_> {
		Apply::Policy::Struct {
			Bundled:self.Bundled,

			Contracts:&self.Contracts,

			Disable:&self.Disabled,

			Configure:&self.Configure_Selections,

			Defines:&self.Defines,

			Drag:Some(&self.Drag),

			Sequential:&self.Sequential_Selections,

			Services:self.Applied_Services(),

			Skip:self.Disable,

			SkipUI:self.DisableUIFixes,

			..Apply::Policy::Struct::Empty()
		}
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
