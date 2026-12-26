//! # Server::Product::Freeze_Contract

/// One `Substitute` Freeze row as a substitution contract.
pub(crate) fn Fn(
	Row:&Store::Build::Freeze::Type,
) -> Option<Substitute::Type::Substitution::Struct> {

	let Value:serde_json::Value = serde_json::from_str(&Row.Value).ok()?;

	let Known = || -> Option<Substitute::Type::Substitution::Struct> {
		Substitute::Contract::Registry::Registry::Fn().into_iter().find(
			|Each| {
				Each.OriginalModule == Row.Target
					|| Each.Service == Row.Key
					|| Each.Identity == Row.Key
			},
		)
	};

	match Value {
		serde_json::Value::Bool(false) => None,

		serde_json::Value::Bool(true) => Known(),

		serde_json::Value::String(Text) => {
			match Known() {
				Some(Each) => Some(Each),

				None => {
					Substitute::Contract::Registry::Registry::Fn()
						.into_iter()
						.find(|Each| {
							Each.ProviderModule == Text || Each.Identity == Text
						})
				},
			}
		},

		serde_json::Value::Object(Object) => {
			let Provider = Object
				.get("providerModule")
				.or_else(|| Object.get("provider"))
				.and_then(|Each| Each.as_str())?
				.to_string();

			let mut Exports:Vec<Substitute::Type::ExportBinding::Struct> =
				Vec::new();

			if let Some(Items) =
				Object.get("exports").and_then(|Each| Each.as_array())

			{
				for Item in Items {
					match Item {
						serde_json::Value::String(Name) => {
							Exports.push(
								Substitute::Type::ExportBinding::Struct {
									Original:Name.clone(),

									Replacement:Name.clone(),
								},
							);
						},

						serde_json::Value::Object(Prop) => {
							let Some(Original) = Prop
								.get("original")
								.and_then(|Each| Each.as_str())
								.map(str::to_string)

							else {
								continue;
							};

							let Replacement = Prop
								.get("replacement")
								.and_then(|Each| Each.as_str())
								.map(str::to_string)
								.unwrap_or_else(|| Original.clone());

							Exports.push(
								Substitute::Type::ExportBinding::Struct {
									Original,

									Replacement,
								},
							);
						},

						_ => {},
					}
				}
			}

			let IncludeDefault = Object
				.get("includeDefault")
				.and_then(|Each| Each.as_bool())
				.unwrap_or(false);

			let Identity = Object
				.get("identity")
				.and_then(|Each| Each.as_str())
				.unwrap_or(Row.ID.as_str())
				.to_string();

			let Surface = match Object
				.get("surface")
				.and_then(|Each| Each.as_str())
				.unwrap_or("Export")

			{
				"Registration" => Substitute::Type::Surface::Enum::Registration,

				_ => Substitute::Type::Surface::Enum::Export,
			};

			let Service = Substitute::Contract::Registry::Registry::Fn()
				.into_iter()
				.find(|Each| {
					Each.Service == Row.Key
						|| Each.Identity == Row.Key
						|| Each.OriginalModule == Row.Target
				})
				.map(|Each| Each.Service)
				.unwrap_or("");

			Some(Substitute::Type::Substitution::Struct {
				Exports,

				Identity,

				IncludeDefault,

				OriginalModule:Row.Target.clone(),

				ProviderModule:Provider,

				Service,

				Surface,
			})
		},

		_ => None,
	}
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
	Substitute,
};
