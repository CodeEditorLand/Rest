//! # Server::Product::Disable_Row

use std::path::Path;

use crate::Apply;
use crate::Configure;
use crate::Define;
use crate::Disable;
use crate::Realize;
use crate::Rewrite;
use crate::Sequential;
use crate::Substitute;


/// One `Disable` Freeze row as a disable selection: `Target` is the module,
/// `Key` the subject name and `Value` the JSON string `Capability` or
/// `Contribution` (the kind and name may be swapped).
pub(crate) fn Fn(Row:&Store::Build::Freeze::Type) -> Option<Disable::Selection::Struct> {
	let Kind = match serde_json::from_str::<serde_json::Value>(&Row.Value) {
		Ok(serde_json::Value::String(Text)) => Text,

		_ => return None,
	};

	// The declared convention is `Key` = subject name and `Value` = subject
	// kind; also accept the two swapped, so a row that puts the kind in `Key`
	// still resolves.
	let Is_Kind = matches!(Kind.as_str(), "Capability" | "Contribution");

	let (Kind, Name) = match Is_Kind {
		true => (Kind, Row.Key.clone()),

		false => {
			match Row.Key.as_str() {
				"Capability" | "Contribution" => (Row.Key.clone(), Kind),

				_ => return None,
			}
		},
	};

	let Subject = match Kind.as_str() {
		"Capability" => Disable::Subject::Enum::Capability(Name),

		"Contribution" => Disable::Subject::Enum::Contribution(Name),

		_ => return None,
	};

	Some(Disable::Selection::Struct { Subject, Module:Row.Target.clone() })
}
