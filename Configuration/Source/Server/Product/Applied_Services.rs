//! # Server::Product::Applied_Services: the service tokens the whole-tree `Apply` pass may materialise

impl ServerProduct {
	/// The service tokens the whole-tree `Apply` pass may materialise.
	///
	/// An explicit `Substitute` Freeze row is authoritative and lifts the
	/// default restriction to `telemetryService`.
	pub(crate) fn Applied_Services(&self) -> &'static [&'static str] {
		match self.Contracts.iter().any(|Each| {
			!Substitute::Contract::Registry::Realised::Fn()
				.iter()
				.any(|Known| Known.Identity == Each.Identity)
		}) {
			true => &[],

			false => Services,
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
use super::ServerProduct;
