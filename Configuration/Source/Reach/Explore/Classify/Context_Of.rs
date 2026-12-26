//! # Reach::Explore::Classify::Context_Of: the context a source file belongs to

/// The context a source file belongs to, by its first matching path
/// segment; `browser/common` when none matches.
pub fn Fn(Rel:&str) -> &'static str {

	for Seg in Rel.split('/') {
		match Seg {
			"node" => return "node",

			"electron-main" => return "electron-main",

			"electron-utility" => return "electron-utility",

			"electron-browser" => return "electron-browser",

			"worker" => return "worker",

			_ => {},
		}
	}

	"browser/common"
}
