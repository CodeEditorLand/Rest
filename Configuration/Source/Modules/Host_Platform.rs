//! # Modules::Host_Platform: the host platform directory name

/// The host platform directory name (`darwin-arm64`, `linux-x64`, ...).
pub(super) fn Fn() -> String {

	let OS = match std::env::consts::OS {
		"macos" => "darwin",

		"windows" => "win32",

		Other => Other,
	};

	let Arch = match std::env::consts::ARCH {
		"aarch64" => "arm64",

		"x86_64" => "x64",

		"x86" => "ia32",

		Other => Other,
	};

	format!("{OS}-{Arch}")
}
