//! # Test::Build::Extension::Policy::Fingerprint: content digest of the extension test compile policy
//!
//! ## Contract
//!
//! - `Fn(&Configuration::Request::Compiler::RequestCompilerRow) -> String`: `Hosted::Digest::Bytes::Fn` over `Policy_Version` and the test compile config fingerprint.
//!
//! ## Limits
//!
//! - Pure digest; no I/O.

/// Content digest of the extension test compile policy.
pub fn Fn(
	Config: &Configuration::Request::Compiler::RequestCompilerRow,
) -> String {
	let Extension_Config = crate::Test::Build::Config::Fn(Config);

	let Base = crate::Test::Build::Config::Fingerprint(&Extension_Config);

	Hosted::Digest::Bytes::Fn(format!("{Policy_Version}\n{Base}\n").as_bytes())
}

use crate::Configuration;

use super::Version::Const as Policy_Version;
