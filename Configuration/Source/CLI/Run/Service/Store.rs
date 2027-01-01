//! # CLI::Run::Service::Store: where the store is, read the one way
//!
//! ## Contract
//!
//! - `Path() -> String`: returns `LAND_STORE` when set, otherwise `../../`
//!   joined with `Common::Profile::Layout::Build::StoreFile::Const`
//!   (`../../Target/Knowledge.redb` relative to `Element/Rest`).
//! - `MUST` use one default for every verb (mechanism: single function).
//! - Refuses a second default: the fallback is stated once.
//!
//! ## Limits
//!
//! - An empty `LAND_STORE` is returned as the path; the path is not validated.

/// The store path the verbs open.
pub fn Path() -> String {

	Hosted::Environment::Read::String("LAND_STORE").unwrap_or_else(|| {
		format!("../../{}", Common::Profile::Layout::Build::StoreFile::Const)
	})
}
