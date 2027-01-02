//! # Server::Dependency::Sides: the sides a compiled module belongs to, from its path in the tree

use bbtree::unsync::BBTreeMap;
use bbtree::unsync::BBTreeSet;

use crate::Server::File;
use crate::Layout;


/// The sides a compiled module belongs to, from its path in the tree.
///
/// VS Code's layout names the runtime a module targets: `node`/`electron-main`
/// are node-side, `browser` is the web workbench, `electron-browser` is the
/// desktop workbench, `worker` is a worker entry; `common`/`base` modules are
/// shared by every side.
pub(crate) fn Fn(File:&std::path::Path) -> &'static [&'static str] {
	// Normalise the separator: the tree is walked with the host's path
	// separator, and the side rules are written with `/`.
	let Text = Spatial::Path::Slash::Fn(&File.to_string_lossy());

	if Text.contains("/node/") || Text.contains("/electron-main/") {
		return &["Node"];
	}

	if Text.contains("/electron-browser/") {
		return &["Desktop"];
	}

	if Text.contains("/browser/") {
		return &["Webview"];
	}

	if Text.contains("/worker/") {
		return &["Worker"];
	}

	&["Shared"]
}
