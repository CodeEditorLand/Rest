//! # Fact::Contribution: extension manifest `contributes` entries as surfaces
//!
//! ## Contract
//!
//! - `From(&Value, <Extension>, <Relative>) -> Vec<Store::Surface::Type>`: one
//!   surface per entry under the manifest's `contributes` sections, sorted by
//!   id; plane `Contribution`, mechanism `contributes`, key
//!   `<Extension>:<Section>:<Entry>`, owner `<Extension>`, provider `Upstream`,
//!   source `<Relative>`.
//! - `MUST` take the entry identifier from the first non-empty string among
//!   `command`, `id`, `title`, `path`, `language`, `view`, `name` for an array
//!   entry, and from the object key for a map section (mechanism: `Entry_Of`).
//! - Refuses a manifest without a `contributes` object with an empty vector,
//!   and an array entry without a known string identifier with no row
//!   (mechanism: `Option`/`match`).
//!
//! ## Limits
//!
//! - A scalar `contributes` section is ignored; only arrays and objects produce
//!   rows.
//! - Contribution rows carry no method or signature, and status is `Derived`.
//!
//! Because: the manifest contribution plane was not inventoried, so as surfaces
//! every contribution joins the same table as channels and commands.

use serde_json::Value;

/// Collect the contribution surfaces of one extension manifest.
pub fn From(
	Manifest:&Value,

	Extension:&str,

	Relative:&str,
) -> Vec<Store::Surface::Type> {

	let Contributes = R!(Let_Some(
		Manifest.get("contributes").and_then(|Each| Each.as_object()),

		Contributes,

		{
			return Vec::new();
		}
	));

	let Plane = String::from("Contribution");

	let Mechanism = String::from("contributes");

	let mut Out:Vec<Store::Surface::Type> = Vec::new();

	let Mut_Push =
		|Section:&str, Entry:&str, Out:&mut Vec<Store::Surface::Type>| {
			let Key = format!("{Extension}:{Section}:{Entry}");

			Out.push(Store::Surface::Type {
				Derivation:String::from("manifest:contributes"),

				Id:Store::Surface::Id_Of(&Plane, &Mechanism, &Key, ""),

				Key,

				Mechanism:Mechanism.clone(),

				Method:String::new(),

				Owner:String::from(Extension),

				Plane:Plane.clone(),

				Provider:String::from("Upstream"),

				Signature:String::new(),

				Source:Relative.to_string(),

				Status:String::from("Derived"),
			});
		};

	for (Section, Value) in Contributes {
		match Value {
			Value::Array(Items) => {
				for Item in Items {
					if let Some(Entry) = Entry_Of(Item) {
						Mut_Push(Section, &Entry, &mut Out);
					}
				}
			},

			Value::Object(Map) => {
				for (Entry, _) in Map {
					Mut_Push(Section, Entry, &mut Out);
				}
			},

			_ => {},
		}
	}

	Out.sort_by(|A, B| A.Id.cmp(&B.Id));

	Out
}

/// The identifier of one contribution entry: the first string field among the
/// known identifier keys.
fn Entry_Of(Item:&Value) -> Option<String> {

	for Key in ["command", "id", "title", "path", "language", "view", "name"] {
		if let Some(Text) = Item.get(Key).and_then(|Each| Each.as_str()) {
			if !Text.is_empty() {
				return Some(Text.to_string());
			}
		}
	}

	None
}
