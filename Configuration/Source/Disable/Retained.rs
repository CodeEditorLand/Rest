//! # Disable::Retained: whether a disable selection is withheld because its module still registers services with outside consumers
//!
//! ## Contract
//!
//! - `Fn(&Selection::Struct) -> bool`: true when blanking the selected module
//!   would remove service registrations that retained contributions inject.
//! - `MUST` be the one predicate `Server::Product::Resolve` filters both the
//!   declared witness and store `Disable` rows through.
//! - `MUST` read the same `Configuration/DisablePolicy.json` as
//!   `Disable::Witness::Fn`, so the witness selections and the retained rule
//!   cannot drift apart.
//!
//! ## Limits
//!
//! - The rule is the `DisabledImpact` finding, not a general reachability
//!   analysis: only the issue contribution modules are withheld today. The
//!   authored suffixes live in `DisablePolicy.json` `Retained`; deriving that
//!   list directly from Maintain's `DisabledImpact` is deferred because Rest
//!   cannot depend on Maintain.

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
pub fn Fn(Selection:&Selection) -> bool {
	let Module = Hosted::Path::Slash::Fn(&Selection.Module);

	let Module = Module.trim_start_matches('/');

	// Policy suffixes are authored with a leading slash while the witness and
	// store modules are `workbench/...` paths without one; compare on the
	// normalised suffix and require a segment boundary so a longer module name
	// ending in the same text is not withheld by accident.
	Policy().iter().any(|Each| {
		let Suffix = Each.trim_start_matches('/');

		Module == Suffix || Module.ends_with(&format!("/{Suffix}"))
	})
}

/// The retained module suffixes from the one disable policy file.
fn Policy() -> &'static [String] {
	static CACHED:OnceLock<Vec<String>> = OnceLock::new();

	CACHED.get_or_init(|| {
		{
			let Eliminated:serde_json::Value =
				serde_json::from_str(include_str!("../../DisablePolicy.json"))
					.expect("Configuration/DisablePolicy.json is valid JSON");

			Eliminated
		}
		.get("Retained")
		.and_then(serde_json::Value::as_array)
		.map(|Rows| {
			Rows.iter()
				.filter_map(|Row| Row.as_str().map(str::to_string))
				.collect()
		})
		.unwrap_or_default()
	})
}

use std::sync::OnceLock;

use super::Selection::Struct as Selection;
