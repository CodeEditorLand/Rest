//! # Server::Polyfill: the shell polyfill bundles, derived at tree-build time
//!
//! ## Contract
//!
//! - `Names`: the four shell polyfill entries (`Telemetry`, `FileProtocol`,
//!   `IPCRenderer`, `Process`).
//! - `Dir(Target:&Path) -> PathBuf`: `<Target>/rewrite` - the payload directory
//!   the tree carries (`Polyfill/<Name>.js`), read through `RestPayloadDir`.
//! - `Fn(Target:&Path) -> Result<usize, String>`: bundles each
//!   `Configuration/Source/Rewrite/Polyfill/<Name>.ts` (resolved from the Rest
//!   root derived from `Target`: `<Target>/../../..`) with the Wind alias
//!   (`<Rest>/../Wind`) into `<Target>/rewrite/Polyfill/<Name>.js`; returns the
//!   number bundled. The Rest binary no longer embeds these bundles, so `cargo
//!   build -p Rest` does not depend on `Wind/Target`.
//! - Refuses a missing Wind root or a failed Rolldown bundle as `Err`.
//!
//! ## Limits
//!
//! - Does not compile `Rewrite/Program` payloads; those stay embedded
//!   (`Configuration/Build.rs::Program`).
//! - Needs `Wind/Target/IPC` built: the turbo chain orders Wind before the tree
//!   build.

use std::path::{Path, PathBuf};

/// The four shell polyfill entries, by file stem.
pub const Names:[&str; 4] =
	["Telemetry", "FileProtocol", "IPCRenderer", "Process"];

/// The payload directory the tree carries: `<Target>/rewrite`.
pub fn Dir(Target:&Path) -> PathBuf { Target.join("rewrite") }

/// Bundle every shell polyfill into `<Target>/rewrite/Polyfill`.
///
/// # Errors
///
/// Returns a message when the Rest root or Wind cannot be resolved or Rolldown
/// fails for an entry.
pub fn Fn(Target:&Path) -> Result<usize, String> {
	// `Target` is `../Rest/Target/Microsoft/VSCode[.staging]` relative to an
	// `Element/<X>` working directory, so three levels up is the Rest root and
	// one more is the Element directory. Rolldown resolves its entries against
	// the Land root (`Bundler::Build` sets `Cwd` to it), so every path is made
	// absolute here before the bundle request.
	let Target = std::path::absolute(Target).map_err(|Each| {
		format!("polyfill target {}: {Each}", Target.display())
	})?;

	let Rest = Target.join("../../..");

	let Wind = Rest.join("../Wind");

	let Source = Rest.join("Configuration/Source/Rewrite/Polyfill");

	let Out = Dir(&Target).join("Polyfill");

	let Land = Rest.join("../..");

	let mut Count = 0;

	for Name in Names {
		crate::Bundler::Build(
			&Land,
			&Source.join(format!("{Name}.ts")),
			&Out.join(format!("{Name}.js")),
			true,
			Some(&Wind),
		)?;

		Count += 1;
	}

	Ok(Count)
}
