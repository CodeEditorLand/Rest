//! # Bundle::Builder::Emit::Fallback: build through Rolldown
//!
//! ## Contract
//!
//! - `Fallback(&mut self) -> anyhow::Result<Outcome::BundleOutcomeRow>`: builds through
//!   the explicitly selected `Bundle::Rolldown` wrapper.
//!
//! ## Limits
//!
//! - A Rolldown failure is returned as an error.

impl BundleBuilder {

	/// Build through the explicitly selected Rolldown fallback.
	pub(in crate::Bundle::Builder) fn Fallback(
		&mut self,
	) -> anyhow::Result<Outcome::BundleOutcomeRow> {
		Rolldown::BundleRolldown::Fn().Build(&self.Config)
	}
}

use crate::Bundle::{Outcome, Rolldown};

use super::super::BundleBuilder;
