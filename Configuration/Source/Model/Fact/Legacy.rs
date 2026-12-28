//! # Model::Fact::Legacy: whether the legacy store path is enabled
//!
//! ## Contract
//!
//! - `Fn() -> bool`: whether the legacy store path is explicitly enabled
//!   (`LAND_STORE_LEGACY=1`).
//! - R17: by default the build reads and writes the generated trees only; the
//!   store stays read-only/legacy unless this is set.
//!
//! ## Limits
//!
//! - Only the exact value `1` enables the legacy path.

/// Whether the legacy store path is explicitly enabled (`LAND_STORE_LEGACY=1`).
/// R17: by default the build reads and writes the generated trees only; the
/// store stays read-only/legacy unless this is set.
pub fn Fn() -> bool {

	Hosted::Environment::Read::String("LAND_STORE_LEGACY")
		.is_some_and(|Value| Value == "1")
}
