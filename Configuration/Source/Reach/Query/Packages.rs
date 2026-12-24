//! # Reach::Query::Packages: the packages the compiled tree reaches from each side's entry

use std::path::Path;

use bbtree::unsync::{BBTreeMap, BBTreeSet};

use crate::Reach::Explore::Classify::Is_Builtin::Fn as Is_Builtin;
use crate::Reach::Specifiers::Fn as Specifiers;

use super::Reachable::Fn as Reachable;

/// The packages the compiled tree reaches from each side's entry.
///
/// `Roots` is `(side, entry)` pairs relative to `Base`: each side's reachable
/// module set is walked with `Reachable`, and every bare specifier in a reached
/// module is recorded under its package name with the sides that reach it.
/// Node builtins and `electron` are not packages and are skipped.
pub fn Fn(
	Base:&Path,

	Roots:&[(&str, &str)],
) -> BBTreeMap<String, BBTreeSet<String>> {
	let mut Map:BBTreeMap<String, BBTreeSet<String>> = Default::default();

	for (Side, Entry) in Roots {
		let (Files, _) = Reachable(Base, &[Entry]);

		for File in Files {
			let Text = match std::fs::read_to_string(&File) {
				Ok(Text) => Text,

				Err(_) => continue,
			};

			for Specifier in Specifiers(&Text, &File) {
				if Specifier.starts_with('.') || Specifier.starts_with('/') {
					continue;
				}

				let Parts:Vec<&str> = Specifier.split('/').collect();

				let Name = match Parts.first() {
					Some(Each) if Each.starts_with('@') => {
						match Parts.get(1) {
							Some(Second) => format!("{Each}/{Second}"),

							None => continue,
						}
					},

					Some(Each) if !Each.is_empty() => Each.to_string(),

					_ => continue,
				};

				if Is_Builtin(Name.strip_prefix("node:").unwrap_or(&Name))
					|| Name == "electron"
				{
					continue;
				}

				match Map.get_mut(&Name) {
					Some(Sides) => {
						Sides.insert(Side.to_string());
					},

					None => {
						let mut Sides = BBTreeSet::new();

						Sides.insert(Side.to_string());

						let _ = Map.insert(Name, Sides);
					},
				}
			}
		}
	}

	Map
}
