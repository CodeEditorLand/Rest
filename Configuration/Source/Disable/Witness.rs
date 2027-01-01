//! # Disable::Witness: the authored disable selections, read from the one typed policy owner

/// The authored disable selections, read from
/// `Common::Disable::Policy::Witness`.
///
/// The typed policy module is the one place the product-capability selections
/// live: `Retained::Fn` reads the same policy, and `Maintain::ServiceGraph::
/// DisableWitnessModules` derives its `vs/...ts` module list from this
/// function, so the service graph, the DCE plan's `MissingWitnessModules` and
/// `DisabledImpact` all follow the same data.
///
/// Each row names a capability the product does not provide and the module
/// that implements it. Update delivery and settings sync are no longer
/// selected: the upstream `update.contribution` runs over the installed
/// `CELUpdateService` substitute and Mountain's `update:*` handlers, and the
/// upstream `userDataSync.contribution` runs over the user-data-sync handlers.
/// Both issue contribution modules stay selected as a differential witness
/// while `Retained::Fn` withholds them from blanking (the retained set is the
/// `DisabledImpact` rule: a module whose services still have consumers outside
/// the disabled set must not be blanked). Process Explorer stays selected: it
/// needs Electron's `INativeHostService`/`IProcessService` process-explorer
/// surface, which the Tauri host does not provide.
pub fn Fn() -> Vec<Selection> {
	let mut Out: Vec<Selection> = Vec::new();

	for Row in Policy::Witness {
		if Row.Module.is_empty() {
			continue;
		}

		let Subject = match Row.Subject {
			Policy::WitnessSubject::Capability(Name) => {
				Subject::Capability(Name.to_string())
			},

			Policy::WitnessSubject::Contribution(Name) => {
				Subject::Contribution(Name.to_string())
			},
		};

		Out.push(Selection { Subject, Module: Row.Module.to_string() });
	}

	Out
}

use Common::Disable::Policy;

use super::{
	Selection::DisableSelectionRow as Selection,
	Subject::DisableSubjectEnum as Subject,
};
