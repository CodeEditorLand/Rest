//! # Server::Product::Applied_Services: Applied_Services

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


impl Struct {
	/// The service tokens the whole-tree `Apply` pass may materialise.
	///
	/// An explicit `Substitute` Freeze row is authoritative and lifts the
	/// default restriction to `telemetryService`.
	pub(crate) fn Applied_Services(&self) -> &'static [&'static str] {
		let Explicit = self.Contracts.iter().any(|Each| {
			!Substitute::Contract::Registry::Realised::Fn()
				.iter()
				.any(|Known| Known.Identity == Each.Identity)
		});

		match Explicit {
			true => &[],

			false => Services,
		}
	}
}
