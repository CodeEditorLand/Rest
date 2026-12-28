//! # Fact::Upstream::Contribution::Projection: one typed contribution registry from existing Rest facts
//!
//! ## Contract
//!
//! - `Derive(&Contributions, &Commands, &Menus, &Keybindings, &Routes) ->
//!   Result<Model, String>`: folds the existing `Land.VSCodeContributions/1`
//!   fact, the typed `Command` / `Menu` / `Keybinding` store rows (the command
//!   vocabulary and its contribution references) and the typed
//!   `Store::Contract::Route` rows into one model: command gateway descriptors
//!   (source module, side, derivation, manifest owners, handler key, argument
//!   contract key, enablement when-clauses, menu / keybinding / view
//!   references, activation reference count, route owner, capability, state,
//!   source owner), menu items, keybindings, unique when-clauses, configuration
//!   keys, views and activation events. Configuration rows reuse
//!   `ConfigurationModel::Derive` instead of re-parsing the manifest.
//! - `Findings(&Model) -> Vec<Finding>`: the drift check. Unresolved menu or
//!   keybinding commands, `onCommand:` activation targets and view containers
//!   are reported as `Warning` findings; `Error` findings fail the stage.
//! - `Render_Rust(&Model)` / `Render_TypeScript(&Model)`: deterministic typed
//!   registries with a provenance header, schema tag and digest. No JSON
//!   artifact is emitted for consumers. The Rust artifact also emits the typed
//!   command gateway: `Contribution_Command_Of` (binary search over the sorted
//!   descriptor rows), `Contribution_Gateway_Index` (in-memory `BTreeMap` view
//!   built from the typed rows), `Contribution_Gateway_Routed` (route-backed
//!   descriptors a composition may register), `Contribution_Gateway_Relay_IDs`
//!   (`_workbench.*` descriptors whose handler key is `Relay`),
//!   `Contribution_Gateway_Arguments` (the argument contract key validated
//!   before a native handler runs) and the per-command menu / keybinding / view
//!   / enablement accessors. The TypeScript artifact emits the same rows and
//!   helpers over a `ReadonlyMap` index.
//! - `Write(RustDir, TypeScriptDir, FactsDir, StorePath, &Contributions)`:
//!   reads the typed `Command`/`Menu`/`Keybinding` rows from the shared redb
//!   store at `StorePath` (no staged JSON fact tables), derives once, writes
//!   both typed artifacts only when their bytes changed, and returns 1.
//!   `FactsDir` is kept for existing call sites and is unused.
//! - `Check(...)`: re-derives from the same typed store rows and refuses a
//!   stale Rust or TypeScript artifact without writing anything.
//!
//! ## Limits
//!
//! - The projection owns transport and typed source emission; Mountain and Sky
//!   decide how to execute commands and render menus. It does not publish a new
//!   `LibraryStore::Derived::Kind`: no runtime redb registry is needed when the
//!   typed Rust/TS projection is compiled or imported directly, and
//!   configuration rows already reach `Kind::ConfigurationModel` through the
//!   sibling configuration stage. Publishing gateway rows into redb requires a
//!   dedicated `Store::Derived::Kind::CommandGateway` owned with `Kind`/`Codec`
//!   (handed to that owner, not edited here); the in-memory `BTreeMap` index is
//!   built from the typed rows.
//! - `Handler_Key` is the route handler name for a routed command, `Relay` for
//!   workbench-internal `_workbench.*` commands owned by Sky, and empty when no
//!   Mountain-side handler key exists (extension commands keep their existing
//!   proxy / renderer fallback). `Arguments` is the argument contract key
//!   validated before a native handler runs (the route handler key), empty when
//!   there is no local argument contract. `Enablement` is the unique sorted set
//!   of when-clause expressions attached to the command by menus and
//!   keybindings; `Views` are the views contributed by the command's manifest
//!   owners.
//! - Dynamic command expressions in menu/keybinding rows remain literal text;
//!   unresolved references are warnings, never guessed handlers.

/// Schema tag of the generated contribution registry.
pub const Schema:&str = "Land.ContributionRegistry/1";

/// Generated Rust file name inside the Rest generated configuration directory.
pub const Artifact_Name:&str = "ContributionRegistry.rs";

/// Generated TypeScript file name inside Sky's generated source directory.
pub const TypeScript_Name:&str = "ContributionRegistry.ts";

/// Repository-relative path of the generated Rust projection.
pub const Rust_Artifact_Path:&str =
	"Element/Rest/Configuration/Generated/ContributionRegistry.rs";

/// Repository-relative path of the generated TypeScript projection.
pub const TypeScript_Artifact_Path:&str =
	"Element/Sky/Source/Generated/ContributionRegistry.ts";

/// Repository-relative path of the upstream fact folded by the projection;
/// command, menu and keybinding rows come from the shared knowledge store.
pub const Source_Path:&str = "Element/Rest/Generated/Fact/contributions.json";

/// Provenance stamped into the model and both generated headers.
pub const Derived_Provenance:&str =
	"Rest.Fact.Upstream.Contribution.Projection";

/// One command gateway descriptor row: id, handler key, argument contract,
/// enablement, contribution references and source owner.
#[derive(
	Clone, Debug, Default, PartialEq, Eq, PartialOrd, Ord, serde::Serialize,
)]
pub struct Command {
	pub ID:String,

	pub Side:String,

	pub Derivation:String,

	/// Handler key that serves the command: the route handler name, `Relay`
	/// for workbench-internal `_workbench.*` commands owned by Sky, or empty
	/// when no Mountain-side handler key exists.
	pub Handler_Key:String,

	/// Argument contract key validated before a native handler runs; equals
	/// the route handler key and is empty when there is no local contract.
	pub Arguments:String,

	/// Whether a `Store::Contract::Route` row backs the command.
	pub Routed:bool,

	pub Owner:String,

	pub Capability:String,

	pub State:String,

	/// Primary source owner: first manifest owner, else route owner, else
	/// `source` for source-scanned commands.
	pub Source_Owner:String,

	pub Modules:Vec<String>,

	pub Manifest_Owners:Vec<String>,

	/// Unique sorted when-clause expressions attached by menus and
	/// keybindings referencing the command.
	pub Enablement:Vec<String>,

	/// Indices into `CONTRIBUTION_MENUS` for menus referencing the command.
	pub Menus:Vec<usize>,

	/// Indices into `CONTRIBUTION_KEYBINDINGS` for keybindings referencing the
	/// command.
	pub Keybindings:Vec<usize>,

	/// Indices into `CONTRIBUTION_VIEWS` for views contributed by the
	/// command's manifest owners.
	pub Views:Vec<usize>,

	pub Menu_Count:usize,

	pub Keybinding_Count:usize,

	pub Activation_Count:usize,
}

/// One menu item from a built-in extension manifest or the source scan.
#[derive(
	Clone, Debug, Default, PartialEq, Eq, PartialOrd, Ord, serde::Serialize,
)]
pub struct Menu {
	pub Menu:String,

	pub Command:String,

	pub Group:String,

	pub When:String,

	pub Owner:String,

	pub Module:String,

	pub Line:u64,
}

/// One keybinding from a built-in extension manifest or the source scan.
#[derive(
	Clone, Debug, Default, PartialEq, Eq, PartialOrd, Ord, serde::Serialize,
)]
pub struct Keybinding {
	pub Command:String,

	pub Key:String,

	pub When:String,

	pub Platform:String,

	pub Owner:String,

	pub Module:String,

	pub Line:u64,
}

/// One unique when-clause with the kind and subject that use it.
#[derive(
	Clone, Debug, Default, PartialEq, Eq, PartialOrd, Ord, serde::Serialize,
)]
pub struct When_Clause {
	pub Expression:String,

	pub Kind:String,

	pub Subject:String,

	pub Owner:String,
}

/// One configuration key projected from the existing configuration model.
#[derive(
	Clone, Debug, Default, PartialEq, Eq, PartialOrd, Ord, serde::Serialize,
)]
pub struct Configuration {
	pub Key:String,

	pub Type:String,

	pub Scope:String,

	pub Extension:String,

	pub Source:String,

	pub Has_Default:bool,
}

/// One view declaration from a manifest or the source scan.
#[derive(
	Clone, Debug, Default, PartialEq, Eq, PartialOrd, Ord, serde::Serialize,
)]
pub struct View {
	pub ID:String,

	pub Container:String,

	pub Name:String,

	pub When:String,

	pub Owner:String,

	pub Module:String,

	pub Line:u64,
}

/// One activation event declared by a built-in extension manifest.
#[derive(
	Clone, Debug, Default, PartialEq, Eq, PartialOrd, Ord, serde::Serialize,
)]
pub struct Activation {
	pub Event:String,

	pub Owner:String,
}

/// One typed `Store::Contract::Route` row supplied to the pure derivation.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Route_Row {
	pub Command:String,

	pub Handler:String,

	pub Owner:String,

	pub Capability:String,

	pub State:String,
}

/// The typed contribution registry derived from the existing facts.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Model {
	pub Schema:String,

	pub Digest:String,

	pub Commands:Vec<Command>,

	pub Menus:Vec<Menu>,

	pub Keybindings:Vec<Keybinding>,

	pub When_Clauses:Vec<When_Clause>,

	pub Configurations:Vec<Configuration>,

	pub Views:Vec<View>,

	pub Activations:Vec<Activation>,

	pub Findings:Vec<Finding>,
}

fn Text(Value:&Value, Key:&str) -> String {
	Value.get(Key).and_then(Value::as_str).unwrap_or("").to_string()
}

fn Line(Value:&Value) -> u64 {
	Value.get("Line").and_then(Value::as_u64).unwrap_or(0)
}

fn Push(
	Findings:&mut Vec<Finding>,

	Severity:&str,

	Code:&str,

	Message:String,

	Subject:Option<String>,
) {
	Findings.push(Finding {
		Severity:Severity.to_string(),

		Code:Code.to_string(),

		Message,

		Subject,
	});
}

fn Command_Entry<'A>(
	Commands:&'A mut BTreeMap<String, Command>,

	ID:&str,
) -> &'A mut Command {
	Commands
		.entry(ID.to_string())
		.or_insert_with(|| Command { ID:ID.to_string(), ..Command::default() })
}

/// Fold the contribution fact, scanned fact tables and route rows into one
/// typed model. Pure: no file system or store access.
pub fn Derive(
	Contributions:&Value,

	Commands_Fact:&Value,

	Menus_Fact:&Value,

	Keybindings_Fact:&Value,

	Routes:&[Route_Row],
) -> Result<Model, String> {
	let Fact_Schema = Text(Contributions, "Schema");

	if Fact_Schema != "Land.VSCodeContributions/1" {
		return Err(format!(
			"contribution projection fact has schema `{Fact_Schema}`, expected `Land.VSCodeContributions/1`; run `Rest Fact`"
		));
	}

	let mut Findings:Vec<Finding> = Vec::new();

	let mut Command_Map:BTreeMap<String, Command> = BTreeMap::new();

	for Row in Commands_Fact.as_array().map(Vec::as_slice).unwrap_or(&[]) {
		let ID = Text(Row, "ID");

		if ID.is_empty() {
			continue;
		}

		let Entry = Command_Entry(&mut Command_Map, &ID);

		let Module = Text(Row, "Module");

		if !Module.is_empty() && !Entry.Modules.contains(&Module) {
			Entry.Modules.push(Module);
		}

		let Side = Text(Row, "Side");

		if !Side.is_empty() && Entry.Side.is_empty() {
			Entry.Side = Side;
		}

		let Derivation = Text(Row, "Derivation");

		if !Derivation.is_empty() && Entry.Derivation.is_empty() {
			Entry.Derivation = Derivation;
		}
	}

	let mut Menus:Vec<Menu> = Vec::new();

	let mut Keybindings:Vec<Keybinding> = Vec::new();

	let mut Views:Vec<View> = Vec::new();

	let mut Activations:Vec<Activation> = Vec::new();

	let mut View_Containers:BTreeSet<String> = BTreeSet::new();

	for Extension in Contributions
		.get("Extensions")
		.and_then(Value::as_array)
		.map(Vec::as_slice)
		.unwrap_or(&[])
	{
		let Owner = Text(Extension, "ID");

		for Container in Extension
			.get("ViewContainers")
			.and_then(Value::as_array)
			.map(Vec::as_slice)
			.unwrap_or(&[])
		{
			let ID = Text(Container, "ID");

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
					let Named = Text(Raw, "Command");

					if Named.is_empty() { Text(Raw, "ID") } else { Named }
				},
			};

			if ID.is_empty() {
				continue;
			}

			let Entry = Command_Entry(&mut Command_Map, &ID);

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
			let Command = Text(Raw, "Command");

			if Command.is_empty() {
				continue;
			}

			Menus.push(Menu {
				Menu:Text(Raw, "Menu"),

				Command,

				Group:Text(Raw, "Group"),

				When:Text(Raw, "When"),

				Owner:Owner.clone(),

				Module:String::new(),

				Line:0,
			});
		}

		for Raw in Extension
			.get("Keybindings")
			.and_then(Value::as_array)
			.map(Vec::as_slice)
			.unwrap_or(&[])
		{
			let Command = Text(Raw, "Command");

			if Command.is_empty() {
				continue;
			}

			Keybindings.push(Keybinding {
				Command,

				Key:Text(Raw, "Key"),

				When:Text(Raw, "When"),

				Platform:Text(Raw, "Platform"),

				Owner:Owner.clone(),

				Module:String::new(),

				Line:0,
			});
		}

		for Raw in Extension
			.get("Views")
			.and_then(Value::as_array)
			.map(Vec::as_slice)
			.unwrap_or(&[])
		{
			let ID = Text(Raw, "ID");

			if ID.is_empty() {
				continue;
			}

			Views.push(View {
				ID,

				Container:Text(Raw, "Container"),

				Name:Text(Raw, "Name"),

				When:Text(Raw, "When"),

				Owner:Owner.clone(),

				Module:String::new(),

				Line:0,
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
				Activations.push(Activation { Event, Owner:Owner.clone() });
			}
		}
	}

	for Row in Menus_Fact.as_array().map(Vec::as_slice).unwrap_or(&[]) {
		let Command = Text(Row, "Command");

		if Command.is_empty() {
			continue;
		}

		Menus.push(Menu {
			Menu:Text(Row, "Menu"),

			Command,

			Group:Text(Row, "Group"),

			When:Text(Row, "When"),

			Owner:String::new(),

			Module:Text(Row, "Module"),

			Line:Line(Row),
		});
	}

	for Row in Keybindings_Fact.as_array().map(Vec::as_slice).unwrap_or(&[]) {
		let Command = Text(Row, "Command");

		if Command.is_empty() {
			continue;
		}

		Keybindings.push(Keybinding {
			Command,

			Key:Text(Row, "Key"),

			When:Text(Row, "When"),

			Platform:Text(Row, "Platform"),

			Owner:String::new(),

			Module:Text(Row, "Module"),

			Line:Line(Row),
		});
	}

	for Row in Contributions
		.get("Views")
		.and_then(Value::as_array)
		.map(Vec::as_slice)
		.unwrap_or(&[])
	{
		let ID = Text(Row, "ID");

		if ID.is_empty() {
			continue;
		}

		Views.push(View {
			ID,

			Container:String::new(),

			Name:String::new(),

			When:String::new(),

			Owner:String::new(),

			Module:Text(Row, "Module"),

			Line:Line(Row),
		});
	}

	for Row in Contributions
		.get("ViewContainers")
		.and_then(Value::as_array)
		.map(Vec::as_slice)
		.unwrap_or(&[])
	{
		let ID = Text(Row, "ID");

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

		let Entry = Command_Entry(&mut Command_Map, &Route.Command);

		Entry.Handler_Key = Route.Handler.clone();

		Entry.Arguments = Route.Handler.clone();

		Entry.Routed = true;

		Entry.Owner = Route.Owner.clone();

		Entry.Capability = Route.Capability.clone();

		Entry.State = Route.State.clone();
	}

	let mut Menu_Counts:BTreeMap<String, usize> = BTreeMap::new();

	for Row in &Menus {
		*Menu_Counts.entry(Row.Command.clone()).or_insert(0) += 1;
	}

	let mut Keybinding_Counts:BTreeMap<String, usize> = BTreeMap::new();

	for Row in &Keybindings {
		*Keybinding_Counts.entry(Row.Command.clone()).or_insert(0) += 1;
	}

	let mut Activation_Counts:BTreeMap<String, usize> = BTreeMap::new();

	for Row in &Activations {
		if let Some(ID) = Row.Event.strip_prefix("onCommand:") {
			*Activation_Counts.entry(ID.to_string()).or_insert(0) += 1;
		}
	}

	let mut Commands:Vec<Command> = Command_Map.into_values().collect();

	let mut Menu_Indices:BTreeMap<String, Vec<usize>> = BTreeMap::new();

	for (Index, Row) in Menus.iter().enumerate() {
		Menu_Indices.entry(Row.Command.clone()).or_default().push(Index);
	}

	let mut Keybinding_Indices:BTreeMap<String, Vec<usize>> = BTreeMap::new();

	for (Index, Row) in Keybindings.iter().enumerate() {
		Keybinding_Indices.entry(Row.Command.clone()).or_default().push(Index);
	}

	let mut Enablement:BTreeMap<String, BTreeSet<String>> = BTreeMap::new();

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

	let mut View_Indices:BTreeMap<String, Vec<usize>> = BTreeMap::new();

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
		} else if !Row.Owner.is_empty() {
			Row.Source_Owner = Row.Owner.clone();
		} else if !Row.Modules.is_empty() {
			Row.Source_Owner = String::from("source");
		}

		Row.Enablement = Enablement
			.get(&Row.ID)
			.map(|Set| Set.iter().cloned().collect())
			.unwrap_or_default();

		Row.Menus = Menu_Indices.get(&Row.ID).cloned().unwrap_or_default();

		Row.Keybindings =
			Keybinding_Indices.get(&Row.ID).cloned().unwrap_or_default();

		let mut View_List:BTreeSet<usize> = BTreeSet::new();

		for Owner in &Row.Manifest_Owners {
			if let Some(Indices) = View_Indices.get(Owner) {
				View_List.extend(Indices.iter().copied());
			}
		}

		Row.Views = View_List.into_iter().collect();
	}

	Commands.sort();

	let Configuration_Model = super::ConfigurationModel::Derive(Contributions)?;

	let Configurations:Vec<Configuration> = Configuration_Model
		.Properties
		.iter()
		.map(|Each| {
			Configuration {
				Key:Each.Key.clone(),

				Type:Each.Type.clone(),

				Scope:Each.Scope.clone(),

				Extension:Each.Extension.clone(),

				Source:Each.Source.clone(),

				Has_Default:Each.Default.is_some(),
			}
		})
		.collect();

	let mut When_Clauses:Vec<When_Clause> = Vec::new();

	for Row in &Menus {
		if !Row.When.is_empty() {
			When_Clauses.push(When_Clause {
				Expression:Row.When.clone(),

				Kind:String::from("menu"),

				Subject:Row.Command.clone(),

				Owner:Row.Owner.clone(),
			});
		}
	}

	for Row in &Keybindings {
		if !Row.When.is_empty() {
			When_Clauses.push(When_Clause {
				Expression:Row.When.clone(),

				Kind:String::from("keybinding"),

				Subject:Row.Command.clone(),

				Owner:Row.Owner.clone(),
			});
		}
	}

	for Row in &Views {
		if !Row.When.is_empty() {
			When_Clauses.push(When_Clause {
				Expression:Row.When.clone(),

				Kind:String::from("view"),

				Subject:Row.ID.clone(),

				Owner:Row.Owner.clone(),
			});
		}
	}

	When_Clauses.sort();

	When_Clauses.dedup();

	let Known_Commands:BTreeSet<&str> =
		Commands.iter().map(|Each| Each.ID.as_str()).collect();

	for Row in &Menus {
		if !Row.Command.is_empty()
			&& !Known_Commands.contains(Row.Command.as_str())
		{
			Push(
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
			Push(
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
				Push(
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
			Push(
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

	let mut Model = Model {
		Schema:String::from(Schema),

		Digest:String::new(),

		Commands,

		Menus,

		Keybindings,

		When_Clauses,

		Configurations,

		Views,

		Activations,

		Findings,
	};

	Model.Digest = Hosted::Digest::Bytes::Fn(Canonical(&Model).as_bytes());

	Ok(Model)
}

fn Escape(Text:&str) -> String {
	Text.replace('\\', "\\\\")
		.replace('\t', "\\t")
		.replace('\n', "\\n")
		.replace('\r', "\\r")
}

fn Join_Indices(Items:&[usize]) -> String {
	Items.iter().map(usize::to_string).collect::<Vec<_>>().join(",")
}

/// Canonical text hashed into `Model.Digest`; deterministic and
/// language-neutral.
pub fn Canonical(Model:&Model) -> String {
	let mut Out = String::new();

	let _ = writeln!(Out, "schema\t{}", Model.Schema);

	for Row in &Model.Commands {
		let _ = writeln!(
			Out,
			"command\t{}\t{}\t{}\t{}\t{}\t{}\t{}\t{}\t{}\t{}\t{}\t{}\t{}\t{}\t{}\t{}\t{}\t{}",
			Escape(&Row.ID),
			Escape(&Row.Side),
			Escape(&Row.Derivation),
			Escape(&Row.Handler_Key),
			Escape(&Row.Arguments),
			Escape(&Row.Owner),
			Escape(&Row.Capability),
			Escape(&Row.State),
			Escape(&Row.Source_Owner),
			Escape(&Row.Modules.join(",")),
			Escape(&Row.Manifest_Owners.join(",")),
			Escape(&Row.Enablement.join(",")),
			Join_Indices(&Row.Menus),
			Join_Indices(&Row.Keybindings),
			Join_Indices(&Row.Views),
			Row.Menu_Count,
			Row.Keybinding_Count,
			Row.Activation_Count
		);
	}

	for Row in &Model.Menus {
		let _ = writeln!(
			Out,
			"menu\t{}\t{}\t{}\t{}\t{}\t{}\t{}",
			Escape(&Row.Menu),
			Escape(&Row.Command),
			Escape(&Row.Group),
			Escape(&Row.When),
			Escape(&Row.Owner),
			Escape(&Row.Module),
			Row.Line
		);
	}

	for Row in &Model.Keybindings {
		let _ = writeln!(
			Out,
			"keybinding\t{}\t{}\t{}\t{}\t{}\t{}\t{}",
			Escape(&Row.Command),
			Escape(&Row.Key),
			Escape(&Row.When),
			Escape(&Row.Platform),
			Escape(&Row.Owner),
			Escape(&Row.Module),
			Row.Line
		);
	}

	for Row in &Model.When_Clauses {
		let _ = writeln!(
			Out,
			"when\t{}\t{}\t{}\t{}",
			Escape(&Row.Expression),
			Escape(&Row.Kind),
			Escape(&Row.Subject),
			Escape(&Row.Owner)
		);
	}

	for Row in &Model.Configurations {
		let _ = writeln!(
			Out,
			"configuration\t{}\t{}\t{}\t{}\t{}\t{}",
			Escape(&Row.Key),
			Escape(&Row.Type),
			Escape(&Row.Scope),
			Escape(&Row.Extension),
			Escape(&Row.Source),
			Row.Has_Default
		);
	}

	for Row in &Model.Views {
		let _ = writeln!(
			Out,
			"view\t{}\t{}\t{}\t{}\t{}\t{}\t{}",
			Escape(&Row.ID),
			Escape(&Row.Container),
			Escape(&Row.Name),
			Escape(&Row.When),
			Escape(&Row.Owner),
			Escape(&Row.Module),
			Row.Line
		);
	}

	for Row in &Model.Activations {
		let _ = writeln!(
			Out,
			"activation\t{}\t{}",
			Escape(&Row.Event),
			Escape(&Row.Owner)
		);
	}

	Out
}

fn Rust_Str(Text:&str) -> String { format!("{:?}", Text) }

fn Rust_Slice(Items:&[String]) -> String {
	let Joined =
		Items.iter().map(|Each| Rust_Str(Each)).collect::<Vec<_>>().join(", ");

	format!("&[{Joined}]")
}

fn Rust_Index_Slice(Items:&[usize]) -> String {
	let Joined =
		Items.iter().map(usize::to_string).collect::<Vec<_>>().join(", ");

	format!("&[{Joined}]")
}

fn Render_Header(Out:&mut String, Language:&str, Model:&Model) {
	let _ = writeln!(
		Out,
		"// Generated by Rest Fact from {} and Target/Knowledge.redb routes; do not edit.",
		Source_Path
	);

	let _ = writeln!(Out, "// Language: {Language}");

	let _ = writeln!(Out, "// Schema: {}", Model.Schema);

	let _ = writeln!(Out, "// Digest: {}", Model.Digest);

	let _ = writeln!(Out, "// Generator: {Derived_Provenance}");

	let _ =
		writeln!(Out, "// Regenerate: cargo run -q -p Rest -- Inspect Fact");

	let _ = writeln!(Out, "//");

	let _ = writeln!(Out, "// ## Contract");

	let _ = writeln!(Out, "//");

	let _ = writeln!(
		Out,
		"// - One typed projection of commands, menus, keybindings, when-clauses, configuration, views and activation events."
	);

	let _ = writeln!(
		Out,
		"// - `DIGEST` hashes the canonical typed rows; a drift check compares rendered bytes with this file."
	);

	let _ = writeln!(Out, "// - `MUST NOT` be edited by hand.");

	let _ = writeln!(Out, "//");

	let _ = writeln!(Out, "// ## Limits");

	let _ = writeln!(Out, "//");

	let _ = writeln!(
		Out,
		"// - Findings: {} warnings, {} errors (not embedded as row data).",
		Model.Findings.iter().filter(|Each| Each.Severity == "Warning").count(),
		Model.Findings.iter().filter(|Each| Each.Severity == "Error").count()
	);

	let _ = writeln!(Out);
}

/// Render the generated Rust contribution registry.
pub fn Render_Rust(Model:&Model) -> String {
	let mut Out = String::new();

	Render_Header(&mut Out, "Rust", Model);

	let _ = writeln!(
		Out,
		"/// Schema tag of the generated contribution registry.\npub const CONTRIBUTION_SCHEMA:&str = {};",
		Rust_Str(&Model.Schema)
	);

	let _ = writeln!(
		Out,
		"/// SHA-256 of the canonical typed contribution model.\npub const CONTRIBUTION_DIGEST:&str = {};",
		Rust_Str(&Model.Digest)
	);

	let _ = writeln!(
		Out,
		"/// Repository-relative upstream facts folded by the projection.\npub const CONTRIBUTION_SOURCE:&str = {};",
		Rust_Str(Source_Path)
	);

	let _ = writeln!(
		Out,
		"/// Number of commands in `CONTRIBUTION_COMMANDS`.\npub const CONTRIBUTION_COMMAND_COUNT:usize = {};",
		Model.Commands.len()
	);

	let _ = writeln!(
		Out,
		"/// Number of menu items in `CONTRIBUTION_MENUS`.\npub const CONTRIBUTION_MENU_COUNT:usize = {};",
		Model.Menus.len()
	);

	let _ = writeln!(
		Out,
		"/// Number of keybindings in `CONTRIBUTION_KEYBINDINGS`.\npub const CONTRIBUTION_KEYBINDING_COUNT:usize = {};",
		Model.Keybindings.len()
	);

	let _ = writeln!(
		Out,
		"/// Number of unique when-clauses in `CONTRIBUTION_WHEN_CLAUSES`.\npub const CONTRIBUTION_WHEN_CLAUSE_COUNT:usize = {};",
		Model.When_Clauses.len()
	);

	let _ = writeln!(
		Out,
		"/// Number of configuration keys in `CONTRIBUTION_CONFIGURATIONS`.\npub const CONTRIBUTION_CONFIGURATION_COUNT:usize = {};",
		Model.Configurations.len()
	);

	let _ = writeln!(
		Out,
		"/// Number of views in `CONTRIBUTION_VIEWS`.\npub const CONTRIBUTION_VIEW_COUNT:usize = {};",
		Model.Views.len()
	);

	let _ = writeln!(
		Out,
		"/// Number of activation events in `CONTRIBUTION_ACTIVATIONS`.\npub const CONTRIBUTION_ACTIVATION_COUNT:usize = {};",
		Model.Activations.len()
	);

	let _ = writeln!(
		Out,
		"\n/// One command gateway descriptor row: id, handler key, argument contract, enablement, contribution references and source owner.\n#[derive(Clone, Copy, Debug, PartialEq, Eq)]\npub struct ContributionCommand {{\n\tpub ID:&'static str,\n\tpub Side:&'static str,\n\tpub Derivation:&'static str,\n\tpub Handler_Key:&'static str,\n\tpub Arguments:&'static str,\n\tpub Routed:bool,\n\tpub Owner:&'static str,\n\tpub Capability:&'static str,\n\tpub State:&'static str,\n\tpub Source_Owner:&'static str,\n\tpub Modules:&'static [&'static str],\n\tpub Manifest_Owners:&'static [&'static str],\n\tpub Enablement:&'static [&'static str],\n\tpub Menus:&'static [usize],\n\tpub Keybindings:&'static [usize],\n\tpub Views:&'static [usize],\n\tpub Menu_Count:usize,\n\tpub Keybinding_Count:usize,\n\tpub Activation_Count:usize,\n}}\n"
	);

	let _ = writeln!(
		Out,
		"/// Commands sorted by ID.\npub const CONTRIBUTION_COMMANDS:&[ContributionCommand] = &["
	);

	for Row in &Model.Commands {
		let _ = writeln!(
			Out,
			"\tContributionCommand {{ ID:{}, Side:{}, Derivation:{}, Handler_Key:{}, Arguments:{}, Routed:{}, Owner:{}, Capability:{}, State:{}, Source_Owner:{}, Modules:{}, Manifest_Owners:{}, Enablement:{}, Menus:{}, Keybindings:{}, Views:{}, Menu_Count:{}, Keybinding_Count:{}, Activation_Count:{} }},",
			Rust_Str(&Row.ID),
			Rust_Str(&Row.Side),
			Rust_Str(&Row.Derivation),
			Rust_Str(&Row.Handler_Key),
			Rust_Str(&Row.Arguments),
			Row.Routed,
			Rust_Str(&Row.Owner),
			Rust_Str(&Row.Capability),
			Rust_Str(&Row.State),
			Rust_Str(&Row.Source_Owner),
			Rust_Slice(&Row.Modules),
			Rust_Slice(&Row.Manifest_Owners),
			Rust_Slice(&Row.Enablement),
			Rust_Index_Slice(&Row.Menus),
			Rust_Index_Slice(&Row.Keybindings),
			Rust_Index_Slice(&Row.Views),
			Row.Menu_Count,
			Row.Keybinding_Count,
			Row.Activation_Count
		);
	}

	let _ = writeln!(Out, "];\n");

	let _ = writeln!(
		Out,
		"/// One menu item from a built-in extension manifest or the source scan.\n#[derive(Clone, Copy, Debug, PartialEq, Eq)]\npub struct ContributionMenu {{\n\tpub Menu:&'static str,\n\tpub Command:&'static str,\n\tpub Group:&'static str,\n\tpub When:&'static str,\n\tpub Owner:&'static str,\n\tpub Module:&'static str,\n\tpub Line:u64,\n}}\n"
	);

	let _ = writeln!(
		Out,
		"/// Menu items sorted by command, menu, when-clause, group, owner, module and line.\npub const CONTRIBUTION_MENUS:&[ContributionMenu] = &["
	);

	for Row in &Model.Menus {
		let _ = writeln!(
			Out,
			"\tContributionMenu {{ Menu:{}, Command:{}, Group:{}, When:{}, Owner:{}, Module:{}, Line:{} }},",
			Rust_Str(&Row.Menu),
			Rust_Str(&Row.Command),
			Rust_Str(&Row.Group),
			Rust_Str(&Row.When),
			Rust_Str(&Row.Owner),
			Rust_Str(&Row.Module),
			Row.Line
		);
	}

	let _ = writeln!(Out, "];\n");

	let _ = writeln!(
		Out,
		"/// One keybinding from a built-in extension manifest or the source scan.\n#[derive(Clone, Copy, Debug, PartialEq, Eq)]\npub struct ContributionKeybinding {{\n\tpub Command:&'static str,\n\tpub Key:&'static str,\n\tpub When:&'static str,\n\tpub Platform:&'static str,\n\tpub Owner:&'static str,\n\tpub Module:&'static str,\n\tpub Line:u64,\n}}\n"
	);

	let _ = writeln!(
		Out,
		"/// Keybindings sorted by command, key, when-clause, platform, owner, module and line.\npub const CONTRIBUTION_KEYBINDINGS:&[ContributionKeybinding] = &["
	);

	for Row in &Model.Keybindings {
		let _ = writeln!(
			Out,
			"\tContributionKeybinding {{ Command:{}, Key:{}, When:{}, Platform:{}, Owner:{}, Module:{}, Line:{} }},",
			Rust_Str(&Row.Command),
			Rust_Str(&Row.Key),
			Rust_Str(&Row.When),
			Rust_Str(&Row.Platform),
			Rust_Str(&Row.Owner),
			Rust_Str(&Row.Module),
			Row.Line
		);
	}

	let _ = writeln!(Out, "];\n");

	let _ = writeln!(
		Out,
		"/// One unique when-clause with the kind and subject that use it.\n#[derive(Clone, Copy, Debug, PartialEq, Eq)]\npub struct ContributionWhenClause {{\n\tpub Expression:&'static str,\n\tpub Kind:&'static str,\n\tpub Subject:&'static str,\n\tpub Owner:&'static str,\n}}\n"
	);

	let _ = writeln!(
		Out,
		"/// Unique when-clauses sorted by expression, kind, subject and owner.\npub const CONTRIBUTION_WHEN_CLAUSES:&[ContributionWhenClause] = &["
	);

	for Row in &Model.When_Clauses {
		let _ = writeln!(
			Out,
			"\tContributionWhenClause {{ Expression:{}, Kind:{}, Subject:{}, Owner:{} }},",
			Rust_Str(&Row.Expression),
			Rust_Str(&Row.Kind),
			Rust_Str(&Row.Subject),
			Rust_Str(&Row.Owner)
		);
	}

	let _ = writeln!(Out, "];\n");

	let _ = writeln!(
		Out,
		"/// One configuration key projected from the existing configuration model.\n#[derive(Clone, Copy, Debug, PartialEq, Eq)]\npub struct ContributionConfiguration {{\n\tpub Key:&'static str,\n\tpub Type:&'static str,\n\tpub Scope:&'static str,\n\tpub Extension:&'static str,\n\tpub Source:&'static str,\n\tpub Has_Default:bool,\n}}\n"
	);

	let _ = writeln!(
		Out,
		"/// Configuration keys sorted by key.\npub const CONTRIBUTION_CONFIGURATIONS:&[ContributionConfiguration] = &["
	);

	for Row in &Model.Configurations {
		let _ = writeln!(
			Out,
			"\tContributionConfiguration {{ Key:{}, Type:{}, Scope:{}, Extension:{}, Source:{}, Has_Default:{} }},",
			Rust_Str(&Row.Key),
			Rust_Str(&Row.Type),
			Rust_Str(&Row.Scope),
			Rust_Str(&Row.Extension),
			Rust_Str(&Row.Source),
			Row.Has_Default
		);
	}

	let _ = writeln!(Out, "];\n");

	let _ = writeln!(
		Out,
		"/// One view declaration from a manifest or the source scan.\n#[derive(Clone, Copy, Debug, PartialEq, Eq)]\npub struct ContributionView {{\n\tpub ID:&'static str,\n\tpub Container:&'static str,\n\tpub Name:&'static str,\n\tpub When:&'static str,\n\tpub Owner:&'static str,\n\tpub Module:&'static str,\n\tpub Line:u64,\n}}\n"
	);

	let _ = writeln!(
		Out,
		"/// Views sorted by ID, container, name, when-clause, owner, module and line.\npub const CONTRIBUTION_VIEWS:&[ContributionView] = &["
	);

	for Row in &Model.Views {
		let _ = writeln!(
			Out,
			"\tContributionView {{ ID:{}, Container:{}, Name:{}, When:{}, Owner:{}, Module:{}, Line:{} }},",
			Rust_Str(&Row.ID),
			Rust_Str(&Row.Container),
			Rust_Str(&Row.Name),
			Rust_Str(&Row.When),
			Rust_Str(&Row.Owner),
			Rust_Str(&Row.Module),
			Row.Line
		);
	}

	let _ = writeln!(Out, "];\n");

	let _ = writeln!(
		Out,
		"/// One activation event declared by a built-in extension manifest.\n#[derive(Clone, Copy, Debug, PartialEq, Eq)]\npub struct ContributionActivation {{\n\tpub Event:&'static str,\n\tpub Owner:&'static str,\n}}\n"
	);

	let _ = writeln!(
		Out,
		"/// Activation events sorted by event then owner.\npub const CONTRIBUTION_ACTIVATIONS:&[ContributionActivation] = &["
	);

	for Row in &Model.Activations {
		let _ = writeln!(
			Out,
			"\tContributionActivation {{ Event:{}, Owner:{} }},",
			Rust_Str(&Row.Event),
			Rust_Str(&Row.Owner)
		);
	}

	let _ = writeln!(Out, "];\n");

	let _ = writeln!(
		Out,
		"/// Find one command gateway descriptor by its ID (binary search over the sorted rows).\npub fn Contribution_Command_Of(ID:&str) -> Option<&'static ContributionCommand> {{\n\tCONTRIBUTION_COMMANDS.binary_search_by(|Each| Each.ID.cmp(ID)).ok().map(|Index| &CONTRIBUTION_COMMANDS[Index])\n}}\n"
	);

	let _ = writeln!(
		Out,
		"/// In-memory BTreeMap view of the typed gateway rows keyed by command ID.\npub fn Contribution_Gateway_Index() -> std::collections::BTreeMap<&'static str, &'static ContributionCommand> {{\n\tCONTRIBUTION_COMMANDS.iter().map(|Each| (Each.ID, Each)).collect()\n}}\n"
	);

	let _ = writeln!(
		Out,
		"/// Route-backed gateway descriptors a composition may register (not `Refused`).\npub fn Contribution_Gateway_Routed() -> Vec<&'static ContributionCommand> {{\n\tCONTRIBUTION_COMMANDS.iter().filter(|Each| Each.Routed && Each.State != \"Refused\").collect()\n}}\n"
	);

	let _ = writeln!(
		Out,
		"/// Workbench-internal command IDs whose gateway handler key is `Relay`.\npub fn Contribution_Gateway_Relay_IDs() -> Vec<&'static str> {{\n\tCONTRIBUTION_COMMANDS.iter().filter(|Each| Each.Handler_Key == \"Relay\").map(|Each| Each.ID).collect()\n}}\n"
	);

	let _ = writeln!(
		Out,
		"/// Argument contract key validated before a native handler runs; empty when the command has no local contract.\npub fn Contribution_Gateway_Arguments(ID:&str) -> &'static str {{\n\tContribution_Command_Of(ID).map(|Each| Each.Arguments).unwrap_or(\"\")\n}}\n"
	);

	let _ = writeln!(
		Out,
		"/// Unique sorted when-clause expressions attached to a command by menus and keybindings.\npub fn Contribution_Command_Enablement(ID:&str) -> &'static [&'static str] {{\n\tContribution_Command_Of(ID).map(|Each| Each.Enablement).unwrap_or(&[])\n}}\n"
	);

	let _ = writeln!(
		Out,
		"/// Menu items referenced by a command gateway descriptor.\npub fn Contribution_Command_Menus(ID:&str) -> Vec<&'static ContributionMenu> {{\n\tContribution_Command_Of(ID).map(|Each| Each.Menus.iter().filter_map(|Index| CONTRIBUTION_MENUS.get(*Index)).collect()).unwrap_or_default()\n}}\n"
	);

	let _ = writeln!(
		Out,
		"/// Keybindings referenced by a command gateway descriptor.\npub fn Contribution_Command_Keybindings(ID:&str) -> Vec<&'static ContributionKeybinding> {{\n\tContribution_Command_Of(ID).map(|Each| Each.Keybindings.iter().filter_map(|Index| CONTRIBUTION_KEYBINDINGS.get(*Index)).collect()).unwrap_or_default()\n}}\n"
	);

	let _ = writeln!(
		Out,
		"/// Views contributed by the manifest owners of a command gateway descriptor.\npub fn Contribution_Command_Views(ID:&str) -> Vec<&'static ContributionView> {{\n\tContribution_Command_Of(ID).map(|Each| Each.Views.iter().filter_map(|Index| CONTRIBUTION_VIEWS.get(*Index)).collect()).unwrap_or_default()\n}}\n"
	);

	let _ = writeln!(
		Out,
		"/// Menu items registered for a command.\npub fn Contribution_Menus_For(Command:&str) -> Vec<&'static ContributionMenu> {{\n\tCONTRIBUTION_MENUS.iter().filter(|Each| Each.Command == Command).collect()\n}}\n"
	);

	let _ = writeln!(
		Out,
		"/// Keybindings registered for a command.\npub fn Contribution_Keybindings_For(Command:&str) -> Vec<&'static ContributionKeybinding> {{\n\tCONTRIBUTION_KEYBINDINGS.iter().filter(|Each| Each.Command == Command).collect()\n}}\n"
	);

	let _ = writeln!(
		Out,
		"/// When-clauses attached to a subject (command ID or view ID).\npub fn Contribution_When_Clauses_For(Subject:&str) -> Vec<&'static ContributionWhenClause> {{\n\tCONTRIBUTION_WHEN_CLAUSES.iter().filter(|Each| Each.Subject == Subject).collect()\n}}\n"
	);

	let _ = writeln!(
		Out,
		"/// Views declared inside a view container.\npub fn Contribution_Views_For(Container:&str) -> Vec<&'static ContributionView> {{\n\tCONTRIBUTION_VIEWS.iter().filter(|Each| Each.Container == Container).collect()\n}}"
	);

	Out
}

fn Json_Row<T:serde::Serialize>(Row:&T) -> String {
	serde_json::to_string(Row).unwrap_or_else(|_| String::from("null"))
}

fn Render_TypeScript_Array<T:serde::Serialize>(
	Out:&mut String,
	Name:&str,
	Row_Type:&str,
	Rows:&[T],
) {
	let _ = writeln!(Out, "export const {Name}: readonly {Row_Type}[] = [");

	for Row in Rows {
		let _ = writeln!(Out, "\t{},", Json_Row(Row));
	}

	let _ = writeln!(Out, "];\n");
}

/// Render the generated TypeScript contribution registry.
pub fn Render_TypeScript(Model:&Model) -> String {
	let mut Out = String::new();

	Render_Header(&mut Out, "TypeScript", Model);

	let _ = writeln!(
		Out,
		"export const CONTRIBUTION_SCHEMA = {};",
		Json_Row(&Model.Schema)
	);

	let _ = writeln!(
		Out,
		"export const CONTRIBUTION_DIGEST = {};",
		Json_Row(&Model.Digest)
	);

	let _ = writeln!(
		Out,
		"export const CONTRIBUTION_SOURCE = {};",
		Json_Row(&Source_Path)
	);

	let _ = writeln!(
		Out,
		"\nexport interface ContributionCommand_Row {{\n\treadonly ID: string;\n\treadonly Side: string;\n\treadonly Derivation: string;\n\treadonly Handler_Key: string;\n\treadonly Arguments: string;\n\treadonly Routed: boolean;\n\treadonly Owner: string;\n\treadonly Capability: string;\n\treadonly State: string;\n\treadonly Source_Owner: string;\n\treadonly Modules: readonly string[];\n\treadonly Manifest_Owners: readonly string[];\n\treadonly Enablement: readonly string[];\n\treadonly Menus: readonly number[];\n\treadonly Keybindings: readonly number[];\n\treadonly Views: readonly number[];\n\treadonly Menu_Count: number;\n\treadonly Keybinding_Count: number;\n\treadonly Activation_Count: number;\n}}\n"
	);

	Render_TypeScript_Array(
		&mut Out,
		"CONTRIBUTION_COMMANDS",
		"ContributionCommand_Row",
		&Model.Commands,
	);

	let _ = writeln!(
		Out,
		"export interface ContributionMenu_Row {{\n\treadonly Menu: string;\n\treadonly Command: string;\n\treadonly Group: string;\n\treadonly When: string;\n\treadonly Owner: string;\n\treadonly Module: string;\n\treadonly Line: number;\n}}\n"
	);

	Render_TypeScript_Array(
		&mut Out,
		"CONTRIBUTION_MENUS",
		"ContributionMenu_Row",
		&Model.Menus,
	);

	let _ = writeln!(
		Out,
		"export interface ContributionKeybinding_Row {{\n\treadonly Command: string;\n\treadonly Key: string;\n\treadonly When: string;\n\treadonly Platform: string;\n\treadonly Owner: string;\n\treadonly Module: string;\n\treadonly Line: number;\n}}\n"
	);

	Render_TypeScript_Array(
		&mut Out,
		"CONTRIBUTION_KEYBINDINGS",
		"ContributionKeybinding_Row",
		&Model.Keybindings,
	);

	let _ = writeln!(
		Out,
		"export interface ContributionWhenClause_Row {{\n\treadonly Expression: string;\n\treadonly Kind: string;\n\treadonly Subject: string;\n\treadonly Owner: string;\n}}\n"
	);

	Render_TypeScript_Array(
		&mut Out,
		"CONTRIBUTION_WHEN_CLAUSES",
		"ContributionWhenClause_Row",
		&Model.When_Clauses,
	);

	let _ = writeln!(
		Out,
		"export interface ContributionConfiguration_Row {{\n\treadonly Key: string;\n\treadonly Type: string;\n\treadonly Scope: string;\n\treadonly Extension: string;\n\treadonly Source: string;\n\treadonly Has_Default: boolean;\n}}\n"
	);

	Render_TypeScript_Array(
		&mut Out,
		"CONTRIBUTION_CONFIGURATIONS",
		"ContributionConfiguration_Row",
		&Model.Configurations,
	);

	let _ = writeln!(
		Out,
		"export interface ContributionView_Row {{\n\treadonly ID: string;\n\treadonly Container: string;\n\treadonly Name: string;\n\treadonly When: string;\n\treadonly Owner: string;\n\treadonly Module: string;\n\treadonly Line: number;\n}}\n"
	);

	Render_TypeScript_Array(
		&mut Out,
		"CONTRIBUTION_VIEWS",
		"ContributionView_Row",
		&Model.Views,
	);

	let _ = writeln!(
		Out,
		"export interface ContributionActivation_Row {{\n\treadonly Event: string;\n\treadonly Owner: string;\n}}\n"
	);

	Render_TypeScript_Array(
		&mut Out,
		"CONTRIBUTION_ACTIVATIONS",
		"ContributionActivation_Row",
		&Model.Activations,
	);

	let _ = writeln!(
		Out,
		"export const ContributionGatewayIndex: ReadonlyMap<string, ContributionCommand_Row> =\n\tnew Map(CONTRIBUTION_COMMANDS.map((Each): [string, ContributionCommand_Row] => [Each.ID, Each]));\n"
	);

	let _ = writeln!(
		Out,
		"export const ContributionCommandOf = (ID: string): ContributionCommand_Row | undefined =>\n\tContributionGatewayIndex.get(ID);\n"
	);

	let _ = writeln!(
		Out,
		"export const ContributionGatewayRouted = (): readonly ContributionCommand_Row[] =>\n\tCONTRIBUTION_COMMANDS.filter((Each) => Each.Routed && Each.State !== \"Refused\");\n"
	);

	let _ = writeln!(
		Out,
		"export const ContributionGatewayRelayIDs = (): readonly string[] =>\n\tCONTRIBUTION_COMMANDS.filter((Each) => Each.Handler_Key === \"Relay\").map((Each) => Each.ID);\n"
	);

	let _ = writeln!(
		Out,
		"export const ContributionGatewayArguments = (ID: string): string =>\n\tContributionCommandOf(ID)?.Arguments ?? \"\";\n"
	);

	let _ = writeln!(
		Out,
		"export const ContributionCommandEnablement = (ID: string): readonly string[] =>\n\tContributionCommandOf(ID)?.Enablement ?? [];\n"
	);

	let _ = writeln!(
		Out,
		"export const ContributionCommandMenus = (ID: string): readonly ContributionMenu_Row[] =>\n\t(ContributionCommandOf(ID)?.Menus ?? []).map((Index) => CONTRIBUTION_MENUS[Index]).filter((Each): Each is ContributionMenu_Row => Each !== undefined);\n"
	);

	let _ = writeln!(
		Out,
		"export const ContributionCommandKeybindings = (ID: string): readonly ContributionKeybinding_Row[] =>\n\t(ContributionCommandOf(ID)?.Keybindings ?? []).map((Index) => CONTRIBUTION_KEYBINDINGS[Index]).filter((Each): Each is ContributionKeybinding_Row => Each !== undefined);\n"
	);

	let _ = writeln!(
		Out,
		"export const ContributionCommandViews = (ID: string): readonly ContributionView_Row[] =>\n\t(ContributionCommandOf(ID)?.Views ?? []).map((Index) => CONTRIBUTION_VIEWS[Index]).filter((Each): Each is ContributionView_Row => Each !== undefined);\n"
	);

	let _ = writeln!(
		Out,
		"export const ContributionMenusFor = (Command: string): readonly ContributionMenu_Row[] =>\n\tCONTRIBUTION_MENUS.filter((Each) => Each.Command === Command);\n"
	);

	let _ = writeln!(
		Out,
		"export const ContributionKeybindingsFor = (Command: string): readonly ContributionKeybinding_Row[] =>\n\tCONTRIBUTION_KEYBINDINGS.filter((Each) => Each.Command === Command);\n"
	);

	let _ = writeln!(
		Out,
		"export const ContributionWhenClausesFor = (Subject: string): readonly ContributionWhenClause_Row[] =>\n\tCONTRIBUTION_WHEN_CLAUSES.filter((Each) => Each.Subject === Subject);\n"
	);

	let _ = writeln!(
		Out,
		"export const ContributionViewsFor = (Container: string): readonly ContributionView_Row[] =>\n\tCONTRIBUTION_VIEWS.filter((Each) => Each.Container === Container);"
	);

	Out
}

/// Read the typed route rows from the shared knowledge store; an absent or
/// unreadable store leaves route metadata empty rather than failing the fact
/// stage.
pub fn Read_Routes(StorePath:&Path) -> Vec<Route_Row> {
	match Store::Contract::Route::Read(StorePath) {
		Ok(Rows) => {
			Rows.into_iter()
				.map(|Each| {
					Route_Row {
						Command:Each.Command,

						Handler:Each.Handler,

						Owner:Each.Owner,

						Capability:Each.Capability,

						State:Each.State,
					}
				})
				.collect()
		},

		Err(_) => Vec::new(),
	}
}

fn Refuse_Errors(Model:&Model) -> Result<(), String> {
	if let Some(Error) =
		Model.Findings.iter().find(|Each| Each.Severity == "Error")
	{
		return Err(format!(
			"contribution projection finding {}: {}",
			Error.Code, Error.Message
		));
	}

	Ok(())
}

fn Write_Changed(Path:&Path, Text:&str) -> Result<(), String> {
	if let Some(Parent) = Path.parent() {
		std::fs::create_dir_all(Parent).map_err(|Why| {
			format!("contribution projection dir {}: {Why}", Parent.display())
		})?;
	}

	let Existing = std::fs::read_to_string(Path).unwrap_or_default();

	let Subject = Path.display().to_string();

	if Hosted::Derivation::Drift::Verify_Text(
		&Subject,
		&Existing,
		Text,
		"Rest Fact",
	)
	.is_some()
	{
		std::fs::write(Path, Text).map_err(|Why| {
			format!("contribution projection write {}: {Why}", Path.display())
		})?;
	}

	Ok(())
}

/// Derive once, refuse error findings, write the typed Rust and TypeScript
/// registries when their bytes changed, and return 1.
pub fn Write(
	RustDir:&Path,

	TypeScriptDir:&Path,

	_FactsDir:&Path,

	StorePath:&Path,

	Contributions:&Value,
) -> Result<usize, String> {
	let Commands_Fact = Value::Array(
		Store::Contract::Command::JSON_Rows(StorePath)
			.map_err(|Why| format!("commands fact: {Why}"))?,
	);

	let Menus_Fact = Value::Array(
		Store::Inventory::Menu::JSON_Rows(StorePath)
			.map_err(|Why| format!("menus fact: {Why}"))?,
	);

	let Keybindings_Fact = Value::Array(
		Store::Inventory::Keybinding::JSON_Rows(StorePath)
			.map_err(|Why| format!("keybindings fact: {Why}"))?,
	);

	let Routes = Read_Routes(StorePath);

	let Model = Derive(
		Contributions,
		&Commands_Fact,
		&Menus_Fact,
		&Keybindings_Fact,
		&Routes,
	)?;

	Refuse_Errors(&Model)?;

	Write_Changed(&RustDir.join(Artifact_Name), &Render_Rust(&Model))?;

	Write_Changed(
		&TypeScriptDir.join(TypeScript_Name),
		&Render_TypeScript(&Model),
	)?;

	Ok(1)
}

/// Re-derive from the same inputs and refuse a stale committed Rust or
/// TypeScript artifact without writing anything.
pub fn Check(
	_FactsDir:&Path,

	StorePath:&Path,

	Contributions:&Value,

	Rust_Committed:&str,

	TypeScript_Committed:&str,
) -> Result<(), String> {
	let Commands_Fact = Value::Array(
		Store::Contract::Command::JSON_Rows(StorePath)
			.map_err(|Why| format!("commands fact: {Why}"))?,
	);

	let Menus_Fact = Value::Array(
		Store::Inventory::Menu::JSON_Rows(StorePath)
			.map_err(|Why| format!("menus fact: {Why}"))?,
	);

	let Keybindings_Fact = Value::Array(
		Store::Inventory::Keybinding::JSON_Rows(StorePath)
			.map_err(|Why| format!("keybindings fact: {Why}"))?,
	);

	let Routes = Read_Routes(StorePath);

	let Model = Derive(
		Contributions,
		&Commands_Fact,
		&Menus_Fact,
		&Keybindings_Fact,
		&Routes,
	)?;

	Refuse_Errors(&Model)?;

	let Fresh_Rust = Render_Rust(&Model);

	if let Some(Finding) = Hosted::Derivation::Drift::Verify_Text(
		Rust_Artifact_Path,
		Rust_Committed,
		&Fresh_Rust,
		"Rest Fact",
	) {
		return Err(Finding.Detail);
	}

	let Fresh_TypeScript = Render_TypeScript(&Model);

	if let Some(Finding) = Hosted::Derivation::Drift::Verify_Text(
		TypeScript_Artifact_Path,
		TypeScript_Committed,
		&Fresh_TypeScript,
		"Rest Fact",
	) {
		return Err(Finding.Detail);
	}

	Ok(())
}

#[cfg(test)]
mod Tests {
	use super::*;

	fn Sample() -> Value {
		serde_json::json!({
			"Schema": "Land.VSCodeContributions/1",
			"Extensions": [
				{
					"ID": "publisher.sample",
					"ActivationEvents": ["onCommand:publisher.sample.run", "onView:sample.view"],
					"Commands": ["publisher.sample.run", "publisher.sample.onlyManifest"],
					"Menus": [
						{
							"Menu": "editor/context",
							"Command": "publisher.sample.run",
							"When": "resourceScheme == 'file'",
							"Group": "navigation"
						}
					],
					"Keybindings": [
						{
							"Command": "publisher.sample.run",
							"Key": "ctrl+shift+r",
							"When": "editorTextFocus",
							"Platform": ""
						}
					],
					"Views": [
						{
							"ID": "sample.view",
							"Container": "sample.container",
							"Name": "Sample",
							"When": "sample.enabled"
						}
					],
					"ViewContainers": [{ "ID": "sample.container" }],
					"Configurations": [
						{
							"Key": "sample.setting",
							"Type": "string",
							"Default": "hello",
							"Scope": "window",
							"Description": "Sample setting"
						}
					],
					"ConfigurationDefaults": []
				}
			],
			"Views": [],
			"ViewContainers": [],
			"ConfigurationKeys": []
		})
	}

	fn Sample_Commands() -> Value {
		serde_json::json!([
			{
				"ID": "publisher.sample.run",
				"Module": "vs/sample/run.ts",
				"Line": 10,
				"SourceSHA256": "00",
				"Side": "browser",
				"Derivation": "oxc:toAction"
			},
			{
				"ID": "publisher.sample.run",
				"Module": "vs/sample/other.ts",
				"Line": 20,
				"SourceSHA256": "11",
				"Side": "browser",
				"Derivation": "oxc:toAction"
			}
		])
	}

	fn Sample_Menus() -> Value {
		serde_json::json!([
			{
				"Command": "publisher.sample.run",
				"Group": "1_run",
				"When": "editorTextFocus",
				"Module": "vs/sample/run.ts",
				"Line": 30
			}
		])
	}

	fn Sample_Keybindings() -> Value {
		serde_json::json!([
			{
				"Command": "publisher.sample.run",
				"Key": "ctrl+shift+r",
				"When": "editorTextFocus",
				"Platform": "",
				"Module": "vs/sample/run.ts",
				"Line": 31
			}
		])
	}

	fn Sample_Routes() -> Vec<Route_Row> {
		vec![Route_Row {
			Command:String::from("publisher.sample.run"),

			Handler:String::from("RunSample"),

			Owner:String::from("Mountain"),

			Capability:String::new(),

			State:String::from("Routed"),
		}]
	}

	#[test]
	fn Folds_All_Contribution_Categories_And_Route_Metadata() {
		let Model = Derive(
			&Sample(),
			&Sample_Commands(),
			&Sample_Menus(),
			&Sample_Keybindings(),
			&Sample_Routes(),
		)
		.expect("derive projection");

		let Run = Model
			.Commands
			.iter()
			.find(|Each| Each.ID == "publisher.sample.run")
			.expect("manifest and source command");

		assert_eq!(Run.Side, "browser");

		assert_eq!(Run.Handler_Key, "RunSample");

		assert_eq!(Run.Arguments, "RunSample");

		assert!(Run.Routed);

		assert_eq!(Run.Owner, "Mountain");

		assert_eq!(Run.Source_Owner, "publisher.sample");

		assert_eq!(Run.Modules.len(), 2);

		assert_eq!(Run.Manifest_Owners, vec!["publisher.sample"]);

		assert_eq!(
			Run.Enablement,
			vec!["editorTextFocus", "resourceScheme == 'file'"]
		);

		assert_eq!(Run.Menus.len(), 2);

		assert!(Run.Menus.iter().all(|Index| {
			Model.Menus[*Index].Command == "publisher.sample.run"
		}));

		assert_eq!(Run.Keybindings.len(), 2);

		assert!(Run.Keybindings.iter().all(|Index| {
			Model.Keybindings[*Index].Command == "publisher.sample.run"
		}));

		assert_eq!(Run.Views.len(), 1);

		assert_eq!(Model.Views[Run.Views[0]].ID, "sample.view");

		assert_eq!(Run.Menu_Count, 2);

		assert_eq!(Run.Keybinding_Count, 2);

		assert_eq!(Run.Activation_Count, 1);

		assert!(
			Model
				.Commands
				.iter()
				.any(|Each| Each.ID == "publisher.sample.onlyManifest")
		);

		assert_eq!(Model.Configurations.len(), 1);

		assert!(Model.Configurations[0].Has_Default);

		assert_eq!(Model.Views.len(), 1);

		assert_eq!(Model.Activations.len(), 2);

		assert!(!Model.When_Clauses.is_empty());

		assert!(!Model.Digest.is_empty());

		assert!(Model.Findings.iter().all(|Each| Each.Severity == "Warning"));
	}

	#[test]
	fn Derives_Relay_Handler_Key_And_Source_Owner_Fallbacks() {
		let Commands = serde_json::json!([
			{
				"ID": "publisher.source.only",
				"Module": "vs/sample/source.ts",
				"Line": 1,
				"SourceSHA256": "22",
				"Side": "browser",
				"Derivation": "oxc:toAction"
			},
			{
				"ID": "_workbench.sample",
				"Module": "vs/sample/workbench.ts",
				"Line": 2,
				"SourceSHA256": "33",
				"Side": "browser",
				"Derivation": "oxc:toAction"
			}
		]);

		let Model = Derive(
			&Sample(),
			&Commands,
			&Value::Array(Vec::new()),
			&Value::Array(Vec::new()),
			&[],
		)
		.expect("derive projection");

		let Source = Model
			.Commands
			.iter()
			.find(|Each| Each.ID == "publisher.source.only")
			.expect("source command");

		assert_eq!(Source.Handler_Key, "");

		assert_eq!(Source.Arguments, "");

		assert!(!Source.Routed);

		assert_eq!(Source.Source_Owner, "source");

		let Workbench = Model
			.Commands
			.iter()
			.find(|Each| Each.ID == "_workbench.sample")
			.expect("workbench command");

		assert_eq!(Workbench.Handler_Key, "Relay");

		assert_eq!(Workbench.Arguments, "");

		assert!(!Workbench.Routed);
	}

	#[test]
	fn Reports_Unresolved_References_As_Warnings() {
		let Menus = serde_json::json!([
			{
				"Command": "publisher.sample.missing",
				"Group": "",
				"When": "",
				"Module": "vs/sample/missing.ts",
				"Line": 1
			}
		]);

		let Model = Derive(
			&Sample(),
			&Sample_Commands(),
			&Menus,
			&Sample_Keybindings(),
			&Sample_Routes(),
		)
		.expect("derive projection");

		assert!(
			Model
				.Findings
				.iter()
				.any(|Each| Each.Code == "UnresolvedMenuCommand")
		);
	}

	#[test]
	fn Renders_Typed_Rust_And_TypeScript_With_Provenance() {
		let Model = Derive(
			&Sample(),
			&Sample_Commands(),
			&Sample_Menus(),
			&Sample_Keybindings(),
			&Sample_Routes(),
		)
		.expect("derive projection");

		let Rust = Render_Rust(&Model);

		assert!(Rust.contains("CONTRIBUTION_COMMAND_COUNT"));

		assert!(Rust.contains("publisher.sample.run"));

		assert!(Rust.contains("RunSample"));

		assert!(Rust.contains("Contribution_Gateway_Routed"));

		assert!(Rust.contains("Contribution_Gateway_Arguments"));

		assert!(Rust.contains("Contribution_Gateway_Index"));

		assert!(Rust.contains("Contribution_Command_Menus"));

		assert!(!Rust.contains("CONTRIBUTION_WORKBENCH_COMMAND_IDS"));

		assert!(Rust.contains(Derived_Provenance));

		let TypeScript = Render_TypeScript(&Model);

		assert!(TypeScript.contains("CONTRIBUTION_COMMANDS"));

		assert!(TypeScript.contains("publisher.sample.run"));

		assert!(TypeScript.contains("ContributionCommandOf"));

		assert!(TypeScript.contains("ContributionGatewayIndex"));

		assert!(TypeScript.contains("ContributionGatewayRouted"));

		assert!(TypeScript.contains("ContributionGatewayArguments"));

		assert!(TypeScript.contains("ContributionCommandMenus"));

		assert!(TypeScript.contains("readonly ContributionCommand_Row[]"));

		assert!(TypeScript.contains("readonly ContributionMenu_Row[]"));

		assert!(TypeScript.contains("readonly ContributionKeybinding_Row[]"));

		assert!(TypeScript.contains("readonly ContributionWhenClause_Row[]"));

		assert!(
			TypeScript.contains("readonly ContributionConfiguration_Row[]")
		);

		assert!(TypeScript.contains("readonly ContributionView_Row[]"));

		assert!(TypeScript.contains("readonly ContributionActivation_Row[]"));

		assert!(!TypeScript.contains("CONTRIBUTION_COMMANDS_Row"));

		assert!(TypeScript.contains(Derived_Provenance));
	}

	#[test]
	fn Check_Accepts_Fresh_Bytes_And_Refuses_Stale_Bytes() {
		let Facts = std::env::temp_dir().join(format!(
			"land-contribution-projection-{}",
			std::process::id()
		));

		std::fs::create_dir_all(&Facts).expect("temp facts dir");

		let Store = Facts.join("facts.redb");

		Store::Contract::Command::Write(
			&Store,
			&[
				Store::Contract::Command::Type {
					ID:String::from("publisher.sample.run"),
					Module:String::from("vs/sample/run.ts"),
					Line:Some(10),
					SourceSHA256:Some(String::from("00")),
					Side:String::from("browser"),
					Derivation:String::from("oxc:toAction"),
				},
				Store::Contract::Command::Type {
					ID:String::from("publisher.sample.run"),
					Module:String::from("vs/sample/other.ts"),
					Line:Some(20),
					SourceSHA256:Some(String::from("11")),
					Side:String::from("browser"),
					Derivation:String::from("oxc:toAction"),
				},
			],
		)
		.expect("seed commands");

		Store::Inventory::Menu::Write(
			&Store,
			&[Store::Inventory::Menu::Type {
				Command:String::from("publisher.sample.run"),
				Group:String::from("1_run"),
				When:String::from("editorTextFocus"),
				Module:String::from("vs/sample/run.ts"),
				Line:Some(30),
			}],
		)
		.expect("seed menus");

		Store::Inventory::Keybinding::Write(
			&Store,
			&[Store::Inventory::Keybinding::Type {
				Command:String::from("publisher.sample.run"),
				Key:String::from("ctrl+shift+r"),
				When:String::from("editorTextFocus"),
				Platform:String::new(),
				Module:String::from("vs/sample/run.ts"),
				Line:Some(31),
			}],
		)
		.expect("seed keybindings");

		let Model = Derive(
			&Sample(),
			&Sample_Commands(),
			&Sample_Menus(),
			&Sample_Keybindings(),
			&[],
		)
		.expect("derive projection");

		let Rust = Render_Rust(&Model);

		let TypeScript = Render_TypeScript(&Model);

		assert!(Check(&Facts, &Store, &Sample(), &Rust, &TypeScript).is_ok());

		assert!(Check(&Facts, &Store, &Sample(), &Rust, "stale").is_err());

		let _ = std::fs::remove_dir_all(&Facts);
	}
}

use std::{
	collections::{BTreeMap, BTreeSet},
	fmt::Write as _,
	path::Path,
};

use serde_json::Value;

use super::ConfigurationModel::Finding;
