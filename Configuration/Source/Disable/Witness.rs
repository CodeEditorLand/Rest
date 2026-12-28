//! # Disable::Witness: the authored disable selections, read from the one policy file

/// The authored disable selections, read from
/// `Configuration/DisablePolicy.json`.
///
/// The policy file is the one place the product-capability selections live:
/// `Retained::Fn` reads the same file, and `Maintain::ServiceGraph::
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

	let Policy:serde_json::Value =
		serde_json::from_str(include_str!("../../DisablePolicy.json"))
			.expect("Configuration/DisablePolicy.json is valid JSON");

	let mut Out:Vec<Selection> = Vec::new();

	let Some(Rows) =
		Policy.get("Witness").and_then(serde_json::Value::as_array)

	else {
		return Out;
	};

	for Row in Rows {
		let Some(Module) =
			Row.get("Module").and_then(serde_json::Value::as_str)

		else {
			continue;
		};

		let Subject =
			match Row.get("Capability").and_then(serde_json::Value::as_str) {
				Some(Name) => Subject::Capability(Name.to_string()),

				None => {
					match Row
						.get("Contribution")
						.and_then(serde_json::Value::as_str)

					{
						Some(Name) => Subject::Contribution(Name.to_string()),

						None => continue,
					}
				},
			};

		if Module.is_empty() {
			continue;
		}

		Out.push(Selection { Subject, Module:Module.to_string() });
	}

	Out
}

use super::{Selection::Struct as Selection, Subject::Enum as Subject};
