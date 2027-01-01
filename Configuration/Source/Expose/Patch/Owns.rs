//! # Expose::Patch::Owns: whether the path is one of the three workbench-creating modules

/// Whether `Path` is one of the three modules that create a workbench.
pub fn Fn(Path:&str) -> bool {

	let Normalised = Hosted::Path::Slash::Fn(Path);

	Normalised.ends_with("vs/workbench/browser/web.main.js")

		|| Normalised.ends_with("vs/workbench/browser/web.factory.js")

		|| Normalised.ends_with("vs/workbench/electron-browser/desktop.main.js")
}
