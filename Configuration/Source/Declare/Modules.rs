//! # Declare::Modules: the pinned modules whose declarations are emitted

/// The pinned modules whose declarations consumers resolve beside the compiled
/// modules (each entry is repo-relative under `vs/`).
pub(super) const Const:&[&str] = &[
	"base/common/uri.ts",

	"base/common/buffer.ts",

	"base/parts/ipc/common/ipc.net.ts",

	"base/parts/ipc/common/ipc.ts",
];
