//! # Disable::Retained: whether a disable selection is withheld because its module still registers services with outside consumers
//!
//! ## Contract
//!
//! - `Fn(&Selection::DisableSelectionRow) -> bool`: true when blanking the
//!   selected module would remove service registrations that retained
//!   contributions inject.
//! - `MUST` be the one predicate `Server::Product::Resolve` filters both the
//!   declared witness and store `Disable` rows through.
//! - `MUST` read the same `Common::Disable::Policy` as `Disable::Witness::Fn`,
//!   so the witness selections and the retained rule cannot drift apart.
//!
//! ## Limits
//!
//! - The rule is the `DisabledImpact` finding, not a general reachability
//!   analysis: only the issue contribution modules are withheld today. The
//!   authored suffixes live in `Common::Disable::Policy::Retained`; deriving
//!   that list directly from Maintain's `DisabledImpact` is deferred because
//!   Rest cannot depend on Maintain.

/// Whether a whole-module disable would remove workbench service registrations
/// that retained contributions inject.
///
/// The issue contribution modules register `IWorkbenchIssueService`,
/// `IIssueFormService`, `IRecordingService` and `IGitHubUploadService`. The
/// extension install failure prompt and extension issue actions inject
/// `IWorkbenchIssueService` unconditionally, so blanking these modules leaves
/// the service identifier unresolved. The issue reporter UI is already gated
/// by `product.json` omitting `reportIssueUrl`, so the modules stay compiled
/// and only the service registrations (and upstream-gated contributions) run.
///
/// `Maintain::ServiceGraph::DisabledImpact` derives exactly these registrants
/// from the static service graph; `KnowledgeDCEServicesCheck` asserts every
/// impact registrant that is a witness selection is withheld by this
/// predicate, so a new witness entry cannot silently orphan a service.
pub fn Fn(Selection: &Selection) -> bool {
	let Module = Spatial::Path::Slash::Fn(&Selection.Module);

	let Module = Module.trim_start_matches('/');

	// Policy suffixes are authored with a leading slash while the witness and
	// store modules are `workbench/...` paths without one; compare on the
	// normalised suffix and require a segment boundary so a longer module name
	// ending in the same text is not withheld by accident.
	Policy::Retained.iter().any(|Each| {
		let Suffix = Each.trim_start_matches('/');

		Module == Suffix || Module.ends_with(&format!("/{Suffix}"))
	})
}

use Common::Disable::Policy;

use super::Selection::DisableSelectionRow as Selection;
