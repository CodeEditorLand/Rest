//! # Fact::Upstream::Contribution::Projection::Derive: fold the contribution fact, typed rows and routes into one model
//!
//! ## Contract
//!
//! - `Fn(&Value, &Value, &Value, &Value, &[Row::Route_Row::Struct]) ->
//!   Result<Model::Struct, String>`: validates the `Land.VSCodeContributions/1`
//!   fact schema, folds the manifest extensions, the scanned command, menu,
//!   keybinding and view facts, the classified contributes sections and the
//!   typed route rows into one model, rejects unknown sections and section
//!   entry count mismatches, derives the configuration keys through
//!   `ConfigurationModel::Derive`, validates dispatch rows, reports unresolved
//!   references as warnings and stamps the canonical digest.
//! - `MUST` reuse `ConfigurationModel::Derive` for configuration rows instead
//!   of re-parsing the manifest.
//! - Refuses a non-`Land.VSCodeContributions/1` fact and a failing
//!   configuration model with `Err`.
//!
//! ## Limits
//!
//! - Pure: no file system, store or network access; unresolved references are
//!   warnings, never guessed handlers.

/// Fold the contribution fact, scanned fact tables and route rows into one
/// typed model. Pure: no file system or store access.
pub fn Fn(
	Contributions: &Value,

	Commands_Fact: &Value,

	Menus_Fact: &Value,

	Keybindings_Fact: &Value,

	Routes: &[Row::Route_Row::Struct],
) -> Result<Model::Struct, String> {
	let Fact_Schema = Fold::Text::Fn(Contributions, "Schema");

	if Fact_Schema != "Land.VSCodeContributions/1" {
		return Err(format!(
			"contribution projection fact has schema `{Fact_Schema}`, expected `Land.VSCodeContributions/1`; run `Rest Fact`"
		));
	}

	let mut Findings: Vec<Finding> = Vec::new();

	let mut Command_Map: BBTreeMap<String, Row::Command::Struct> =
		BBTreeMap::new();

	let mut Catalog_IDs: BBTreeSet<String> = BBTreeSet::new();

	for Row in Commands_Fact.as_array().map(Vec::as_slice).unwrap_or(&[]) {
		let ID = Fold::Text::Fn(Row, "ID");

		if ID.is_empty() {
			continue;
		}

		Catalog_IDs.insert(ID.clone());

		let Entry = Fold::Command_Entry::Fn(&mut Command_Map, &ID);

		let Module = Fold::Text::Fn(Row, "Module");

		if !Module.is_empty() && !Entry.Modules.contains(&Module) {
			Entry.Modules.push(Module);
		}

		let Side = Fold::Text::Fn(Row, "Side");

		Entry.Side = Fold::Merge_Side::Fn(&Entry.Side, &Side);

		let Derivation = Fold::Text::Fn(Row, "Derivation");

		if !Derivation.is_empty() {
			if Entry.Derivation.is_empty() {
				Entry.Derivation = Derivation.clone();
			}

			if !Entry.Derivations.contains(&Derivation) {
				Entry.Derivations.push(Derivation);
			}
		}
	}

	let mut Menus: Vec<Row::Menu::Struct> = Vec::new();

	let mut Keybindings: Vec<Row::Keybinding::Struct> = Vec::new();

	let mut Views: Vec<Row::View::Struct> = Vec::new();

	let mut Activations: Vec<Row::Activation::Struct> = Vec::new();

	let mut View_Containers: BBTreeSet<String> = BBTreeSet::new();

	for Extension in Contributions
		.get("Extensions")
		.and_then(Value::as_array)
		.map(Vec::as_slice)
		.unwrap_or(&[])
	{
		let Owner = Fold::Text::Fn(Extension, "ID");

		for Container in Extension
			.get("ViewContainers")
			.and_then(Value::as_array)
			.map(Vec::as_slice)
			.unwrap_or(&[])
		{
			let ID = Fold::Text::Fn(Container, "ID");

			if !ID.is_empty() {
				View_Containers.insert(ID);
			}
		}

		for Raw in Extension
			.get("Commands")
			.and_then(Value::as_array)
			.map(Vec::as_slice)
			.unwrap_or(&[])
		{
			let ID = match Raw.as_str() {
				Some(Each) => Each.to_string(),

				None => {
					let Named = Fold::Text::Fn(Raw, "Command");

					if Named.is_empty() {
						Fold::Text::Fn(Raw, "ID")
					} else {
						Named
					}
				},
			};

			if ID.is_empty() {
				continue;
			}

			let Entry = Fold::Command_Entry::Fn(&mut Command_Map, &ID);

			if !Entry.Manifest_Owners.contains(&Owner) {
				Entry.Manifest_Owners.push(Owner.clone());
			}
		}

		for Raw in Extension
			.get("Menus")
			.and_then(Value::as_array)
			.map(Vec::as_slice)
			.unwrap_or(&[])
		{
			let Command = Fold::Text::Fn(Raw, "Command");

			if Command.is_empty() {
				continue;
			}

			Menus.push(Row::Menu::Struct {
				Menu: Fold::Text::Fn(Raw, "Menu"),

				Command,

				Group: Fold::Text::Fn(Raw, "Group"),

				When: Fold::Text::Fn(Raw, "When"),

				Owner: Owner.clone(),

				Module: String::new(),

				Line: 0,
			});
		}

		for Raw in Extension
			.get("Keybindings")
			.and_then(Value::as_array)
			.map(Vec::as_slice)
			.unwrap_or(&[])
		{
			let Command = Fold::Text::Fn(Raw, "Command");

			if Command.is_empty() {
				continue;
			}

			Keybindings.push(Row::Keybinding::Struct {
				Command,

				Key: Fold::Text::Fn(Raw, "Key"),

				When: Fold::Text::Fn(Raw, "When"),

				Platform: Fold::Text::Fn(Raw, "Platform"),

				Owner: Owner.clone(),

				Module: String::new(),

				Line: 0,
			});
		}

		for Raw in Extension
			.get("Views")
			.and_then(Value::as_array)
			.map(Vec::as_slice)
			.unwrap_or(&[])
		{
			let ID = Fold::Text::Fn(Raw, "ID");

			if ID.is_empty() {
				continue;
			}

			Views.push(Row::View::Struct {
				ID,

				Container: Fold::Text::Fn(Raw, "Container"),

				Name: Fold::Text::Fn(Raw, "Name"),

				When: Fold::Text::Fn(Raw, "When"),

				Owner: Owner.clone(),

				Module: String::new(),

				Line: 0,
			});
		}

		for Event in Extension
			.get("ActivationEvents")
			.and_then(Value::as_array)
			.map(Vec::as_slice)
			.unwrap_or(&[])
		{
			let Event = Event.as_str().unwrap_or("").to_string();

			if !Event.is_empty() {
				Activations.push(Row::Activation::Struct {
					Event,
					Owner: Owner.clone(),
				});
			}
		}
	}

	let mut Section_Aggregate: BBTreeMap<String, Row::Section::Struct> =
		BBTreeMap::new();

	for Extension in Contributions
		.get("Extensions")
		.and_then(Value::as_array)
		.map(Vec::as_slice)
		.unwrap_or(&[])
	{
		let Owner = Fold::Text::Fn(Extension, "ID");

		let mut Declared: BBTreeMap<String, usize> = BBTreeMap::new();

		for Row in Extension
			.get("Sections")
			.and_then(Value::as_array)
			.map(Vec::as_slice)
			.unwrap_or(&[])
		{
			let Name = Fold::Text::Fn(Row, "Name");

			if Name.is_empty() {
				continue;
			}

			let Count =
				Row.get("Count").and_then(Value::as_u64).unwrap_or(0) as usize;

			Declared.insert(Name.clone(), Count);

			let Route = match Hosted::ExtensionManifest::ContributionSection::Enum::From_Key(
				&Name,
			) {
				Some(Class) => match Class.Route() {
					Hosted::ExtensionManifest::ContributionSectionRoute::Enum::Typed => {
						"Typed"
					},

					Hosted::ExtensionManifest::ContributionSectionRoute::Enum::Stock => {
						"Stock"
					},
				},

				None => {
					Fold::Push::Fn(
						&mut Findings,

						"Error",

						"UnknownContributionSection",

						format!(
							"extension {Owner}: contributes section `{Name}` is not classified by Hosted::ExtensionManifest::ContributionSection"
						),

						Some(Name.clone()),
					);

					"Unknown"
				},
			};

			let Aggregate =
				Section_Aggregate.entry(Name.clone()).or_insert_with(|| {
					Row::Section::Struct {
						Name: Name.clone(),

						Route: Route.to_string(),

						..Row::Section::Struct::default()
					}
				});

			Aggregate.Extensions += 1;

			Aggregate.Count += Count;
		}

		let mut Counted: BBTreeMap<String, usize> = BBTreeMap::new();

		for Row in Extension
			.get("SectionEntries")
			.and_then(Value::as_array)
			.map(Vec::as_slice)
			.unwrap_or(&[])
		{
			let Name = Fold::Text::Fn(Row, "Section");

			if Name.is_empty() {
				continue;
			}

			*Counted.entry(Name.clone()).or_insert(0) += 1;

			if let Some(Aggregate) = Section_Aggregate.get_mut(&Name) {
				Aggregate.Entries += 1;
			}
		}

		for (Name, Count) in &Declared {
			let Seen = Counted.get(Name).copied().unwrap_or(0);

			if Seen != *Count {
				Fold::Push::Fn(
					&mut Findings,
					"Error",
					"SectionEntryCountMismatch",
					format!(
						"extension {Owner}: contributes section `{Name}` declares {Count} entries but {Seen} typed rows were derived"
					),
					Some(Name.clone()),
				);
			}
		}
	}

	let mut Sections: Vec<Row::Section::Struct> =
		Section_Aggregate.into_values().collect();

	Sections.sort();

	for Row in Menus_Fact.as_array().map(Vec::as_slice).unwrap_or(&[]) {
		let Command = Fold::Text::Fn(Row, "Command");

		if Command.is_empty() {
			continue;
		}

		Menus.push(Row::Menu::Struct {
			Menu: Fold::Text::Fn(Row, "Menu"),

			Command,

			Group: Fold::Text::Fn(Row, "Group"),

			When: Fold::Text::Fn(Row, "When"),

			Owner: String::new(),

			Module: Fold::Text::Fn(Row, "Module"),

			Line: Fold::Line::Fn(Row),
		});
	}

	for Row in Keybindings_Fact.as_array().map(Vec::as_slice).unwrap_or(&[]) {
		let Command = Fold::Text::Fn(Row, "Command");

		if Command.is_empty() {
			continue;
		}

		Keybindings.push(Row::Keybinding::Struct {
			Command,

			Key: Fold::Text::Fn(Row, "Key"),

			When: Fold::Text::Fn(Row, "When"),

			Platform: Fold::Text::Fn(Row, "Platform"),

			Owner: String::new(),

			Module: Fold::Text::Fn(Row, "Module"),

			Line: Fold::Line::Fn(Row),
		});
	}

	for Row in Contributions
		.get("Views")
		.and_then(Value::as_array)
		.map(Vec::as_slice)
		.unwrap_or(&[])
	{
		let ID = Fold::Text::Fn(Row, "ID");

		if ID.is_empty() {
			continue;
		}

		Views.push(Row::View::Struct {
			ID,

			Container: String::new(),

			Name: String::new(),

			When: String::new(),

			Owner: String::new(),

			Module: Fold::Text::Fn(Row, "Module"),

			Line: Fold::Line::Fn(Row),
		});
	}

	for Row in Contributions
		.get("ViewContainers")
		.and_then(Value::as_array)
		.map(Vec::as_slice)
		.unwrap_or(&[])
	{
		let ID = Fold::Text::Fn(Row, "ID");

		if !ID.is_empty() {
			View_Containers.insert(ID);
		}
	}

	Menus.sort();

	Menus.dedup();

	Keybindings.sort();

	Keybindings.dedup();

	Views.sort();

	Views.dedup();

	Activations.sort();

	Activations.dedup();

	for Route in Routes {
		if Route.Command.is_empty() {
			continue;
		}

		let Entry = Fold::Command_Entry::Fn(&mut Command_Map, &Route.Command);

		Entry.Handler_Key = Route.Handler.clone();

		Entry.Arguments = Route.Handler.clone();

		Entry.Routed = true;

		Entry.Route_Owner = Route.Owner.clone();

		Entry.Capability = Route.Capability.clone();

		Entry.State = Route.State.clone();
	}

	let mut Menu_Counts: BBTreeMap<String, usize> = BBTreeMap::new();

	for Row in &Menus {
		*Menu_Counts.entry(Row.Command.clone()).or_insert(0) += 1;
	}

	let mut Keybinding_Counts: BBTreeMap<String, usize> = BBTreeMap::new();

	for Row in &Keybindings {
		*Keybinding_Counts.entry(Row.Command.clone()).or_insert(0) += 1;
	}

	let mut Activation_Counts: BBTreeMap<String, usize> = BBTreeMap::new();

	for Row in &Activations {
		if let Some(ID) = Row.Event.strip_prefix("onCommand:") {
			*Activation_Counts.entry(ID.to_string()).or_insert(0) += 1;
		}
	}

	let mut Commands: Vec<Row::Command::Struct> =
		Command_Map.into_values().collect();

	let mut Menu_Indices: BBTreeMap<String, Vec<usize>> = BBTreeMap::new();

	for (Index, Row) in Menus.iter().enumerate() {
		Menu_Indices.entry(Row.Command.clone()).or_default().push(Index);
	}

	let mut Keybinding_Indices: BBTreeMap<String, Vec<usize>> =
		BBTreeMap::new();

	for (Index, Row) in Keybindings.iter().enumerate() {
		Keybinding_Indices.entry(Row.Command.clone()).or_default().push(Index);
	}

	let mut Enablement: BBTreeMap<String, BBTreeSet<String>> = BBTreeMap::new();

	for Row in &Menus {
		if !Row.When.is_empty() {
			Enablement
				.entry(Row.Command.clone())
				.or_default()
				.insert(Row.When.clone());
		}
	}

	for Row in &Keybindings {
		if !Row.When.is_empty() {
			Enablement
				.entry(Row.Command.clone())
				.or_default()
				.insert(Row.When.clone());
		}
	}

	let mut View_Indices: BBTreeMap<String, Vec<usize>> = BBTreeMap::new();

	for (Index, Row) in Views.iter().enumerate() {
		if !Row.Owner.is_empty() {
			View_Indices.entry(Row.Owner.clone()).or_default().push(Index);
		}
	}

	for Row in &mut Commands {
		Row.Modules.sort();

		Row.Modules.dedup();

		Row.Manifest_Owners.sort();

		Row.Manifest_Owners.dedup();

		Row.Derivations.sort();

		Row.Derivations.dedup();

		if Row.Side.is_empty() {
			Row.Side = String::from("unknown");
		}

		Row.Menu_Count = Menu_Counts.get(&Row.ID).copied().unwrap_or(0);

		Row.Keybinding_Count =
			Keybinding_Counts.get(&Row.ID).copied().unwrap_or(0);

		Row.Activation_Count =
			Activation_Counts.get(&Row.ID).copied().unwrap_or(0);

		// Workbench-internal commands are owned by Sky's command service and
		// mirrored by Mountain as relay routes;
		// `_workbench.pickWorkspaceFolder` stays a native local handler and is
		// filtered by the registration owner, not by this projection.
		if Row.Handler_Key.is_empty() && Row.ID.starts_with("_workbench.") {
			Row.Handler_Key = String::from("Relay");
		}

		if let Some(Owner) = Row.Manifest_Owners.first() {
			Row.Source_Owner = Owner.clone();
		} else if !Row.Route_Owner.is_empty() {
			Row.Source_Owner = Row.Route_Owner.clone();
		} else if !Row.Modules.is_empty() {
			Row.Source_Owner = String::from("source");
		}

		Fold::Classify::Fn(Row);

		Row.Enablement = Enablement
			.get(&Row.ID)
			.map(|Set| Set.iter().cloned().collect())
			.unwrap_or_default();

		Row.Menus = Menu_Indices.get(&Row.ID).cloned().unwrap_or_default();

		Row.Keybindings =
			Keybinding_Indices.get(&Row.ID).cloned().unwrap_or_default();

		let mut View_List: BBTreeSet<usize> = BBTreeSet::new();

		for Owner in &Row.Manifest_Owners {
			if let Some(Indices) = View_Indices.get(Owner) {
				View_List.extend(Indices.iter().copied());
			}
		}

		Row.Views = View_List.into_iter().collect();
	}

	Commands.sort();

	Fold::Validate_Dispatch::Fn(&Commands, &Catalog_IDs, &mut Findings);

	let Configuration_Model = ConfigurationModel::Derive(Contributions)?;

	let Configurations: Vec<Row::Configuration::Struct> = Configuration_Model
		.Properties
		.iter()
		.map(|Each| {
			Row::Configuration::Struct {
				Key: Each.Key.clone(),

				Type: Each.Type.clone(),

				Scope: Each.Scope.clone(),

				Extension: Each.Extension.clone(),

				Source: Each.Source.clone(),

				Has_Default: Each.Default.is_some(),
			}
		})
		.collect();

	let mut When_Clauses: Vec<Row::When_Clause::Struct> = Vec::new();

	for Row in &Menus {
		if !Row.When.is_empty() {
			When_Clauses.push(Row::When_Clause::Struct {
				Expression: Row.When.clone(),

				Kind: String::from("menu"),

				Subject: Row.Command.clone(),

				Owner: Row.Owner.clone(),
			});
		}
	}

	for Row in &Keybindings {
		if !Row.When.is_empty() {
			When_Clauses.push(Row::When_Clause::Struct {
				Expression: Row.When.clone(),

				Kind: String::from("keybinding"),

				Subject: Row.Command.clone(),

				Owner: Row.Owner.clone(),
			});
		}
	}

	for Row in &Views {
		if !Row.When.is_empty() {
			When_Clauses.push(Row::When_Clause::Struct {
				Expression: Row.When.clone(),

				Kind: String::from("view"),

				Subject: Row.ID.clone(),

				Owner: Row.Owner.clone(),
			});
		}
	}

	When_Clauses.sort();

	When_Clauses.dedup();

	let Known_Commands: BBTreeSet<&str> =
		Commands.iter().map(|Each| Each.ID.as_str()).collect();

	for Row in &Menus {
		if !Row.Command.is_empty()
			&& !Known_Commands.contains(Row.Command.as_str())
		{
			Fold::Push::Fn(
				&mut Findings,
				"Warning",
				"UnresolvedMenuCommand",
				format!(
					"menu item `{}` references command `{}` that is not in the command catalogue",
					Row.Menu, Row.Command
				),
				Some(Row.Command.clone()),
			);
		}
	}

	for Row in &Keybindings {
		if !Row.Command.is_empty()
			&& !Known_Commands.contains(Row.Command.as_str())
		{
			Fold::Push::Fn(
				&mut Findings,
				"Warning",
				"UnresolvedKeybindingCommand",
				format!(
					"keybinding `{}` references command `{}` that is not in the command catalogue",
					Row.Key, Row.Command
				),
				Some(Row.Command.clone()),
			);
		}
	}

	for Row in &Activations {
		if let Some(ID) = Row.Event.strip_prefix("onCommand:") {
			if !ID.is_empty() && !Known_Commands.contains(ID) {
				Fold::Push::Fn(
					&mut Findings,
					"Warning",
					"UnresolvedActivationCommand",
					format!(
						"activation event `{}` of {} targets command `{ID}` that is not in the command catalogue",
						Row.Event, Row.Owner
					),
					Some(ID.to_string()),
				);
			}
		}
	}

	for Row in &Views {
		if !Row.Container.is_empty()
			&& !View_Containers.contains(&Row.Container)
		{
			Fold::Push::Fn(
				&mut Findings,
				"Warning",
				"UnresolvedViewContainer",
				format!(
					"view `{}` of {} names container `{}` that is not declared by any manifest or source view container",
					Row.ID, Row.Owner, Row.Container
				),
				Some(Row.ID.clone()),
			);
		}
	}

	drop(Known_Commands);

	let mut Model = Model::Struct {
		Schema: String::from(Constant::Schema::Const),

		Digest: String::new(),

		Commands,

		Menus,

		Keybindings,

		When_Clauses,

		Configurations,

		Views,

		Activations,

		Sections,

		Findings,
	};

	Model.Digest = Hosted::Digest::Bytes::Fn(Canonical::Fn(&Model).as_bytes());

	Ok(Model)
}

use bbtree::unsync::{BBTreeMap, BBTreeSet};
use serde_json::Value;

use super::{
	super::ConfigurationModel::{self, Finding},
	Canonical,
	Constant,
	Fold,
	Model,
	Row,
};
