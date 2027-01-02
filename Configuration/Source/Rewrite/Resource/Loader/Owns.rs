//! # Rewrite::Resource::Loader::Owns: whether the loader/boot/payload rewrite owns `Module`: the Electron workbench entry and the Sessions desktop entry, which both boot a

/// Whether the loader/boot/payload rewrite owns `Module`: the Electron
/// workbench entry and the Sessions desktop entry, which both boot a workbench
/// through the same loader shape.
pub(crate) fn Fn(Module: &str) -> bool {
	Module.ends_with(crate::Rewrite::Resource::Loader::Module::Const)
		|| Module.ends_with(crate::Rewrite::Resource::Loader::Sessions::Const)
}
