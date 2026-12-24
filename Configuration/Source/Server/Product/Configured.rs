//! # Server::Product::Configured: Configured


impl Struct {

	/// Apply the policy to every module under `Out`.
	pub fn Configured(&self, Out:&Path) -> Apply::Report::Struct {
		Apply::Configured::Fn(Out, &self.Policy())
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
use super::Struct;
