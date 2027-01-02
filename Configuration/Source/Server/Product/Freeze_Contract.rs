//! # Server::Product::Freeze_Contract: one `Substitute` Freeze row as a substitution contract

/// One `Substitute` Freeze row as a substitution contract.
pub(crate) fn Fn(
	Row: &Store::Build::Freeze::Type,
) -> Option<Substitute::Type::Substitution::TypeSubstitution> {
	let Value: serde_json::Value = serde_json::from_str(&Row.Value).ok()?;

	let Known =
		|| -> Option<Substitute::Type::Substitution::TypeSubstitution> {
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
			let Provider = R!(Object
				|> Key("providerModule")
				|> Or_Else(|| Object.get("provider"))
				|> Texted)?
			.to_string();

			let mut Exports: Vec<
				Substitute::Type::ExportBinding::TypeExportBinding,
			> = Vec::new();

			if let Some(Items) = R!(Object |> Key("exports") |> Listed) {
				for Item in Items {
					match Item {
						serde_json::Value::String(Name) => {
							Exports.push(
								Substitute::Type::ExportBinding::TypeExportBinding {
									Original:Name.clone(),

									Replacement:Name.clone(),
								},
							);
						},

						serde_json::Value::Object(Prop) => {
							let Some(Original) = R!(Prop
								|> Key("original")
								|> Texted
								|> Map(str::to_string))
							else {
								continue;
							};

							let Replacement = R!(Prop
								|> Key("replacement")
								|> Texted
								|> Map(str::to_string))
							.unwrap_or_else(|| Original.clone());

							Exports.push(
								Substitute::Type::ExportBinding::TypeExportBinding {
									Original,

									Replacement,
								},
							);
						},

						_ => {},
					}
				}
			}

			let IncludeDefault = R!(Flagged(Object, "includeDefault", false));

			let Identity = R!(Object
				|> Key("identity")
				|> Texted
				|> Or(Row.ID.as_str())
				|> Genic);

			let Surface = match R!(Object
				|> Key("surface")
				|> Texted
				|> Or("Export"))
			{
				"Registration" => {
					Substitute::Type::Surface::TypeSurfaceEnum::Registration
				},

				_ => Substitute::Type::Surface::TypeSurfaceEnum::Export,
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

			Some(Substitute::Type::Substitution::TypeSubstitution {
				Exports,

				Identity,

				IncludeDefault,

				OriginalModule: Row.Target.clone(),

				ProviderModule: Provider,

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
