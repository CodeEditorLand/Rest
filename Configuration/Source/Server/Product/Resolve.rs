//! # Server::Product::Resolve

use std::path::Path;

use crate::Apply;
use crate::Configure;
use crate::Define;
use crate::Disable;
use crate::Realize;
use crate::Rewrite;
use crate::Sequential;
use crate::Substitute;
use crate::Server::Product::Resolved::Struct as Resolved;
use crate::Server::Product::Default_Contracts::Fn as Default_Contracts;
use crate::Server::Product::Disable_Row::Fn as Disable_Row;
use crate::Server::Product::Sequential_Row::Fn as Sequential_Row;
use crate::Server::Product::Freeze_Contract::Fn as Freeze_Contract;


/// Resolve the selection families from the store's `Freeze` rows and the
/// product's declared facts.
///
/// A missing or unreadable store leaves `Configure` empty, uses the declared
/// contract registry and the declared `Disable`/`Sequential` selections, and
/// prints a note; it never falls back to `Witness` for contracts.
pub(crate) fn Fn(Store:&Path, Variant:Option<&str>) -> Resolved {
	let mut Out = Resolved {
		Contracts:Default_Contracts(),

		Disabled:Disable::Witness::Fn(),

		Configure:Vec::new(),

		Sequential:Sequential::Witness::Fn(),
	};

	let mut Disable_Rows:Vec<Disable::Selection::Struct> = Vec::new();

	let mut Sequential_Rows:Vec<Sequential::Selection::Struct> = Vec::new();

	let mut Saw_Disable = false;

	let mut Saw_Sequential = false;

	if !Store.is_file() {
		println!(
			"note\tproduct selections: store {} is absent; Configure resolves \
			 empty, Contracts use the declared registry, Disable and \
			 Sequential use the declared selections",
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

			return Out;
		},
	};

	let mut Freeze_Contracts:Vec<Substitute::Type::Substitution::Struct> = Vec::new();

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
		Out.Disabled = Disable_Rows;
	}

	if Saw_Sequential {
		Out.Sequential = Sequential_Rows;
	}

	Out
}
