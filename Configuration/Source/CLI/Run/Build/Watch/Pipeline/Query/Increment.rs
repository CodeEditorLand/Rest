//! # CLI::Run::Build::Watch::Pipeline::Query::Increment: the raw build identity
//!
//! ## Contract
//!
//! - `Increment(&self) -> Option<String>`: the digest of the Rest tree's
//!   compiled modules, so every rebuilt script set gets a new service worker
//!   cache name; `None` leaves the provider's fallback in charge.
//!
//! ## Limits
//!
//! - An unreadable or empty digest yields `None`.

impl Runner {

	/// The raw build identity the turbo packages receive as `Increment`: the
	/// digest of the Rest tree's compiled modules, so every rebuilt script set
	/// gets a new service worker cache name. The canonical `__INCREMENT__`
	/// shape is resolved by `Common::Build::Increment`; `None` leaves the
	/// provider's fallback in charge.
	pub(crate) fn Increment(&self) -> Option<String> {
		Store::Runtime::Publish::Digest::Fn(&self.Out())
			.ok()
			.filter(|Digest| !Digest.is_empty())
	}
}

use super::super::Runner;
