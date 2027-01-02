//! # CLI::Run::Build::Watch::Pipeline::Owner::Owned_Modules: the rewrite-owned modules
//!
//! ## Contract
//!
//! - `Fn() -> Vec<String>`: the tree-relative modules the rewrite families own
//!   - both workbench entries, the program-set modules, the icon,
//!   output-folder, terminal, webview element and worker caller modules, sorted
//!   and deduplicated.
//!
//! ## Limits
//!
//! - One list so a live program change recompiles every module a family could
//!   have rewritten from a clean base.

/// The tree-relative modules the rewrite families own: both workbench entries,
/// the program-set modules (`Rewrite::Shapes::Program::Apply::Owned_Modules`),
/// the icon, output-folder, terminal, webview element and worker caller
/// modules. One list so a live program change recompiles every module a family
/// could have rewritten from a clean base.
pub(crate) fn Fn() -> Vec<String> {
	let mut Out: Vec<String> = vec![
		String::from(Common::Bundle::Workbench::Entries::Electron::Const),
		String::from(Common::Bundle::Workbench::Entries::Browser::Const),
	];

	Out.extend(crate::Rewrite::Shapes::Program::Apply::Owned_Modules::Fn());

	Out.extend(crate::Policy::Schema::Rewrite::OwnedModule::Of::Fn("Icon"));

	Out.push(String::from(
		crate::Rewrite::Resource::OutputFolder::Owned::Const,
	));

	Out.push(String::from(
		"vs/editor/browser/controller/editContext/textArea/textAreaEditContextInput.js",
	));

	Out.push(String::from(crate::Rewrite::Shapes::Terminal::Owned::Const));

	Out.push(String::from(
		crate::Rewrite::Shapes::Webview::Contract::Element_Suffix::Const,
	));

	Out.extend(crate::Policy::Schema::Rewrite::OwnedModule::Of::Fn("Worker"));

	Out.sort();

	Out.dedup();

	Out
}
