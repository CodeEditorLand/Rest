//! # Server::Product::Resolve

/// Resolve the selection families from the store's `Freeze` rows and the
/// product's declared facts.
///
/// Source-derived selections are the default: when the store is missing,
/// unreadable, or has no `Configure` Freeze rows, `Configure` uses
/// `Configure::Witness::Fn()` (the editContext flip etc.) just like `Disable`
/// and `Sequential` already use their witnesses. Store `Configure` rows still
/// override the witness when present, so the Freeze path remains available
/// without being required. Contracts keep the declared registry unless
/// `Substitute` rows are present. `Disable` selections that would blank the
/// issue contribution modules are dropped (`Retained`): those modules own the
/// workbench issue service registrations that retained contributions inject.
pub(crate) fn Fn(Store:&Path, Variant:Option<&str>) -> Resolved {
	let mut Out = Resolved {
		Contracts:Default_Contracts(),

		Disabled:Disable::Witness::Fn()
			.into_iter()
			.filter(|Each| !Retained(Each))
			.collect(),

		Configure:Vec::new(),

		Sequential:Sequential::Witness::Fn(),
	};

	let mut Disable_Rows:Vec<Disable::Selection::Struct> = Vec::new();

	let mut Sequential_Rows:Vec<Sequential::Selection::Struct> = Vec::new();

	let mut Saw_Disable = false;

	let mut Saw_Sequential = false;

	let mut Saw_Configure = false;

	if !Store.is_file() {
		Out.Configure = Configure::Witness::Fn();

		println!(
			"note\tproduct selections: store {} is absent; Configure resolves \
			 from the source witness, Contracts use the declared registry, \
			 Disable and Sequential use the declared selections",
			Store.display()
		);

		return Out;
	}

	let Rows = match Variant {
		Some(Each) => Store::Build::Freeze::For_Variant::Fn(Store, Each),

		None => Store::Build::Freeze::Read(Store),
	};

	let Rows = match Rows {
		Ok(Each) => Each,

		Err(Cause) => {
			println!("refused\tfreeze selections: {Cause}");

			Out.Configure = Configure::Witness::Fn();

			return Out;
		},
	};

	let mut Freeze_Contracts:Vec<Substitute::Type::Substitution::Struct> =
		Vec::new();

	let mut Saw_Substitute = false;

	for Each in Rows {
		match Each.Kind.as_str() {
			"Configure" => {
				let Subject = match serde_json::from_str::<serde_json::Value>(
					&Each.Value,
				) {
					Ok(serde_json::Value::Bool(_)) => {
						Configure::Subject::Enum::Boolean
					},

					Ok(serde_json::Value::String(_)) => {
						Configure::Subject::Enum::Schema
					},

					_ => {
						println!(
							"skipped\tconfigure freeze {}: value `{}` is neither a boolean nor a string literal",
							Each.ID, Each.Value
						);

						continue;
					},
				};

				let Module = match Each.Target.ends_with(".js") {
					true => Each.Target.clone(),

					false => format!("{}.js", Each.Target),
				};

				Saw_Configure = true;

				Out.Configure.push(Configure::Selection::Struct {
					Subject,

					Property:Each.Key.clone(),

					Module,
				});
			},

			"Substitute" => {
				Saw_Substitute = true;

				match Freeze_Contract(&Each) {
					Some(Contract) => Freeze_Contracts.push(Contract),

					None => {
						println!(
							"skipped\tsubstitute freeze {}: target `{}`, key `{}` and value `{}` name no registered substitution contract",
							Each.ID, Each.Target, Each.Key, Each.Value
						);
					},
				}
			},

			"Disable" => {
				Saw_Disable = true;

				match Disable_Row(&Each) {
					Some(Selection) => Disable_Rows.push(Selection),

					None => {
						println!(
							"skipped\tdisable freeze {}: target `{}`, key `{}` and value `{}` name no disable selection (expected a `Capability` or `Contribution` value)",
							Each.ID, Each.Target, Each.Key, Each.Value
						);
					},
				}
			},

			"Sequential" => {
				Saw_Sequential = true;

				match Sequential_Row(&Each) {
					Some(Selection) => Sequential_Rows.push(Selection),

					None => {
						println!(
							"skipped\tsequential freeze {}: value `{}` is not a JSON literal",
							Each.ID, Each.Value
						);
					},
				}
			},

			_ => {},
		}
	}

	if Saw_Substitute {
		Out.Contracts = Freeze_Contracts;
	}

	if Saw_Disable {
		Out.Disabled =
			Disable_Rows.into_iter().filter(|Each| !Retained(Each)).collect();
	}

	if Saw_Sequential {
		Out.Sequential = Sequential_Rows;
	}

	if !Saw_Configure {
		Out.Configure = Configure::Witness::Fn();
	}

	Out
}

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
fn Retained(Selection:&Disable::Selection::Struct) -> bool {
	let Module = Hosted::Path::Slash::Fn(&Selection.Module);

	Module.ends_with("/workbench/contrib/issue/browser/issue.contribution.js")
		|| Module.ends_with(
			"/workbench/contrib/issue/electron-browser/issue.contribution.js",
		)
}

use std::path::Path;

use crate::{
	Apply,
	Configure,
	Define,
	Disable,
	Realize,
	Rewrite,
	Sequential,
	Server::Product::{
		Default_Contracts::Fn as Default_Contracts,
		Disable_Row::Fn as Disable_Row,
		Freeze_Contract::Fn as Freeze_Contract,
		Resolved::Struct as Resolved,
		Sequential_Row::Fn as Sequential_Row,
	},
	Substitute,
};
