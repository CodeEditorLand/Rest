//! # Modules::Host_Platform: the host platform names used by placement
//!
//! ## Contract
//!
//! - `OS() -> &'static str`: the host OS in `process.platform` spelling
//!   (`win32`, `darwin`, `linux`, ...).
//! - `Architecture() -> &'static str`: the host CPU architecture in
//!   `process.arch` spelling (`x64`, `arm64`, `ia32`, ...).
//! - `Libc() -> &'static str`: the C library an optional native package would
//!   link against (`musl` or `glibc`).
//! - `Fn() -> String`: the host platform directory name (`darwin-arm64`,
//!   `win32-x64`, ...).
//!
//! ## Limits
//!
//! - The values are compile-time target facts, not a runtime probe.

/// The host OS in `process.platform` spelling.
pub(crate) fn OS() -> &'static str {

	match std::env::consts::OS {
		"macos" => "darwin",

		"windows" => "win32",

		Other => Other,
	}
}

/// The host CPU architecture in `process.arch` spelling.
pub(crate) fn Architecture() -> &'static str {

	match std::env::consts::ARCH {
		"aarch64" => "arm64",

		"x86_64" => "x64",

		"x86" => "ia32",

		Other => Other,
	}
}

/// The C library an optional native package would link against.
pub(crate) fn Libc() -> &'static str {

	if cfg!(target_env = "musl") { "musl" } else { "glibc" }
}

/// The host platform directory name (`darwin-arm64`, `linux-x64`, ...).
pub(crate) fn Fn() -> String {
	format!("{}-{}", OS(), Architecture())
}
