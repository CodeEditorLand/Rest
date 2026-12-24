//! # Server::Product::Fn


/// Resolve the policy for `Out` under the caller's gates.
pub fn Fn(Out:&Path, Disable:bool, DisableUIFixes:bool) -> Struct {
	let Variant = crate::Define::Variant::Fn();

	let Store = crate::CLI::Run::Service::Store::Path();

	let Store = Path::new(&Store);

	let Resolved = Resolve(Store, Variant.as_deref());

	Struct {
		Defines:match crate::Define::Rules::Fn(Store, Variant.as_deref()) {
			Ok(Each) => Each,

			Err(Cause) => {
				println!("refused\tfreeze rules: {Cause}");

				Vec::new()
			},
		},

		Drag:crate::Rewrite::Shapes::Drag::Extract::Fn(Out),

		Disable,

		DisableUIFixes,

		Contracts:Resolved.Contracts,

		Disabled:Resolved.Disabled,

		Configure_Selections:Resolved.Configure,

		Sequential_Selections:Resolved.Sequential,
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
use crate::Server::Product::Resolved::Struct as Resolved;
use crate::Server::Product::Resolve::Fn as Resolve;
use crate::Server::Product::Struct as Struct;
