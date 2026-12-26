//! # Modules::Platforms: platform directory names a prebuilt package can ship

/// Platform directory names a prebuilt package can ship (`prebuilds/<name>`,
/// `bin/<name>`).
pub const Const:&[&str] = &[
	"darwin-arm64",

	"darwin-x64",

	"linux-arm",

	"linux-arm64",

	"linux-ia32",

	"linux-ppc64",

	"linux-riscv64",

	"linux-s390x",

	"linux-x64",

	"win32-arm64",

	"win32-ia32",

	"win32-x64",
];
