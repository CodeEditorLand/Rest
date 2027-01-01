//! # Expose::Patch::Anchors: finds the three anchors in one module

/// Finds the three anchors in one module.
pub(super) struct PatchAnchors {
	/// Whether the module is `desktop.main.js`.
	pub(super) Desktop: bool,

	/// Whether the module is `web.factory.js`.
	pub(super) Factory: bool,

	/// End of the import the injected import follows.
	pub(super) Import: Option<usize>,

	/// End of `const instantiationService = workbench.startup();`
	pub(super) Startup: Option<usize>,

	/// End of `workbenchPromise.complete(workbench);`
	pub(super) Ready: Option<usize>,
}

pub mod ImplVisit;
