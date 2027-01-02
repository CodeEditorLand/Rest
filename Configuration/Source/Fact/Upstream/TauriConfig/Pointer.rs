//! # Fact::Upstream::TauriConfig::Pointer: the Mountain config this collector reads
//!
//! ## Contract
//!
//! - `Const: &str`: the Land-relative path `Element/Mountain/tauri.conf.json`,
//!   used as the file prefix of every row origin (`<file>#<Key>`).
//! - `MUST` name the real file: every row origin starts with it.
//!
//! ## Limits
//!
//! - Does not check that the file exists; `Fn` reads it and fails with `Err`
//!   when it is absent.

/// The Land-relative path of the Mountain config this collector reads.
pub const Const: &str =
	Common::Profile::Layout::Manifest::TauriConfiguration::Const;
