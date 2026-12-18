//! # Facts::Contribution: extension manifest `contributes` entries as surfaces
//!
//! ## What this is
//!
//! One `Store::Surface` per contribution a built-in extension manifest
//! declares under `contributes`: commands, menus, keybindings, views,
//! configuration, languages, grammars, debuggers, tasks, notebooks, chat,
//! language-model tools and the rest. The key is
//! `<extension>:<section>:<entry>`; the owner is the extension id; the
//! provider is `Upstream` (the extension supplies it).
//!
//! ## Why it exists
//!
//! The manifest contribution plane was not inventoried: `Extension` records
//! id/version/deps only, and the extension points came from source. As
//! surfaces, every contribution joins the same table as channels and commands
//! and is counted by the census.
//!
//! ## What it refuses
//!
//! - A manifest without a `contributes` object: no rows.
//! - An entry with no string identifier in any known key: no row.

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
				Id:Store::Surface::Id_Of(&Plane, &Mechanism, &Key, ""),

				Plane:Plane.clone(),

				Mechanism:Mechanism.clone(),

				Key,

				Method:String::new(),

				Signature:String::new(),

				Owner:String::from(Extension),

				Provider:String::from("Upstream"),

				Source:Relative.to_string(),

				Status:String::from("Derived"),

				Derivation:String::from("manifest:contributes"),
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
