//! # Fact::Upstream::Contribution::Projection: one typed contribution registry from existing Rest facts
//!
//! ## Contract
//!
//! - `Derive(&Contributions, &Commands, &Menus, &Keybindings, &Routes) ->
//!   Result<Model, String>`: folds the existing `Land.VSCodeContributions/1`
//!   fact, the typed `Command` / `Menu` / `Keybinding` store rows (the command
//!   vocabulary and its contribution references) and the typed
//!   `Store::Contract::Route` rows into one model: command dispatch descriptors
//!   (merged side, every derivation, source, execution owner, dispatch class,
//!   reply shape, handler key, argument contract key, capability, state,
//!   disable reason, enablement when-clauses, menu / keybinding / view
//!   references, activation reference count, route owner provenance, source
//!   owner), menu items, keybindings, unique when-clauses, configuration keys,
//!   views, activation events and one classified contributes section row per
//!   upstream section key (name, delivery route, extension count, declared unit
//!   count, typed entry count). Every extension section must classify through
//!   `Hosted::ExtensionManifest::ContributionSection` and its typed entry rows
//!   must equal its declared count, else an `Error` finding fails `Write` and
//!   `Check`; unknown sections never become silent gaps. The dispatch class is
//!   derived only from the typed rows (route facts,
//!   `oxc:APICommand`/`oxc:APICommandTarget` derivations, manifest owners,
//!   module paths, `_workbench.*` ids); no hand command lists or prefixes are
//!   consulted. Configuration rows reuse `ConfigurationModel::Derive` instead
//!   of re-parsing the manifest.
//! - `Findings(&Model) -> Vec<Finding>`: the drift check. Unresolved menu or
//!   keybinding commands, `onCommand:` activation targets and view containers
//!   are reported as `Warning` findings; `Error` findings fail the stage.
//! - `Render_Rust(&Model)` / `Render_TypeScript(&Model)`: deterministic folded
//!   projections with a provenance header, schema tag and digest. Both carry
//!   one typed dispatch row per unique command id (ID, merged side, source,
//!   owner, dispatch class, reply shape, handler key, argument contract, routed
//!   flag, capability, state, disable reason) plus the schema, digest, source
//!   and count constants. The Rust artifact uses typed enums, one shared string
//!   pool, packed columns, a const `Build_Commands` builder and the lookup
//!   accessors (`Contribution_Command_Of`, `Contribution_Gateway_Index`,
//!   `Contribution_Gateway_Routed`, `Contribution_Gateway_Relay_IDs`,
//!   `Contribution_Gateway_Arguments`); the TypeScript artifact carries the
//!   typed row array and `ContributionCommandOf`. Both artifacts also carry the
//!   typed keybinding rows (`CONTRIBUTION_KEYBINDINGS`, the startup seed
//!   source) and the classified contributes section rows
//!   (`CONTRIBUTION_SECTIONS`). Every full command, menu, keybinding,
//!   when-clause, configuration, view, activation and classified contributes
//!   section row is published to `Target/Knowledge.redb` as
//!   `Derived::ContributionRegistry` rows.
//! - `Rows(&Model) -> Vec<Store::Derived::Row::DerivedRowType>` builds those
//!   typed rows, keyed `<Table>/<Index>`.
//! - `Write(RustDir, TypeScriptDir, StorePath, &Contributions)`: reads the
//!   typed `Command`/`Menu`/`Keybinding` rows from the shared redb store at
//!   `StorePath` (no staged JSON fact tables), derives once, writes both typed
//!   artifacts only when their bytes changed, and returns 1.
//! - `Check(StorePath, &Contributions, Rust_Committed, TypeScript_Committed)`:
//!   re-derives from the same typed store rows, refuses dispatch-completeness
//!   errors (missing catalog ids, unknown classification values, native or
//!   relay rows without a handler key, disabled rows without a reason, reply
//!   mismatches) and refuses a stale Rust or TypeScript artifact without
//!   writing anything.
//!
//! ## Limits
//!
//! - The projection owns transport and typed source emission; Mountain and Sky
//!   decide how to execute commands and render menus. Full rows live in the
//!   shared redb store under the dedicated
//!   `Derived::Kind::ContributionRegistry` table; the compiled Rust keeps all
//!   unique command dispatch rows, the keybinding rows (the startup seed
//!   source) and the classified contributes section rows, and the in-memory
//!   `BBTreeMap` index is built from those rows.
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
pub const Schema: &str = "Land.ContributionRegistry/1";

/// Generated Rust file name inside Mountain's generated configuration
/// directory.
pub const Artifact_Name: &str = "ContributionRegistry.rs";

/// Generated TypeScript file name inside Sky's generated source directory.
pub const TypeScript_Name: &str = "ContributionRegistry.ts";

/// Repository-relative path of the generated Rust projection.
pub const Rust_Artifact_Path: &str =
	"Element/Mountain/Configuration/Generated/ContributionRegistry.rs";

/// Repository-relative path of the generated TypeScript projection.
pub const TypeScript_Artifact_Path: &str =
	"Element/Sky/Source/Generated/ContributionRegistry.ts";

/// Repository-relative path of the shared knowledge store the projection
/// folds: the typed `Store::Upstream::Contribution*` rows plus the typed
/// command, menu, keybinding and route rows.
pub const Source_Path: &str = "Target/Knowledge.redb";

/// Provenance stamped into the model and both generated headers.
pub const Derived_Provenance: &str =
	"Rest.Fact.Upstream.Contribution.Projection";

/// One command gateway descriptor row: id, handler key, argument contract,
/// enablement, contribution references and source owner.
#[derive(
	Clone, Debug, Default, PartialEq, Eq, PartialOrd, Ord, serde::Serialize,
)]
pub struct Command {
	pub ID: String,

	/// Merged runtime side of every registration row: `both` when a common
	/// row or both a browser and a node row exists, else `browser`/`node`/
	/// `unknown`.
	pub Side: String,

	pub Derivation: String,

	/// Every derivation that produced a registration row for this command
	/// (sorted, unique): `oxc:registerCommand`, `oxc:APICommand` (public
	/// ext-host API command), `oxc:APICommandTarget` (the renderer target the
	/// API command awaits), action and keybinding derivations.
	pub Derivations:&'static [&'static str],

	/// Handler key that serves the command: the route handler name, `Relay`
	/// for workbench-internal `_workbench.*` commands owned by Sky, or empty
	/// when no Mountain-side handler key exists.
	pub Handler_Key: String,

	/// Argument contract key validated before a native handler runs; equals
	/// the route handler key and is empty when there is no local contract.
	pub Arguments: String,

	/// Whether a `Store::Contract::Route` row backs the command.
	pub Routed: bool,

	/// Execution owner derived from the typed facts: `StockRenderer`,
	/// `Mountain`, `ExtHost` or `Disabled` (the route owner stays in
	/// `Route_Owner`).
	pub Owner: String,

	pub Capability: String,

	pub State: String,

	/// Dispatch class derived from the route / API role / manifest / module
	/// facts: `Native`, `Relay`, `ForwardRenderer`, `AwaitedRenderer`,
	/// `ExtHostProxy`, `Disabled` or `Discard`.
	pub Dispatch: String,

	/// Whether the command returns a reply the caller awaits: `Reply` or
	/// `None`.
	pub Reply: String,

	/// Source classification: `Route`, `Extension`, `ExtHostAPI`, `Workbench`
	/// or `Reference`.
	pub Source: String,

	/// Typed reason for a `Disabled` dispatch; empty otherwise.
	pub Reason: String,

	/// Route owner provenance (`Mountain`/`Sky`); empty when not routed.
	pub Route_Owner: String,

	/// Primary source owner: first manifest owner, else route owner, else
	/// `source` for source-scanned commands.
	pub Source_Owner: String,

	pub Modules:&'static [&'static str],

	pub Manifest_Owners:&'static [&'static str],

	/// Unique sorted when-clause expressions attached by menus and
	/// keybindings referencing the command.
	pub Enablement:&'static [&'static str],

	/// Indices into `CONTRIBUTION_MENUS` for menus referencing the command.
	pub Menus:&'static [usize],

	/// Indices into `CONTRIBUTION_KEYBINDINGS` for keybindings referencing the
	/// command.
	pub Keybindings:&'static [usize],

	/// Indices into `CONTRIBUTION_VIEWS` for views contributed by the
	/// command's manifest owners.
	pub Views:&'static [usize],

	pub Menu_Count: usize,

	pub Keybinding_Count: usize,

	pub Activation_Count: usize,
}

/// One menu item from a built-in extension manifest or the source scan.
#[derive(
	Clone, Debug, Default, PartialEq, Eq, PartialOrd, Ord, serde::Serialize,
)]
pub struct Menu {
	pub Menu: String,

	pub Command: String,

	pub Group: String,

	pub When: String,

	pub Owner: String,

	pub Module: String,

	pub Line: u64,
}

/// One keybinding from a built-in extension manifest or the source scan.
#[derive(
	Clone, Debug, Default, PartialEq, Eq, PartialOrd, Ord, serde::Serialize,
)]
pub struct Keybinding {
	pub Command: String,

	pub Key: String,

	pub When: String,

	pub Platform: String,

	pub Owner: String,

	pub Module: String,

	pub Line: u64,
}

/// One unique when-clause with the kind and subject that use it.
#[derive(
	Clone, Debug, Default, PartialEq, Eq, PartialOrd, Ord, serde::Serialize,
)]
pub struct When_Clause {
	pub Expression: String,

	pub Kind: String,

	pub Subject: String,

	pub Owner: String,
}

/// One configuration key projected from the existing configuration model.
#[derive(
	Clone, Debug, Default, PartialEq, Eq, PartialOrd, Ord, serde::Serialize,
)]
pub struct Configuration {
	pub Key: String,

	pub Type: String,

	pub Scope: String,

	pub Extension: String,

	pub Source: String,

	pub Has_Default: bool,
}

/// One view declaration from a manifest or the source scan.
#[derive(
	Clone, Debug, Default, PartialEq, Eq, PartialOrd, Ord, serde::Serialize,
)]
pub struct View {
	pub ID: String,

	pub Container: String,

	pub Name: String,

	pub When: String,

	pub Owner: String,

	pub Module: String,

	pub Line: u64,
}

/// One activation event declared by a built-in extension manifest.
#[derive(
	Clone, Debug, Default, PartialEq, Eq, PartialOrd, Ord, serde::Serialize,
)]
pub struct Activation {
	pub Event: String,

	pub Owner: String,
}

/// One classified contributes section aggregate row: the upstream contributes
/// key, its delivery route (`Typed`, `Stock` or the error cell `Unknown`), the
/// number of extensions declaring it, the declared unit count and the typed
/// entry row count.
#[derive(
	Clone, Debug, Default, PartialEq, Eq, PartialOrd, Ord, serde::Serialize,
)]
pub struct Section {
	pub Name: String,

	pub Route: String,

	pub Extensions: usize,

	pub Count: usize,

	pub Entries: usize,
}

/// One typed `Store::Contract::Route` row supplied to the pure derivation.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Route_Row {
	pub Command: String,

	pub Handler: String,

	pub Owner: String,

	pub Capability: String,

	pub State: String,
}

/// The typed contribution registry derived from the existing facts.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Model {
	pub Schema: String,

	pub Digest: String,

	pub Commands: Vec<Command>,

	pub Menus: Vec<Menu>,

	pub Keybindings: Vec<Keybinding>,

	pub When_Clauses: Vec<When_Clause>,

	pub Configurations: Vec<Configuration>,

	pub Views: Vec<View>,

	pub Activations: Vec<Activation>,

	pub Sections: Vec<Section>,

	pub Findings: Vec<Finding>,
}

fn Text(Value: &Value, Key: &str) -> String {
	Value.get(Key).and_then(Value::as_str).unwrap_or("").to_string()
}

fn Line(Value: &Value) -> u64 {
	Value.get("Line").and_then(Value::as_u64).unwrap_or(0)
}

fn Push(
	Findings: &mut Vec<Finding>,

	Severity: &str,

	Code: &str,

	Message: String,

	Subject: Option<String>,
) {
	Findings.push(Finding {
		Severity: Severity.to_string(),

		Code: Code.to_string(),

		Message,

		Subject,
	});
}

/// Merges two side facts into one runtime side: `both` when a common row or
/// both a browser and a node row exists, else the known side, else `unknown`.
fn Merge_Side(Left: &str, Right: &str) -> String {
	let mut Browser = false;

	let mut Node = false;

	let mut Both = false;

	let mut Unknown = false;

	for Side in [Left, Right] {
		match Side {
			"browser" => Browser = true,

			"node" => Node = true,

			"both" => Both = true,

			"" => {},

			_ => Unknown = true,
		}
	}

	if Both || (Browser && Node) {
		String::from("both")
	} else if Browser {
		String::from("browser")
	} else if Node {
		String::from("node")
	} else if Unknown {
		String::from("unknown")
	} else {
		String::new()
	}
}

fn Command_Entry<'A>(
	Commands: &'A mut BBTreeMap<String, Command>,

	ID: &str,
) -> &'A mut Command {
	Commands
		.entry(ID.to_string())
		.or_insert_with(|| Command { ID: ID.to_string(), ..Command::default() })
}

/// Sets the derived execution owner, dispatch class, reply shape and source on
/// one command row.
fn Set_Dispatch(
	Row: &mut Command,

	Source: &str,

	Owner: &str,

	Dispatch: &str,

	Reply: &str,

	Reason: &str,
) {
	Row.Source = Source.to_string();

	Row.Owner = Owner.to_string();

	Row.Dispatch = Dispatch.to_string();

	Row.Reply = Reply.to_string();

	Row.Reason = Reason.to_string();
}

/// Classifies one command row from the typed facts already folded onto it: a
/// route row owns native/relay execution; a `_workbench.*` id is the Sky
/// relay; an ext-host API command (`oxc:APICommand`) is proxied to the
/// extension host; an API target (`oxc:APICommandTarget`) awaits the stock
/// renderer; a manifest-contributed command is proxied to the extension host;
/// other workbench source commands are forwarded to the stock renderer; and
/// anything left is forwarded to the stock renderer by default. No command id
/// lists or prefixes are consulted.
fn Classify(Row: &mut Command) {
	let Api_Command =
		Row.Derivations.iter().any(|Each| Each == "oxc:APICommand");

	let Api_Target =
		Row.Derivations.iter().any(|Each| Each == "oxc:APICommandTarget");

	let Ext_Host_Module =
		Row.Modules.iter().any(|Each| Each.contains("/workbench/api/"));

	if Row.Routed {
		if Row.State == "Refused" {
			Set_Dispatch(
				Row,
				"Route",
				"Disabled",
				"Disabled",
				"None",
				"route-state-refused",
			);

			return;
		}

		let Relay_Route = Row.Capability == "CommandRelay"
			|| Row.Route_Owner == "Sky"
			|| Row.Handler_Key == "Relay";

		let Owner = if Row.Route_Owner == "Mountain" {
			"Mountain"
		} else {
			"StockRenderer"
		};

		let Dispatch = if Relay_Route { "Relay" } else { "Native" };

		Set_Dispatch(Row, "Route", Owner, Dispatch, "Reply", "");

		return;
	}

	if Row.ID.starts_with("_workbench.") {
		Set_Dispatch(Row, "Workbench", "StockRenderer", "Relay", "Reply", "");
	} else if Api_Command {
		Set_Dispatch(Row, "ExtHostAPI", "ExtHost", "ExtHostProxy", "Reply", "");
	} else if Api_Target {
		Set_Dispatch(
			Row,
			"Workbench",
			"StockRenderer",
			"AwaitedRenderer",
			"Reply",
			"",
		);
	} else if !Row.Manifest_Owners.is_empty() {
		Set_Dispatch(Row, "Extension", "ExtHost", "ExtHostProxy", "Reply", "");
	} else if Ext_Host_Module {
		Set_Dispatch(Row, "ExtHostAPI", "ExtHost", "ExtHostProxy", "Reply", "");
	} else if !Row.Modules.is_empty() {
		Set_Dispatch(
			Row,
			"Workbench",
			"StockRenderer",
			"ForwardRenderer",
			"None",
			"",
		);
	} else {
		Set_Dispatch(
			Row,
			"Reference",
			"StockRenderer",
			"ForwardRenderer",
			"None",
			"",
		);
	}
}

/// Validates the derived dispatch rows: closed classification values, handler
/// keys, reply/owner/state consistency, unique ids and completeness against
/// the typed catalog ids. Every failure is an `Error` finding, so `Write` and
/// `Check` refuse an incomplete or unclassified projection instead of emitting
/// an unknown cell.
fn Validate_Dispatch(
	Commands: &[Command],

	Catalog_IDs: &BBTreeSet<String>,

	Findings: &mut Vec<Finding>,
) {
	let mut Seen: BBTreeSet<&str> = BBTreeSet::new();

	for Row in Commands {
		if !Seen.insert(Row.ID.as_str()) {
			Push(
				Findings,
				"Error",
				"DuplicateCommandDispatch",
				format!("command `{}` has more than one dispatch row", Row.ID),
				Some(Row.ID.clone()),
			);
		}

		if !matches!(Row.Side.as_str(), "browser" | "node" | "both" | "unknown")
		{
			Push(
				Findings,
				"Error",
				"UnknownCommandSide",
				format!("command `{}` has unknown side `{}`", Row.ID, Row.Side),
				Some(Row.ID.clone()),
			);
		}

		if !matches!(
			Row.Source.as_str(),
			"Route" | "Extension" | "ExtHostAPI" | "Workbench" | "Reference"
		) {
			Push(
				Findings,
				"Error",
				"UnknownCommandSource",
				format!(
					"command `{}` has unknown source `{}`",
					Row.ID, Row.Source
				),
				Some(Row.ID.clone()),
			);
		}

		if !matches!(
			Row.Owner.as_str(),
			"StockRenderer" | "Mountain" | "ExtHost" | "Disabled"
		) {
			Push(
				Findings,
				"Error",
				"UnknownCommandOwner",
				format!(
					"command `{}` has unknown owner `{}`",
					Row.ID, Row.Owner
				),
				Some(Row.ID.clone()),
			);
		}

		if !matches!(
			Row.Dispatch.as_str(),
			"Native"
				| "Relay"
				| "ForwardRenderer"
				| "AwaitedRenderer"
				| "ExtHostProxy"
				| "Disabled"
				| "Discard"
		) {
			Push(
				Findings,
				"Error",
				"UnknownCommandDispatch",
				format!(
					"command `{}` has unknown dispatch `{}`",
					Row.ID, Row.Dispatch
				),
				Some(Row.ID.clone()),
			);
		}

		if !matches!(Row.Reply.as_str(), "Reply" | "None") {
			Push(
				Findings,
				"Error",
				"UnknownCommandReply",
				format!(
					"command `{}` has unknown reply `{}`",
					Row.ID, Row.Reply
				),
				Some(Row.ID.clone()),
			);
		}

		if Row.Dispatch == "Native" {
			if !Row.Routed {
				Push(
					Findings,
					"Error",
					"NativeCommandWithoutRoute",
					format!(
						"command `{}` is native without a route row",
						Row.ID
					),
					Some(Row.ID.clone()),
				);
			}

			if Row.Handler_Key.is_empty() {
				Push(
					Findings,
					"Error",
					"NativeCommandWithoutHandler",
					format!("native command `{}` has no handler key", Row.ID),
					Some(Row.ID.clone()),
				);
			}
		}

		if Row.Dispatch == "Relay" && Row.Handler_Key.is_empty() {
			Push(
				Findings,
				"Error",
				"RelayCommandWithoutHandler",
				format!("relay command `{}` has no handler key", Row.ID),
				Some(Row.ID.clone()),
			);
		}

		if Row.Routed
			&& !matches!(Row.Dispatch.as_str(), "Native" | "Relay" | "Disabled")
		{
			Push(
				Findings,
				"Error",
				"RoutedCommandNotNativeOrRelay",
				format!(
					"routed command `{}` has dispatch `{}`",
					Row.ID, Row.Dispatch
				),
				Some(Row.ID.clone()),
			);
		}

		if Row.Dispatch == "Disabled" {
			if Row.Owner != "Disabled" || Row.Reason.is_empty() {
				Push(
					Findings,
					"Error",
					"DisabledCommandWithoutReason",
					format!(
						"disabled command `{}` needs owner Disabled and a reason",
						Row.ID
					),
					Some(Row.ID.clone()),
				);
			}
		} else if Row.Owner == "Disabled" {
			Push(
				Findings,
				"Error",
				"DisabledOwnerWithoutDisabledDispatch",
				format!(
					"command `{}` has owner Disabled without dispatch Disabled",
					Row.ID
				),
				Some(Row.ID.clone()),
			);
		}

		let Reply_Expected = matches!(
			Row.Dispatch.as_str(),
			"Native" | "Relay" | "AwaitedRenderer" | "ExtHostProxy"
		);

		if (Row.Reply == "Reply") != Reply_Expected {
			Push(
				Findings,
				"Error",
				"ReplyDispatchMismatch",
				format!(
					"command `{}` dispatch `{}` with reply `{}`",
					Row.ID, Row.Dispatch, Row.Reply
				),
				Some(Row.ID.clone()),
			);
		}
	}

	let Known: BBTreeSet<&str> =
		Commands.iter().map(|Each| Each.ID.as_str()).collect();

	for ID in Catalog_IDs {
		if !Known.contains(ID.as_str()) {
			Push(
				Findings,
				"Error",
				"MissingCatalogCommand",
				format!("catalog command `{ID}` has no dispatch row"),
				Some(ID.clone()),
			);
		}
	}
}

/// Fold the contribution fact, scanned fact tables and route rows into one
/// typed model. Pure: no file system or store access.
pub fn Derive(
	Contributions: &Value,

	Commands_Fact: &Value,

	Menus_Fact: &Value,

	Keybindings_Fact: &Value,

	Routes: &[Route_Row],
) -> Result<Model, String> {
	let Fact_Schema = Text(Contributions, "Schema");

	if Fact_Schema != "Land.VSCodeContributions/1" {
		return Err(format!(
			"contribution projection fact has schema `{Fact_Schema}`, expected `Land.VSCodeContributions/1`; run `Rest Fact`"
		));
	}

	let mut Findings: Vec<Finding> = Vec::new();

	let mut Command_Map: BBTreeMap<String, Command> = BBTreeMap::new();

	let mut Catalog_IDs: BBTreeSet<String> = BBTreeSet::new();

	for Row in Commands_Fact.as_array().map(Vec::as_slice).unwrap_or(&[]) {
		let ID = Text(Row, "ID");

		if ID.is_empty() {
			continue;
		}

		Catalog_IDs.insert(ID.clone());

		let Entry = Command_Entry(&mut Command_Map, &ID);

		let Module = Text(Row, "Module");

		if !Module.is_empty() && !Entry.Modules.contains(&Module) {
			Entry.Modules.push(Module);
		}

		let Side = Text(Row, "Side");

		Entry.Side = Merge_Side(&Entry.Side, &Side);

		let Derivation = Text(Row, "Derivation");

		if !Derivation.is_empty() {
			if Entry.Derivation.is_empty() {
				Entry.Derivation = Derivation.clone();
			}

			if !Entry.Derivations.contains(&Derivation) {
				Entry.Derivations.push(Derivation);
			}
		}
	}

	let mut Menus: Vec<Menu> = Vec::new();

	let mut Keybindings: Vec<Keybinding> = Vec::new();

	let mut Views: Vec<View> = Vec::new();

	let mut Activations: Vec<Activation> = Vec::new();

	let mut View_Containers: BBTreeSet<String> = BBTreeSet::new();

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
				Menu: Text(Raw, "Menu"),

				Command,

				Group: Text(Raw, "Group"),

				When: Text(Raw, "When"),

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
			let Command = Text(Raw, "Command");

			if Command.is_empty() {
				continue;
			}

			Keybindings.push(Keybinding {
				Command,

				Key: Text(Raw, "Key"),

				When: Text(Raw, "When"),

				Platform: Text(Raw, "Platform"),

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
			let ID = Text(Raw, "ID");

			if ID.is_empty() {
				continue;
			}

			Views.push(View {
				ID,

				Container: Text(Raw, "Container"),

				Name: Text(Raw, "Name"),

				When: Text(Raw, "When"),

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
				Activations.push(Activation { Event, Owner: Owner.clone() });
			}
		}
	}

	let mut Section_Aggregate: BBTreeMap<String, Section> = BBTreeMap::new();

	for Extension in Contributions
		.get("Extensions")
		.and_then(Value::as_array)
		.map(Vec::as_slice)
		.unwrap_or(&[])
	{
		let Owner = Text(Extension, "ID");

		let mut Declared: BBTreeMap<String, usize> = BBTreeMap::new();

		for Row in Extension
			.get("Sections")
			.and_then(Value::as_array)
			.map(Vec::as_slice)
			.unwrap_or(&[])
		{
			let Name = Text(Row, "Name");

			if Name.is_empty() {
				continue;
			}

			let Count =
				Row.get("Count").and_then(Value::as_u64).unwrap_or(0) as usize;

			Declared.insert(Name.clone(), Count);

			let Route = match Hosted::ExtensionManifest::ContributionSection::From_Key(
				&Name,
			) {
				Some(Class) => match Class.Route() {
					Hosted::ExtensionManifest::ContributionSectionRoute::Typed => {
						"Typed"
					},

					Hosted::ExtensionManifest::ContributionSectionRoute::Stock => {
						"Stock"
					},
				},

				None => {
					Push(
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
					Section {
						Name: Name.clone(),

						Route: Route.to_string(),

						..Section::default()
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
			let Name = Text(Row, "Section");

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
				Push(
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

	let mut Sections: Vec<Section> = Section_Aggregate.into_values().collect();

	Sections.sort();

	for Row in Menus_Fact.as_array().map(Vec::as_slice).unwrap_or(&[]) {
		let Command = Text(Row, "Command");

		if Command.is_empty() {
			continue;
		}

		Menus.push(Menu {
			Menu: Text(Row, "Menu"),

			Command,

			Group: Text(Row, "Group"),

			When: Text(Row, "When"),

			Owner: String::new(),

			Module: Text(Row, "Module"),

			Line: Line(Row),
		});
	}

	for Row in Keybindings_Fact.as_array().map(Vec::as_slice).unwrap_or(&[]) {
		let Command = Text(Row, "Command");

		if Command.is_empty() {
			continue;
		}

		Keybindings.push(Keybinding {
			Command,

			Key: Text(Row, "Key"),

			When: Text(Row, "When"),

			Platform: Text(Row, "Platform"),

			Owner: String::new(),

			Module: Text(Row, "Module"),

			Line: Line(Row),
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

			Container: String::new(),

			Name: String::new(),

			When: String::new(),

			Owner: String::new(),

			Module: Text(Row, "Module"),

			Line: Line(Row),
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

	let mut Commands: Vec<Command> = Command_Map.into_values().collect();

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

		Classify(Row);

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

	Validate_Dispatch(&Commands, &Catalog_IDs, &mut Findings);

	let Configuration_Model = super::ConfigurationModel::Derive(Contributions)?;

	let Configurations: Vec<Configuration> = Configuration_Model
		.Properties
		.iter()
		.map(|Each| {
			Configuration {
				Key: Each.Key.clone(),

				Type: Each.Type.clone(),

				Scope: Each.Scope.clone(),

				Extension: Each.Extension.clone(),

				Source: Each.Source.clone(),

				Has_Default: Each.Default.is_some(),
			}
		})
		.collect();

	let mut When_Clauses: Vec<When_Clause> = Vec::new();

	for Row in &Menus {
		if !Row.When.is_empty() {
			When_Clauses.push(When_Clause {
				Expression: Row.When.clone(),

				Kind: String::from("menu"),

				Subject: Row.Command.clone(),

				Owner: Row.Owner.clone(),
			});
		}
	}

	for Row in &Keybindings {
		if !Row.When.is_empty() {
			When_Clauses.push(When_Clause {
				Expression: Row.When.clone(),

				Kind: String::from("keybinding"),

				Subject: Row.Command.clone(),

				Owner: Row.Owner.clone(),
			});
		}
	}

	for Row in &Views {
		if !Row.When.is_empty() {
			When_Clauses.push(When_Clause {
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

	drop(Known_Commands);

	let mut Model = Model {
		Schema: String::from(Schema),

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

	Model.Digest = Hosted::Digest::Bytes::Fn(Canonical(&Model).as_bytes());

	Ok(Model)
}

fn Join_Indices(Items: &[usize]) -> String {
	Items.iter().map(usize::to_string).collect::<Vec<_>>().join(",")
}

/// Canonical text hashed into `Model.Digest`; deterministic and
/// language-neutral.
pub fn Canonical(Model: &Model) -> String {
	let mut Out = String::new();

	let _ = writeln!(Out, "schema\t{}", Model.Schema);

	for Row in &Model.Commands {
		let _ = writeln!(
			Out,
			"command\\t{}\\t{}\\t{}\\t{}\\t{}\\t{}\\t{}\\t{}\\t{}\\t{}\\t{}\\t{}\\t{}\\t{}\\t{}\\t{}\\t{}\\t{}\\t{}\\t{}\\t{}\\t{}\\t{}\\t{}\\t{}",
			Hosted::Escape::Record::Fn(&Row.ID),
			Hosted::Escape::Record::Fn(&Row.Side),
			Hosted::Escape::Record::Fn(&Row.Derivation),
			Hosted::Escape::Record::Fn(&Row.Derivations.join(",")),
			Hosted::Escape::Record::Fn(&Row.Handler_Key),
			Hosted::Escape::Record::Fn(&Row.Arguments),
			Row.Routed,
			Hosted::Escape::Record::Fn(&Row.Owner),
			Hosted::Escape::Record::Fn(&Row.Capability),
			Hosted::Escape::Record::Fn(&Row.State),
			Hosted::Escape::Record::Fn(&Row.Dispatch),
			Hosted::Escape::Record::Fn(&Row.Reply),
			Hosted::Escape::Record::Fn(&Row.Source),
			Hosted::Escape::Record::Fn(&Row.Reason),
			Hosted::Escape::Record::Fn(&Row.Route_Owner),
			Hosted::Escape::Record::Fn(&Row.Source_Owner),
			Hosted::Escape::Record::Fn(&Row.Modules.join(",")),
			Hosted::Escape::Record::Fn(&Row.Manifest_Owners.join(",")),
			Hosted::Escape::Record::Fn(&Row.Enablement.join(",")),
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
			Hosted::Escape::Record::Fn(&Row.Menu),
			Hosted::Escape::Record::Fn(&Row.Command),
			Hosted::Escape::Record::Fn(&Row.Group),
			Hosted::Escape::Record::Fn(&Row.When),
			Hosted::Escape::Record::Fn(&Row.Owner),
			Hosted::Escape::Record::Fn(&Row.Module),
			Row.Line
		);
	}

	for Row in &Model.Keybindings {
		let _ = writeln!(
			Out,
			"keybinding\t{}\t{}\t{}\t{}\t{}\t{}\t{}",
			Hosted::Escape::Record::Fn(&Row.Command),
			Hosted::Escape::Record::Fn(&Row.Key),
			Hosted::Escape::Record::Fn(&Row.When),
			Hosted::Escape::Record::Fn(&Row.Platform),
			Hosted::Escape::Record::Fn(&Row.Owner),
			Hosted::Escape::Record::Fn(&Row.Module),
			Row.Line
		);
	}

	for Row in &Model.When_Clauses {
		let _ = writeln!(
			Out,
			"when\t{}\t{}\t{}\t{}",
			Hosted::Escape::Record::Fn(&Row.Expression),
			Hosted::Escape::Record::Fn(&Row.Kind),
			Hosted::Escape::Record::Fn(&Row.Subject),
			Hosted::Escape::Record::Fn(&Row.Owner)
		);
	}

	for Row in &Model.Configurations {
		let _ = writeln!(
			Out,
			"configuration\t{}\t{}\t{}\t{}\t{}\t{}",
			Hosted::Escape::Record::Fn(&Row.Key),
			Hosted::Escape::Record::Fn(&Row.Type),
			Hosted::Escape::Record::Fn(&Row.Scope),
			Hosted::Escape::Record::Fn(&Row.Extension),
			Hosted::Escape::Record::Fn(&Row.Source),
			Row.Has_Default
		);
	}

	for Row in &Model.Views {
		let _ = writeln!(
			Out,
			"view\t{}\t{}\t{}\t{}\t{}\t{}\t{}",
			Hosted::Escape::Record::Fn(&Row.ID),
			Hosted::Escape::Record::Fn(&Row.Container),
			Hosted::Escape::Record::Fn(&Row.Name),
			Hosted::Escape::Record::Fn(&Row.When),
			Hosted::Escape::Record::Fn(&Row.Owner),
			Hosted::Escape::Record::Fn(&Row.Module),
			Row.Line
		);
	}

	for Row in &Model.Activations {
		let _ = writeln!(
			Out,
			"activation\t{}\t{}",
			Hosted::Escape::Record::Fn(&Row.Event),
			Hosted::Escape::Record::Fn(&Row.Owner)
		);
	}

	for Row in &Model.Sections {
		let _ = writeln!(
			Out,
			"section\t{}\t{}\t{}\t{}\t{}",
			Hosted::Escape::Record::Fn(&Row.Name),
			Hosted::Escape::Record::Fn(&Row.Route),
			Row.Extensions,
			Row.Count,
			Row.Entries
		);
	}

	Out
}

/// Quote one Rust string literal through the canonical literal owner.
fn Rust_Literal(Value: &str) -> syn::LitStr {
	syn::parse_str::<syn::LitStr>(&Hosted::Code::Literal::Fn(Value))
		.expect("Hosted::Code::Literal produces one Rust string literal")
}

/// Parse one unsigned count into a Rust literal token.
fn Unsigned_Literal(Value: usize) -> syn::LitInt {
	syn::parse_str::<syn::LitInt>(&Value.to_string())
		.expect("unsigned count parses as one Rust literal")
}

/// Render the provenance and contract header comment lines.
fn Header(Language: &str, Model: &Model) -> String {
	let Producer = format!(
		"Rest Fact from {} (Store::Upstream::Contribution* rows and command, menu, keybinding and route rows)",
		Source_Path
	);

	[
		Hosted::Provenance::Line::Fn(&Producer),
		format!("// Language: {Language}"),
		format!("// Schema: {}", Model.Schema),
		format!("// Digest: {}", Model.Digest),
		format!("// Generator: {Derived_Provenance}"),
		String::from("// Regenerate: cargo run -q -p Rest -- Inspect Fact"),
		String::from("//"),
		String::from("// ## Contract"),
		String::from("//"),
		String::from("// - One typed projection of commands, menus, keybindings, when-clauses, configuration, views and activation events."),
		String::from("// - `DIGEST` hashes the canonical typed rows; a drift check compares rendered bytes with this file."),
		String::from("// - `MUST NOT` be edited by hand."),
		String::from("//"),
		String::from("// ## Limits"),
		String::from("//"),
		format!(
			"// - Findings: {} warnings, {} errors (not embedded as row data).",
			Model.Findings.iter().filter(|Each| Each.Severity == "Warning").count(),
			Model.Findings.iter().filter(|Each| Each.Severity == "Error").count()
		),
		String::new(),
	]
	.join("\n")
}

/// Render the generated Rust contribution registry.
pub fn Render_Rust(Model: &Model) -> String {
	let Gateway_Count = Model
		.Commands
		.iter()
		.filter(|Each| {
			Each.Routed
				|| Each.Handler_Key == "Relay"
				|| !Each.Arguments.is_empty()
		})
		.count();

	let Schema_Literal = Rust_Literal(&Model.Schema);

	let Digest_Literal = Rust_Literal(&Model.Digest);

	let Source_Literal = Rust_Literal(Source_Path);

	let Command_Count = Unsigned_Literal(Model.Commands.len());

	let Gateway_Count_Literal = Unsigned_Literal(Gateway_Count);

	let Menu_Count = Unsigned_Literal(Model.Menus.len());

	let Keybinding_Count = Unsigned_Literal(Model.Keybindings.len());

	let When_Clause_Count = Unsigned_Literal(Model.When_Clauses.len());

	let Configuration_Count = Unsigned_Literal(Model.Configurations.len());

	let View_Count = Unsigned_Literal(Model.Views.len());

	let Activation_Count = Unsigned_Literal(Model.Activations.len());

	let Section_Count = Unsigned_Literal(Model.Sections.len());

	let Source_Variants =
		["Route", "Extension", "ExtHostAPI", "Workbench", "Reference"];

	let Owner_Variants = ["StockRenderer", "Mountain", "ExtHost", "Disabled"];

	let Dispatch_Variants = [
		"Native",
		"Relay",
		"ForwardRenderer",
		"AwaitedRenderer",
		"ExtHostProxy",
		"Disabled",
		"Discard",
	];

	let Reply_Variants = ["None", "Reply"];

	let Source_Items: Vec<_> = Source_Variants
		.iter()
		.map(|Variant| Hosted::Code::Ident::Fn(Variant))
		.collect();

	let Source_Arms: Vec<_> = Source_Variants
		.iter()
		.map(|Variant| {
			let Ident = Hosted::Code::Ident::Fn(Variant);

			let Literal = Rust_Literal(Variant);

			quote! { Self::#Ident => #Literal, }
		})
		.collect();

	let Owner_Items: Vec<_> = Owner_Variants
		.iter()
		.map(|Variant| Hosted::Code::Ident::Fn(Variant))
		.collect();

	let Owner_Arms: Vec<_> = Owner_Variants
		.iter()
		.map(|Variant| {
			let Ident = Hosted::Code::Ident::Fn(Variant);

			let Literal = Rust_Literal(Variant);

			quote! { Self::#Ident => #Literal, }
		})
		.collect();

	let Dispatch_Items: Vec<_> = Dispatch_Variants
		.iter()
		.map(|Variant| Hosted::Code::Ident::Fn(Variant))
		.collect();

	let Dispatch_Arms: Vec<_> = Dispatch_Variants
		.iter()
		.map(|Variant| {
			let Ident = Hosted::Code::Ident::Fn(Variant);

			let Literal = Rust_Literal(Variant);

			quote! { Self::#Ident => #Literal, }
		})
		.collect();

	let Reply_Items: Vec<_> = Reply_Variants
		.iter()
		.map(|Variant| Hosted::Code::Ident::Fn(Variant))
		.collect();

	let Reply_Arms: Vec<_> = Reply_Variants
		.iter()
		.map(|Variant| {
			let Ident = Hosted::Code::Ident::Fn(Variant);

			let Literal = Rust_Literal(Variant);

			quote! { Self::#Ident => #Literal, }
		})
		.collect();

	let mut Pool = Hosted::Code::Pool::Pool::Empty();

	let mut Derivations_Column: Vec<Vec<String>> = Vec::new();

	let mut Modules_Column: Vec<Vec<String>> = Vec::new();

	let mut Manifest_Owners_Column: Vec<Vec<String>> = Vec::new();

	let mut Enablement_Column: Vec<Vec<String>> = Vec::new();

	let mut Menus_Column: Vec<Vec<usize>> = Vec::new();

	let mut Keybindings_Column: Vec<Vec<usize>> = Vec::new();

	let mut Views_Column: Vec<Vec<usize>> = Vec::new();

	let mut Menu_Count_Column: Vec<usize> = Vec::new();

	let mut Keybinding_Count_Column: Vec<usize> = Vec::new();

	let mut Activation_Count_Column: Vec<usize> = Vec::new();

	let mut ID_Column: Vec<u16> = Vec::new();

	let mut Side_Column: Vec<u16> = Vec::new();

	let mut Handler_Key_Column: Vec<u16> = Vec::new();

	let mut Arguments_Column: Vec<u16> = Vec::new();

	let mut Routed_Column: Vec<u8> = Vec::new();

	let mut Capability_Column: Vec<u16> = Vec::new();

	let mut State_Column: Vec<u16> = Vec::new();

	let mut Reason_Column: Vec<u16> = Vec::new();

	let mut Source_Column = Vec::new();

	let mut Owner_Column = Vec::new();

	let mut Dispatch_Column = Vec::new();

	let mut Reply_Column = Vec::new();

	for Row in &Model.Commands {
		Derivations_Column.push(Row.Derivations.clone());

		Modules_Column.push(Row.Modules.clone());

		Manifest_Owners_Column.push(Row.Manifest_Owners.clone());

		Enablement_Column.push(Row.Enablement.clone());

		Menus_Column.push(Row.Menus.clone());

		Keybindings_Column.push(Row.Keybindings.clone());

		Views_Column.push(Row.Views.clone());

		Menu_Count_Column.push(Row.Menu_Count);

		Keybinding_Count_Column.push(Row.Keybinding_Count);

		Activation_Count_Column.push(Row.Activation_Count);

		ID_Column.push(Pool.Intern(&Row.ID));

		Side_Column.push(Pool.Intern(&Row.Side));

		Handler_Key_Column.push(Pool.Intern(&Row.Handler_Key));

		Arguments_Column.push(Pool.Intern(&Row.Arguments));

		Routed_Column.push(if Row.Routed { 1 } else { 0 });

		Capability_Column.push(Pool.Intern(&Row.Capability));

		State_Column.push(Pool.Intern(&Row.State));

		Reason_Column.push(Pool.Intern(&Row.Reason));

		Source_Column.push(Hosted::Code::Ident::Fn(&Row.Source));

		Owner_Column.push(Hosted::Code::Ident::Fn(&Row.Owner));

		Dispatch_Column.push(Hosted::Code::Ident::Fn(&Row.Dispatch));

		Reply_Column.push(Hosted::Code::Ident::Fn(&Row.Reply));
	}

	let Command_Source: Vec<_> = Source_Column
		.iter()
		.map(|Ident| quote! { ContributionCommandSource::#Ident })
		.collect();

	let Command_Owner: Vec<_> = Owner_Column
		.iter()
		.map(|Ident| quote! { ContributionCommandOwner::#Ident })
		.collect();

	let Command_Dispatch: Vec<_> = Dispatch_Column
		.iter()
		.map(|Ident| quote! { ContributionCommandDispatch::#Ident })
		.collect();

	let Command_Reply: Vec<_> = Reply_Column
		.iter()
		.map(|Ident| quote! { ContributionCommandReply::#Ident })
		.collect();

	let Command_Derivations: Vec<_> = Derivations_Column
		.iter()
		.map(|derivations| {
			let items: Vec<_> = derivations.iter().map(|d| quote! { #d }).collect();
			quote! { &[ #(#items),* ] }
		})
		.collect();

	let Command_Modules: Vec<_> = Modules_Column
		.iter()
		.map(|modules| {
			let items: Vec<_> = modules.iter().map(|m| quote! { #m }).collect();
			quote! { &[ #(#items),* ] }
		})
		.collect();

	let Command_Manifest_Owners: Vec<_> = Manifest_Owners_Column
		.iter()
		.map(|owners| {
			let items: Vec<_> = owners.iter().map(|o| quote! { #o }).collect();
			quote! { &[ #(#items),* ] }
		})
		.collect();

	let Command_Enablement: Vec<_> = Enablement_Column
		.iter()
		.map(|enablement| {
			let items: Vec<_> = enablement.iter().map(|e| quote! { #e }).collect();
			quote! { &[ #(#items),* ] }
		})
		.collect();

	let Command_Menus: Vec<_> = Menus_Column
		.iter()
		.map(|menus| {
			let items: Vec<_> = menus.iter().map(|m| quote! { #m }).collect();
			quote! { &[ #(#items),* ] }
		})
		.collect();

	let Command_Keybindings: Vec<_> = Keybindings_Column
		.iter()
		.map(|keybindings| {
			let items: Vec<_> = keybindings.iter().map(|k| quote! { #k }).collect();
			quote! { &[ #(#items),* ] }
		})
		.collect();

	let Command_Views: Vec<_> = Views_Column
		.iter()
		.map(|views| {
			let items: Vec<_> = views.iter().map(|v| quote! { #v }).collect();
			quote! { &[ #(#items),* ] }
		})
		.collect();

	let Command_Menu_Count: Vec<_> = Menu_Count_Column
		.iter()
		.map(|count| quote! { #count })
		.collect();

	let Command_Keybinding_Count: Vec<_> = Keybinding_Count_Column
		.iter()
		.map(|count| quote! { #count })
		.collect();

	let Command_Activation_Count: Vec<_> = Activation_Count_Column
		.iter()
		.map(|count| quote! { #count })
		.collect();

	let Strings = Pool.Render_Strings("STRINGS");

	let Command_ID =
		Hosted::Code::Pool::Pool::Render_Column_u16("COMMAND_ID", &ID_Column);

	let Command_Side = Hosted::Code::Pool::Pool::Render_Column_u16(
		"COMMAND_SIDE",
		&Side_Column,
	);

	let Command_Handler_Key = Hosted::Code::Pool::Pool::Render_Column_u16(
		"COMMAND_HANDLER_KEY",
		&Handler_Key_Column,
	);

	let Command_Arguments = Hosted::Code::Pool::Pool::Render_Column_u16(
		"COMMAND_ARGUMENTS",
		&Arguments_Column,
	);

	let Command_Routed = Hosted::Code::Pool::Pool::Render_Column_u8(
		"COMMAND_ROUTED",
		&Routed_Column,
	);

	let Command_Capability = Hosted::Code::Pool::Pool::Render_Column_u16(
		"COMMAND_CAPABILITY",
		&Capability_Column,
	);

	let Command_State = Hosted::Code::Pool::Pool::Render_Column_u16(
		"COMMAND_STATE",
		&State_Column,
	);

	let Command_Reason = Hosted::Code::Pool::Pool::Render_Column_u16(
		"COMMAND_REASON",
		&Reason_Column,
	);

	let Text_Fn = Hosted::Code::Pool::Pool::Render_Text_Fn("Text");

	let Section_Rows:Vec<_> = Model
		.Sections
		.iter()
		.map(|Row| {
			let Name = Rust_Literal(&Row.Name);

			let Route = Rust_Literal(&Row.Route);

			let Extensions = Unsigned_Literal(Row.Extensions);

			let Count = Unsigned_Literal(Row.Count);

			let Entries = Unsigned_Literal(Row.Entries);

			quote! { ContributionSection { Name: #Name, Route: #Route, Extensions: #Extensions, Count: #Count, Entries: #Entries }, }
		})
		.collect();

	let Keybinding_Rows:Vec<_> = Model
		.Keybindings
		.iter()
		.map(|Row| {
			let Command = Rust_Literal(&Row.Command);

			let Key = Rust_Literal(&Row.Key);

			let When = Rust_Literal(&Row.When);

			let Platform = Rust_Literal(&Row.Platform);

			let Owner = Rust_Literal(&Row.Owner);

			quote! { ContributionKeybinding { Command: #Command, Key: #Key, When: #When, Platform: #Platform, Owner: #Owner }, }
		})
		.collect();

	let Tokens = quote! {
		/// Schema tag of the generated contribution registry.
		pub const CONTRIBUTION_SCHEMA:&str = #Schema_Literal;

		/// SHA-256 of the canonical typed contribution model.
		pub const CONTRIBUTION_DIGEST:&str = #Digest_Literal;

		/// Repository-relative path of the shared knowledge store whose typed rows the projection folds.
		pub const CONTRIBUTION_SOURCE:&str = #Source_Literal;

		/// Number of command dispatch rows in `CONTRIBUTION_COMMANDS`.
		pub const CONTRIBUTION_COMMAND_COUNT:usize = #Command_Count;

		/// Number of route-backed, relay or argument-bearing gateway rows in `CONTRIBUTION_COMMANDS`.
		pub const CONTRIBUTION_GATEWAY_COUNT:usize = #Gateway_Count_Literal;

		/// Number of menu items in `CONTRIBUTION_MENUS`.
		pub const CONTRIBUTION_MENU_COUNT:usize = #Menu_Count;

		/// Number of keybindings in `CONTRIBUTION_KEYBINDINGS`.
		pub const CONTRIBUTION_KEYBINDING_COUNT:usize = #Keybinding_Count;

		/// Number of unique when-clauses in `CONTRIBUTION_WHEN_CLAUSES`.
		pub const CONTRIBUTION_WHEN_CLAUSE_COUNT:usize = #When_Clause_Count;

		/// Number of configuration keys in `CONTRIBUTION_CONFIGURATIONS`.
		pub const CONTRIBUTION_CONFIGURATION_COUNT:usize = #Configuration_Count;

		/// Number of views in `CONTRIBUTION_VIEWS`.
		pub const CONTRIBUTION_VIEW_COUNT:usize = #View_Count;

		/// Number of activation events in `CONTRIBUTION_ACTIVATIONS`.
		pub const CONTRIBUTION_ACTIVATION_COUNT:usize = #Activation_Count;

		/// Source classification of one command dispatch row.
		#[derive(Clone, Copy, Debug, PartialEq, Eq)]
		pub enum ContributionCommandSource {
			#(#Source_Items),*
		}

		impl ContributionCommandSource {
			/// Stable string form of the value.
			pub fn As_Str(self) -> &'static str {
				match self {
					#(#Source_Arms)*
				}
			}
		}

		/// Execution owner of one command dispatch row.
		#[derive(Clone, Copy, Debug, PartialEq, Eq)]
		pub enum ContributionCommandOwner {
			#(#Owner_Items),*
		}

		impl ContributionCommandOwner {
			/// Stable string form of the owner.
			pub fn As_Str(self) -> &'static str {
				match self {
					#(#Owner_Arms)*
				}
			}
		}

		/// Dispatch class of one command row.
		#[derive(Clone, Copy, Debug, PartialEq, Eq)]
		pub enum ContributionCommandDispatch {
			#(#Dispatch_Items),*
		}

		impl ContributionCommandDispatch {
			/// Stable string form of the dispatch class.
			pub fn As_Str(self) -> &'static str {
				match self {
					#(#Dispatch_Arms)*
				}
			}
		}

		/// Whether the command returns a reply the caller awaits.
		#[derive(Clone, Copy, Debug, PartialEq, Eq)]
		pub enum ContributionCommandReply {
			#(#Reply_Items),*
		}

		impl ContributionCommandReply {
			/// Stable string form of the reply shape.
			pub fn As_Str(self) -> &'static str {
				match self {
					#(#Reply_Arms)*
				}
			}
		}

		/// One command dispatch row: the typed contract Mountain's command registration, execution fallback and argument validation read.
		#[derive(Clone, Copy, Debug, PartialEq, Eq)]
		pub struct ContributionCommand {
			pub ID:&'static str,

			pub Side:&'static str,

			pub Source:ContributionCommandSource,

			pub Owner:ContributionCommandOwner,

			pub Dispatch:ContributionCommandDispatch,

			pub Reply:ContributionCommandReply,

			pub Handler_Key:&'static str,

			pub Arguments:&'static str,

			pub Routed:bool,

			pub Capability:&'static str,

			pub State:&'static str,

			pub Reason:&'static str,

			pub Derivations:&'static [&'static str],

			pub Modules:&'static [&'static str],

			pub Manifest_Owners:&'static [&'static str],

			pub Enablement:&'static [&'static str],

			pub Menus:&'static [usize],

			pub Keybindings:&'static [usize],

			pub Views:&'static [usize],

			pub Menu_Count:usize,

			pub Keybinding_Count:usize,

			pub Activation_Count:usize,
		}

		/// Shared string pool for the command dispatch rows.
		#Strings

		#Command_ID
		#Command_Side
		#Command_Handler_Key
		#Command_Arguments
		#Command_Routed
		#Command_Capability
		#Command_State
		#Command_Reason

		/// Typed source column.
		const COMMAND_SOURCE:&[ContributionCommandSource] = &[ #(#Command_Source),* ];

		/// Typed owner column.
		const COMMAND_OWNER:&[ContributionCommandOwner] = &[ #(#Command_Owner),* ];

		/// Typed dispatch column.
		const COMMAND_DISPATCH:&[ContributionCommandDispatch] = &[ #(#Command_Dispatch),* ];

		/// Typed reply column.
		const COMMAND_REPLY:&[ContributionCommandReply] = &[ #(#Command_Reply),* ];

		/// Typed derivations column.
		const COMMAND_DERIVATIONS:&[&[&'static str]] = &[ #(#Command_Derivations),* ];

		/// Typed modules column.
		const COMMAND_MODULES:&[&[&'static str]] = &[ #(#Command_Modules),* ];

		/// Typed manifest owners column.
		const COMMAND_MANIFEST_OWNERS:&[&[&'static str]] = &[ #(#Command_Manifest_Owners),* ];

		/// Typed enablement column.
		const COMMAND_ENABLEMENT:&[&[&'static str]] = &[ #(#Command_Enablement),* ];

		/// Typed menus column.
		const COMMAND_MENUS:&[&[usize]] = &[ #(#Command_Menus),* ];

		/// Typed keybindings column.
		const COMMAND_KEYBINDINGS:&[&[usize]] = &[ #(#Command_Keybindings),* ];

		/// Typed views column.
		const COMMAND_VIEWS:&[&[usize]] = &[ #(#Command_Views),* ];

		/// Typed menu count column.
		const COMMAND_MENU_COUNT:&[usize] = &[ #(#Command_Menu_Count),* ];

		/// Typed keybinding count column.
		const COMMAND_KEYBINDING_COUNT:&[usize] = &[ #(#Command_Keybinding_Count),* ];

		/// Typed activation count column.
		const COMMAND_ACTIVATION_COUNT:&[usize] = &[ #(#Command_Activation_Count),* ];

		#Text_Fn

		const fn Build_Commands() -> [ContributionCommand; #Command_Count] {
			let mut Out:[ContributionCommand; #Command_Count] = [ContributionCommand {
				ID:"",

				Side:"unknown",

				Source:ContributionCommandSource::Reference,

				Owner:ContributionCommandOwner::StockRenderer,

				Dispatch:ContributionCommandDispatch::ForwardRenderer,

				Reply:ContributionCommandReply::None,

				Handler_Key:"",

				Arguments:"",

				Routed:false,

				Capability:"",

				State:"",

				Reason:"",

				Derivations:&[],

				Modules:&[],

				Manifest_Owners:&[],

				Enablement:&[],

				Menus:&[],

				Keybindings:&[],

				Views:&[],

				Menu_Count:0,

				Keybinding_Count:0,

				Activation_Count:0,
			}; #Command_Count];

			let mut Index = 0usize;

			while Index < #Command_Count {
				Out[Index] = ContributionCommand {
					ID:Text(STRINGS, COMMAND_ID, Index),

					Side:Text(STRINGS, COMMAND_SIDE, Index),

					Source:COMMAND_SOURCE[Index],

					Owner:COMMAND_OWNER[Index],

					Dispatch:COMMAND_DISPATCH[Index],

					Reply:COMMAND_REPLY[Index],

					Handler_Key:Text(STRINGS, COMMAND_HANDLER_KEY, Index),

					Arguments:Text(STRINGS, COMMAND_ARGUMENTS, Index),

					Routed:COMMAND_ROUTED[Index] != 0,

					Capability:Text(STRINGS, COMMAND_CAPABILITY, Index),

					State:Text(STRINGS, COMMAND_STATE, Index),

					Reason:Text(STRINGS, COMMAND_REASON, Index),

					Derivations:COMMAND_DERIVATIONS[Index],

					Modules:COMMAND_MODULES[Index],

					Manifest_Owners:COMMAND_MANIFEST_OWNERS[Index],

					Enablement:COMMAND_ENABLEMENT[Index],

					Menus:COMMAND_MENUS[Index],

					Keybindings:COMMAND_KEYBINDINGS[Index],

					Views:COMMAND_VIEWS[Index],

					Menu_Count:COMMAND_MENU_COUNT[Index],

					Keybinding_Count:COMMAND_KEYBINDING_COUNT[Index],

					Activation_Count:COMMAND_ACTIVATION_COUNT[Index],
				};

				Index += 1;
			}

			Out
		}

		/// Every unique command dispatch row sorted by ID: route, extension, ext-host API, workbench and reference commands from the typed store rows.
		pub const CONTRIBUTION_COMMANDS:&[ContributionCommand] = &Build_Commands();

		/// Find one command dispatch row by its ID (binary search over the sorted rows).
		pub fn Contribution_Command_Of(ID:&str) -> Option<&'static ContributionCommand> {
			CONTRIBUTION_COMMANDS.binary_search_by(|Each| Each.ID.cmp(ID)).ok().map(|Index| &CONTRIBUTION_COMMANDS[Index])
		}

		/// In-memory BBTreeMap view of the command dispatch rows keyed by command ID.
		pub fn Contribution_Gateway_Index() -> bbtree::unsync::BBTreeMap<&'static str, &'static ContributionCommand> {
			CONTRIBUTION_COMMANDS.iter().map(|Each| (Each.ID, Each)).collect()
		}

		/// Route-backed gateway descriptors a composition may register (not `Refused`).
		pub fn Contribution_Gateway_Routed() -> Vec<&'static ContributionCommand> {
			CONTRIBUTION_COMMANDS.iter().filter(|Each| Each.Routed && Each.State != "Refused").collect()
		}

		/// Workbench-internal command IDs whose dispatch is Relay and whose handler key is `Relay`.
		pub fn Contribution_Gateway_Relay_IDs() -> Vec<&'static str> {
			CONTRIBUTION_COMMANDS.iter().filter(|Each| Each.Dispatch == ContributionCommandDispatch::Relay && Each.Handler_Key == "Relay").map(|Each| Each.ID).collect()
		}

		/// Argument contract key validated before a native handler runs; empty when the command has no local contract.
		pub fn Contribution_Gateway_Arguments(ID:&str) -> &'static str {
			Contribution_Command_Of(ID).map(|Each| Each.Arguments).unwrap_or("")
		}

		/// Number of classified contributes sections in `CONTRIBUTION_SECTIONS`.
		pub const CONTRIBUTION_SECTION_COUNT:usize = #Section_Count;

		/// One classified contributes section aggregate row: upstream key, delivery route and declared/typed counts.
		#[derive(Clone, Copy, Debug, PartialEq, Eq)]
		pub struct ContributionSection {
			pub Name:&'static str,

			pub Route:&'static str,

			pub Extensions:usize,

			pub Count:usize,

			pub Entries:usize,
		}

		/// Every classified contributes section aggregate row sorted by key.
		pub const CONTRIBUTION_SECTIONS:&[ContributionSection] = &[ #(#Section_Rows),* ];

		/// One derived keybinding row: built-in extension manifest and source keybindings.
		#[derive(Clone, Copy, Debug, PartialEq, Eq)]
		pub struct ContributionKeybinding {
			pub Command:&'static str,

			pub Key:&'static str,

			pub When:&'static str,

			pub Platform:&'static str,

			pub Owner:&'static str,
		}

		/// Every derived keybinding row sorted by command, key, when, platform and owner.
		pub const CONTRIBUTION_KEYBINDINGS:&[ContributionKeybinding] = &[ #(#Keybinding_Rows),* ];
	};

	let Body = Hosted::Code::Try_Pretty::Fn(Tokens)
		.expect("contribution registry renders one Rust file");

	format!("{}\n{}", Header("Rust", Model), Body)
}

/// Build one readonly TypeScript interface section with raw member rows.
fn TypeScript_Interface(
	Name: &str,

	Members: &[(&str, &str, bool)],
) -> TypeScript_ModuleSection {
	let Rows: Vec<String> = Members
		.iter()
		.map(|(Field, Kind, Optional)| {
			let Suffix = match Optional {
				true => "?",
				false => "",
			};

			format!("readonly {Field}{Suffix}: {Kind};")
		})
		.collect();

	TypeScript_Section::Declaration(TypeScript_Patch_New(
		TypeScript_PatchBody {
			Name: Name.to_string(),
			Value: TypeScript_Value::Null,
			Kind: TypeScript_DeclareKind::Interface,
			Export: true,
			Doc: None,
			Type: None,
			Members: Rows,
		},
	))
}

/// Convert one typed text value into one TypeScript string value.
fn TypeScript_String(Value: &str) -> TypeScript_Value {
	TypeScript_Value::String(Value.to_string())
}

/// Render the folded TypeScript projection: the typed command dispatch rows,
/// keybinding rows and classified contributes section rows plus the schema,
/// digest, source and count constants.
pub fn Render_TypeScript(Model: &Model) -> String {
	let Gateway_Count = Model
		.Commands
		.iter()
		.filter(|Each| {
			Each.Routed
				|| Each.Handler_Key == "Relay"
				|| !Each.Arguments.is_empty()
		})
		.count();

	let Command_Rows: Vec<TypeScript_Value> = Model
		.Commands
		.iter()
		.map(|Row| {
			TypeScript_Value::Object(vec![
				(String::from("ID"), TypeScript_String(&Row.ID)),
				(String::from("Side"), TypeScript_String(&Row.Side)),
				(String::from("Source"), TypeScript_String(&Row.Source)),
				(String::from("Owner"), TypeScript_String(&Row.Owner)),
				(String::from("Dispatch"), TypeScript_String(&Row.Dispatch)),
				(String::from("Reply"), TypeScript_String(&Row.Reply)),
				(
					String::from("Handler_Key"),
					TypeScript_String(&Row.Handler_Key),
				),
				(String::from("Arguments"), TypeScript_String(&Row.Arguments)),
				(String::from("Routed"), TypeScript_Value::Bool(Row.Routed)),
				(
					String::from("Capability"),
					TypeScript_String(&Row.Capability),
				),
				(String::from("State"), TypeScript_String(&Row.State)),
				(String::from("Reason"), TypeScript_String(&Row.Reason)),
			])
		})
		.collect();

	let Section_Rows: Vec<TypeScript_Value> = Model
		.Sections
		.iter()
		.map(|Row| {
			TypeScript_Value::Object(vec![
				(String::from("Name"), TypeScript_String(&Row.Name)),
				(String::from("Route"), TypeScript_String(&Row.Route)),
				(
					String::from("Extensions"),
					TypeScript_Value::Number(Row.Extensions as f64),
				),
				(
					String::from("Count"),
					TypeScript_Value::Number(Row.Count as f64),
				),
				(
					String::from("Entries"),
					TypeScript_Value::Number(Row.Entries as f64),
				),
			])
		})
		.collect();

	let Keybinding_Rows: Vec<TypeScript_Value> = Model
		.Keybindings
		.iter()
		.map(|Row| {
			TypeScript_Value::Object(vec![
				(String::from("Command"), TypeScript_String(&Row.Command)),
				(String::from("Key"), TypeScript_String(&Row.Key)),
				(String::from("When"), TypeScript_String(&Row.When)),
				(String::from("Platform"), TypeScript_String(&Row.Platform)),
				(String::from("Owner"), TypeScript_String(&Row.Owner)),
			])
		})
		.collect();

	let Command_Of = TypeScript_Section::Const(
		"ContributionCommandOf",

		true,

		None,

		None,

		TypeScript_Value::Raw("(ID: string): ContributionCommand | undefined => {\n\tlet Low = 0;\n\tlet High = CONTRIBUTION_COMMANDS.length - 1;\n\twhile (Low <= High) {\n\t\tconst Middle = (Low + High) >> 1;\n\t\tconst Each = CONTRIBUTION_COMMANDS[Middle]!;\n\t\tif (Each.ID === ID) return Each;\n\t\tif (Each.ID < ID) Low = Middle + 1;\n\t\telse High = Middle - 1;\n\t}\n\treturn undefined;\n}".to_string()),
	);

	let Sections = vec![
		TypeScript_Section::Const(
			"CONTRIBUTION_SCHEMA",
			true,
			None,
			None,
			TypeScript_String(&Model.Schema),
		),
		TypeScript_Section::Const(
			"CONTRIBUTION_DIGEST",
			true,
			None,
			None,
			TypeScript_String(&Model.Digest),
		),
		TypeScript_Section::Const(
			"CONTRIBUTION_SOURCE",
			true,
			None,
			None,
			TypeScript_String(Source_Path),
		),
		TypeScript_Section::Const(
			"CONTRIBUTION_COMMAND_COUNT",
			true,
			None,
			None,
			TypeScript_Value::Number(Model.Commands.len() as f64),
		),
		TypeScript_Section::Const(
			"CONTRIBUTION_GATEWAY_COUNT",
			true,
			None,
			None,
			TypeScript_Value::Number(Gateway_Count as f64),
		),
		TypeScript_Section::Type_Alias(
			"ContributionCommandSource",
			true,
			TypeScript_Type::Union(vec![
				TypeScript_Type::Literal(String::from("Route")),
				TypeScript_Type::Literal(String::from("Extension")),
				TypeScript_Type::Literal(String::from("ExtHostAPI")),
				TypeScript_Type::Literal(String::from("Workbench")),
				TypeScript_Type::Literal(String::from("Reference")),
			]),
		),
		TypeScript_Section::Type_Alias(
			"ContributionCommandOwner",
			true,
			TypeScript_Type::Union(vec![
				TypeScript_Type::Literal(String::from("StockRenderer")),
				TypeScript_Type::Literal(String::from("Mountain")),
				TypeScript_Type::Literal(String::from("ExtHost")),
				TypeScript_Type::Literal(String::from("Disabled")),
			]),
		),
		TypeScript_Section::Type_Alias(
			"ContributionCommandDispatch",
			true,
			TypeScript_Type::Union(vec![
				TypeScript_Type::Literal(String::from("Native")),
				TypeScript_Type::Literal(String::from("Relay")),
				TypeScript_Type::Literal(String::from("ForwardRenderer")),
				TypeScript_Type::Literal(String::from("AwaitedRenderer")),
				TypeScript_Type::Literal(String::from("ExtHostProxy")),
				TypeScript_Type::Literal(String::from("Disabled")),
				TypeScript_Type::Literal(String::from("Discard")),
			]),
		),
		TypeScript_Section::Type_Alias(
			"ContributionCommandReply",
			true,
			TypeScript_Type::Union(vec![
				TypeScript_Type::Literal(String::from("None")),
				TypeScript_Type::Literal(String::from("Reply")),
			]),
		),
		TypeScript_Interface(
			"ContributionCommand",
			&[
				("ID", "string", false),
				("Side", "string", false),
				("Source", "ContributionCommandSource", false),
				("Owner", "ContributionCommandOwner", false),
				("Dispatch", "ContributionCommandDispatch", false),
				("Reply", "ContributionCommandReply", false),
				("Handler_Key", "string", false),
				("Arguments", "string", false),
				("Routed", "boolean", false),
				("Capability", "string", false),
				("State", "string", false),
				("Reason", "string", false),
			],
		),
		TypeScript_Section::Const(
			"CONTRIBUTION_COMMANDS",
			true,
			None,
			Some("readonly ContributionCommand[]"),
			TypeScript_Value::Array(Command_Rows),
		),
		Command_Of,
		TypeScript_Interface(
			"ContributionSection",
			&[
				("Name", "string", false),
				("Route", r#""Typed" | "Stock" | "Unknown""#, false),
				("Extensions", "number", false),
				("Count", "number", false),
				("Entries", "number", false),
			],
		),
		TypeScript_Section::Const(
			"CONTRIBUTION_SECTIONS",
			true,
			None,
			Some("readonly ContributionSection[]"),
			TypeScript_Value::Array(Section_Rows),
		),
		TypeScript_Interface(
			"ContributionKeybinding",
			&[
				("Command", "string", false),
				("Key", "string", false),
				("When", "string", false),
				("Platform", "string", false),
				("Owner", "string", false),
			],
		),
		TypeScript_Section::Const(
			"CONTRIBUTION_KEYBINDINGS",
			true,
			None,
			Some("readonly ContributionKeybinding[]"),
			TypeScript_Value::Array(Keybinding_Rows),
		),
	];

	let Body = TypeScript_Module::Fn(Sections)
		.expect("contribution registry renders one TypeScript module");

	format!("{}\n{}", Header("TypeScript", Model), Body)
}

fn Column_Text(
	Name: &str,

	Value: &str,
) -> Store::Derived::Column::DerivedColumn {
	Store::Derived::Column::DerivedColumn {
		Name: Name.to_string(),

		Value: Store::Derived::Value::DerivedValueEnum::Text(Value.to_string()),
	}
}

fn Column_Flag(
	Name: &str,

	Value: bool,
) -> Store::Derived::Column::DerivedColumn {
	Store::Derived::Column::DerivedColumn {
		Name: Name.to_string(),

		Value: Store::Derived::Value::DerivedValueEnum::Flag(Value),
	}
}

fn Column_Unsigned(
	Name: &str,

	Value: usize,
) -> Store::Derived::Column::DerivedColumn {
	Store::Derived::Column::DerivedColumn {
		Name: Name.to_string(),

		Value: Store::Derived::Value::DerivedValueEnum::Unsigned(Value as u64),
	}
}

fn Column_List(
	Name: &str,

	Value: &[String],
) -> Store::Derived::Column::DerivedColumn {
	Store::Derived::Column::DerivedColumn {
		Name: Name.to_string(),

		Value: Store::Derived::Value::DerivedValueEnum::TextList(
			Value.to_vec(),
		),
	}
}

fn Column_Indices(
	Name: &str,

	Value: &[usize],
) -> Store::Derived::Column::DerivedColumn {
	Column_List(
		Name,
		&Value.iter().map(|Each| Each.to_string()).collect::<Vec<_>>(),
	)
}

/// Build the typed `Derived::ContributionRegistry` rows for the shared store.
///
/// Every command, menu, keybinding, when-clause, configuration, view,
/// activation and classified contributes section row is keyed by its table and
/// index; the command rows carry the typed dispatch contract (source, owner,
/// dispatch, reply, reason).
pub fn Rows(Model: &Model) -> Vec<Store::Derived::Row::DerivedRowType> {
	let Source_Digest = Model.Digest.as_str();

	let Row =
		|Key: String, Values: Vec<Store::Derived::Column::DerivedColumn>| {
			Store::Derived::Row::DerivedRowType {
				Kind:
					Store::Derived::Kind::DerivedKindEnum::ContributionRegistry,

				Key,

				Values,

				Provenance: Derived_Provenance.to_string(),

				Source_Digest: Source_Digest.to_string(),
			}
		};

	let mut Out: Vec<Store::Derived::Row::DerivedRowType> = Vec::new();

	for (Index, Each) in Model.Commands.iter().enumerate() {
		Out.push(Row(
			format!("Command/{Index:05}"),
			vec![
				Column_Text("ID", &Each.ID),
				Column_Text("Side", &Each.Side),
				Column_Text("Derivation", &Each.Derivation),
				Column_List("Derivations", &Each.Derivations),
				Column_Text("Handler_Key", &Each.Handler_Key),
				Column_Text("Arguments", &Each.Arguments),
				Column_Flag("Routed", Each.Routed),
				Column_Text("Owner", &Each.Owner),
				Column_Text("Capability", &Each.Capability),
				Column_Text("State", &Each.State),
				Column_Text("Dispatch", &Each.Dispatch),
				Column_Text("Reply", &Each.Reply),
				Column_Text("Source", &Each.Source),
				Column_Text("Reason", &Each.Reason),
				Column_Text("Route_Owner", &Each.Route_Owner),
				Column_Text("Source_Owner", &Each.Source_Owner),
				Column_List("Modules", &Each.Modules),
				Column_List("Manifest_Owners", &Each.Manifest_Owners),
				Column_List("Enablement", &Each.Enablement),
				Column_Indices("Menus", &Each.Menus),
				Column_Indices("Keybindings", &Each.Keybindings),
				Column_Indices("Views", &Each.Views),
				Column_Unsigned("Menu_Count", Each.Menu_Count),
				Column_Unsigned("Keybinding_Count", Each.Keybinding_Count),
				Column_Unsigned("Activation_Count", Each.Activation_Count),
			],
		));
	}

	for (Index, Each) in Model.Menus.iter().enumerate() {
		Out.push(Row(
			format!("Menu/{Index:05}"),
			vec![
				Column_Text("Menu", &Each.Menu),
				Column_Text("Command", &Each.Command),
				Column_Text("Group", &Each.Group),
				Column_Text("When", &Each.When),
				Column_Text("Owner", &Each.Owner),
				Column_Text("Module", &Each.Module),
				Column_Unsigned("Line", Each.Line as usize),
			],
		));
	}

	for (Index, Each) in Model.Keybindings.iter().enumerate() {
		Out.push(Row(
			format!("Keybinding/{Index:05}"),
			vec![
				Column_Text("Command", &Each.Command),
				Column_Text("Key", &Each.Key),
				Column_Text("When", &Each.When),
				Column_Text("Platform", &Each.Platform),
				Column_Text("Owner", &Each.Owner),
				Column_Text("Module", &Each.Module),
				Column_Unsigned("Line", Each.Line as usize),
			],
		));
	}

	for (Index, Each) in Model.When_Clauses.iter().enumerate() {
		Out.push(Row(
			format!("WhenClause/{Index:05}"),
			vec![
				Column_Text("Expression", &Each.Expression),
				Column_Text("Kind", &Each.Kind),
				Column_Text("Subject", &Each.Subject),
				Column_Text("Owner", &Each.Owner),
			],
		));
	}

	for (Index, Each) in Model.Configurations.iter().enumerate() {
		Out.push(Row(
			format!("Configuration/{Index:05}"),
			vec![
				Column_Text("Key", &Each.Key),
				Column_Text("Type", &Each.Type),
				Column_Text("Scope", &Each.Scope),
				Column_Text("Extension", &Each.Extension),
				Column_Text("Source", &Each.Source),
				Column_Flag("Has_Default", Each.Has_Default),
			],
		));
	}

	for (Index, Each) in Model.Views.iter().enumerate() {
		Out.push(Row(
			format!("View/{Index:05}"),
			vec![
				Column_Text("ID", &Each.ID),
				Column_Text("Container", &Each.Container),
				Column_Text("Name", &Each.Name),
				Column_Text("When", &Each.When),
				Column_Text("Owner", &Each.Owner),
				Column_Text("Module", &Each.Module),
				Column_Unsigned("Line", Each.Line as usize),
			],
		));
	}

	for (Index, Each) in Model.Activations.iter().enumerate() {
		Out.push(Row(
			format!("Activation/{Index:05}"),
			vec![
				Column_Text("Event", &Each.Event),
				Column_Text("Owner", &Each.Owner),
			],
		));
	}

	for (Index, Each) in Model.Sections.iter().enumerate() {
		Out.push(Row(
			format!("Section/{Index:05}"),
			vec![
				Column_Text("Name", &Each.Name),
				Column_Text("Route", &Each.Route),
				Column_Unsigned("Extensions", Each.Extensions),
				Column_Unsigned("Count", Each.Count),
				Column_Unsigned("Entries", Each.Entries),
			],
		));
	}

	Out
}

/// Read the typed route rows from the shared knowledge store; an absent or
/// unreadable store leaves route metadata empty rather than failing the fact
/// stage.
pub fn Read_Routes(StorePath: &Path) -> Vec<Route_Row> {
	match Store::Contract::Route::Read(StorePath) {
		Ok(Rows) => {
			Rows.into_iter()
				.map(|Each| {
					Route_Row {
						Command: Each.Command,

						Handler: Each.Handler,

						Owner: Each.Owner,

						Capability: Each.Capability,

						State: Each.State,
					}
				})
				.collect()
		},

		Err(_) => Vec::new(),
	}
}

fn Refuse_Errors(Model: &Model) -> Result<(), String> {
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

/// Derive once, refuse error findings, write the typed Rust and TypeScript
/// registries when their bytes changed, and return 1.
pub fn Write(
	RustDir: &Path,

	TypeScriptDir: &Path,

	StorePath: &Path,

	Contributions: &Value,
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

	Store::Derived::Replace::Fn(
		StorePath,
		Store::Derived::Kind::DerivedKindEnum::ContributionRegistry,
		&Rows(&Model),
	)?;

	// The Rust and TypeScript registries are independent pure renders of the
	// same model, so they render concurrently on the shared rayon pool; the
	// two files are still written in the original order with identical error
	// precedence and byte-identical content.
	let (Rust_Text, TypeScript_Text) = Render_Both(&Model);

	let Rust_Path = RustDir.join(Artifact_Name);

	Hosted::File::WriteChanged::Fn(&Rust_Path, &Rust_Text).map_err(|Why| {
		format!("contribution projection write {}: {Why}", Rust_Path.display())
	})?;

	let _ = Hosted::Scan::Cache::Invalidate_Any(&Rust_Path);

	let TypeScript_Path = TypeScriptDir.join(TypeScript_Name);

	Hosted::File::WriteChanged::Fn(&TypeScript_Path, &TypeScript_Text)
		.map_err(|Why| {
			format!(
				"contribution projection write {}: {Why}",
				TypeScript_Path.display()
			)
		})?;

	let _ = Hosted::Scan::Cache::Invalidate_Any(&TypeScript_Path);

	Ok(1)
}

/// Re-derive from the same inputs and refuse a stale committed Rust or
/// TypeScript artifact without writing anything.
pub fn Check(
	StorePath: &Path,

	Contributions: &Value,

	Rust_Committed: &str,

	TypeScript_Committed: &str,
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

	// Render both registries concurrently, then verify in the original order so
	// the first finding is the same one a sequential pass reports.
	let (Rust_Text, TypeScript_Text) = Render_Both(&Model);

	if let Some(Finding) = Hosted::Derivation::Drift::Verify_Text(
		Rust_Artifact_Path,
		Rust_Committed,
		&Rust_Text,
		"Rest Fact",
	) {
		return Err(Finding.Detail);
	}

	if let Some(Finding) = Hosted::Derivation::Drift::Verify_Text(
		TypeScript_Artifact_Path,
		TypeScript_Committed,
		&TypeScript_Text,
		"Rest Fact",
	) {
		return Err(Finding.Detail);
	}

	Ok(())
}

/// Render the Rust and TypeScript registries concurrently from one model.
fn Render_Both(Model: &Model) -> (String, String) {
	rayon::join(|| Render_Rust(Model), || Render_TypeScript(Model))
}

#[cfg(test)]
mod Tests {
	use super::*;

	fn Sample() -> Value {
		serde_json::json!({
			"ConfigurationKeys": [],
			"Extensions": [
				{
					"ActivationEvents": ["onCommand:publisher.sample.run", "onView:sample.view"],
					"Commands": ["publisher.sample.run", "publisher.sample.onlyManifest"],
					"ConfigurationDefaults": [],
					"Configurations": [
						{
							"Default": "hello",
							"Description": "Sample setting",
							"Key": "sample.setting",
							"Scope": "window",
							"Type": "string"
						}
					],
					"ID": "publisher.sample",
					"Keybindings": [
						{
							"Command": "publisher.sample.run",
							"Key": "ctrl+shift+r",
							"Platform": "",
							"When": "editorTextFocus"
						}
					],
					"Menus": [
						{
							"Command": "publisher.sample.run",
							"Group": "navigation",
							"Menu": "editor/context",
							"When": "resourceScheme == 'file'"
						}
					],
					"ViewContainers": [{ "ID": "sample.container" }],
					"Views": [
						{
							"Container": "sample.container",
							"ID": "sample.view",
							"Name": "Sample",
							"When": "sample.enabled"
						}
					]
				}
			],
			"Schema": "Land.VSCodeContributions/1",
			"ViewContainers": [],
			"Views": []
		})
	}

	fn Sample_Commands() -> Value {
		serde_json::json!([
			{
				"Derivation": "oxc:toAction",
				"ID": "publisher.sample.run",
				"Line": 10,
				"Module": "vs/sample/run.ts",
				"Side": "browser",
				"SourceSHA256": "00"
			},

			{
				"Derivation": "oxc:toAction",
				"ID": "publisher.sample.run",
				"Line": 20,
				"Module": "vs/sample/other.ts",
				"Side": "browser",
				"SourceSHA256": "11"
			}
		])
	}

	fn Sample_Menus() -> Value {
		serde_json::json!([
			{
				"Command": "publisher.sample.run",
				"Group": "1_run",
				"Line": 30,
				"Module": "vs/sample/run.ts",
				"When": "editorTextFocus"
			}
		])
	}

	fn Sample_Keybindings() -> Value {
		serde_json::json!([
			{
				"Command": "publisher.sample.run",
				"Key": "ctrl+shift+r",
				"Line": 31,
				"Module": "vs/sample/run.ts",
				"Platform": "",
				"When": "editorTextFocus"
			}
		])
	}

	fn Sample_Routes() -> Vec<Route_Row> {
		vec![Route_Row {
			Command: String::from("publisher.sample.run"),

			Handler: String::from("RunSample"),

			Owner: String::from("Mountain"),

			Capability: String::new(),

			State: String::from("Routed"),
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

		assert_eq!(Run.Source, "Route");

		assert_eq!(Run.Dispatch, "Native");

		assert_eq!(Run.Reply, "Reply");

		assert_eq!(Run.Route_Owner, "Mountain");

		assert_eq!(Run.Reason, "");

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
				"Derivation": "oxc:toAction",
				"ID": "publisher.source.only",
				"Line": 1,
				"Module": "vs/sample/source.ts",
				"Side": "browser",
				"SourceSHA256": "22"
			},

			{
				"Derivation": "oxc:toAction",
				"ID": "_workbench.sample",
				"Line": 2,
				"Module": "vs/sample/workbench.ts",
				"Side": "browser",
				"SourceSHA256": "33"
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

		assert_eq!(Source.Source, "Workbench");

		assert_eq!(Source.Owner, "StockRenderer");

		assert_eq!(Source.Dispatch, "ForwardRenderer");

		assert_eq!(Source.Reply, "None");

		let Workbench = Model
			.Commands
			.iter()
			.find(|Each| Each.ID == "_workbench.sample")
			.expect("workbench command");

		assert_eq!(Workbench.Handler_Key, "Relay");

		assert_eq!(Workbench.Arguments, "");

		assert!(!Workbench.Routed);

		assert_eq!(Workbench.Dispatch, "Relay");

		assert_eq!(Workbench.Owner, "StockRenderer");

		assert_eq!(Workbench.Reply, "Reply");

		assert_eq!(Workbench.Source, "Workbench");
	}

	#[test]
	fn Reports_Unresolved_References_As_Warnings() {
		let Menus = serde_json::json!([
			{
				"Command": "publisher.sample.missing",
				"Group": "",
				"Line": 1,
				"Module": "vs/sample/missing.ts",
				"When": ""
			}
		]);

		assert!(
			Derive(
				&Sample(),
				&Sample_Commands(),
				&Menus,
				&Sample_Keybindings(),
				&Sample_Routes(),
			)
			.expect("derive projection")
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

		assert!(Rust.contains("CONTRIBUTION_GATEWAY_COUNT"));

		assert!(Rust.contains("pub enum ContributionCommandDispatch"));

		assert!(Rust.contains("pub enum ContributionCommandOwner"));

		assert!(Rust.contains("pub enum ContributionCommandReply"));

		assert!(Rust.contains("pub enum ContributionCommandSource"));

		assert!(Rust.contains("pub Dispatch: ContributionCommandDispatch"));

		assert!(Rust.contains("const STRINGS: &[&'static str] = &["));

		assert!(Rust.contains(
			"pub const CONTRIBUTION_COMMANDS:&[ContributionCommand] = &Build_Commands();"
		));

		assert!(
			Rust.contains("const fn Build_Commands() -> [ContributionCommand;")
		);

		assert!(Rust.contains("publisher.sample.run"));

		assert!(Rust.contains("RunSample"));

		assert!(Rust.contains("Contribution_Gateway_Routed"));

		assert!(Rust.contains("Contribution_Gateway_Arguments"));

		assert!(Rust.contains("Contribution_Gateway_Index"));

		assert!(!Rust.contains("CONTRIBUTION_MENUS"));

		assert!(!Rust.contains("ContributionMenu"));

		assert!(!Rust.contains("CONTRIBUTION_WORKBENCH_COMMAND_IDS"));

		assert!(Rust.contains(Derived_Provenance));

		let TypeScript = Render_TypeScript(&Model);

		assert!(TypeScript.contains("CONTRIBUTION_SCHEMA"));

		assert!(TypeScript.contains("CONTRIBUTION_DIGEST"));

		assert!(TypeScript.contains("CONTRIBUTION_SOURCE"));

		assert!(TypeScript.contains("export interface ContributionCommand"));

		assert!(TypeScript.contains("export const CONTRIBUTION_COMMANDS"));

		assert!(TypeScript.contains("export type ContributionCommandDispatch"));

		assert!(TypeScript.contains("export const ContributionCommandOf"));

		assert!(TypeScript.contains("CONTRIBUTION_COMMAND_COUNT"));

		assert!(TypeScript.contains("CONTRIBUTION_GATEWAY_COUNT"));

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
					ID: String::from("publisher.sample.run"),
					Module: String::from("vs/sample/run.ts"),
					Line: Some(10),
					SourceSHA256: Some(String::from("00")),
					Side: String::from("browser"),
					Derivation: String::from("oxc:toAction"),
				},
				Store::Contract::Command::Type {
					ID: String::from("publisher.sample.run"),
					Module: String::from("vs/sample/other.ts"),
					Line: Some(20),
					SourceSHA256: Some(String::from("11")),
					Side: String::from("browser"),
					Derivation: String::from("oxc:toAction"),
				},
			],
		)
		.expect("seed commands");

		Store::Inventory::Menu::Write(
			&Store,
			&[Store::Inventory::Menu::Type {
				Command: String::from("publisher.sample.run"),
				Group: String::from("1_run"),
				When: String::from("editorTextFocus"),
				Module: String::from("vs/sample/run.ts"),
				Line: Some(30),
			}],
		)
		.expect("seed menus");

		Store::Inventory::Keybinding::Write(
			&Store,
			&[Store::Inventory::Keybinding::Type {
				Command: String::from("publisher.sample.run"),
				Key: String::from("ctrl+shift+r"),
				When: String::from("editorTextFocus"),
				Platform: String::new(),
				Module: String::from("vs/sample/run.ts"),
				Line: Some(31),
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

		assert!(Check(&Store, &Sample(), &Rust, &TypeScript).is_ok());

		assert!(Check(&Store, &Sample(), &Rust, "stale").is_err());

		let _ = std::fs::remove_dir_all(&Facts);
	}

	#[test]
	fn Parallel_Render_Both_Matches_Sequential_Renders() {
		let Model = Derive(
			&Sample(),
			&Sample_Commands(),
			&Sample_Menus(),
			&Sample_Keybindings(),
			&[],
		)
		.expect("derive projection");

		let Sequential = (Render_Rust(&Model), Render_TypeScript(&Model));

		assert_eq!(Render_Both(&Model), Sequential);

		let Concurrent: Vec<(String, String)> = std::thread::scope(|Scope| {
			let Handles: Vec<_> =
				(0..4).map(|_| Scope.spawn(|| Render_Both(&Model))).collect();

			Handles
				.into_iter()
				.map(|Handle| Handle.join().expect("render worker"))
				.collect()
		});

		for Each in Concurrent {
			assert_eq!(
				Each, Sequential,
				"parallel render bytes equal the sequential renders"
			);
		}
	}

	#[test]
	fn Classifies_Commands_From_Typed_Rows_Without_Hand_Lists() {
		let Commands = serde_json::json!([
			{
				"Derivation": "oxc:toAction",
				"ID": "workbench.sample.public",
				"Line": 1,
				"Module": "src/vs/workbench/browser/actions/sampleActions.ts",
				"Side": "browser"
			},

			{
				"Derivation": "oxc:APICommand",
				"ID": "vscode.executeSampleProvider",
				"Line": 2,
				"Module": "src/vs/workbench/api/common/extHostApiCommands.ts",
				"Side": "both"
			},

			{
				"Derivation": "oxc:registerCommand",
				"ID": "_validateSampleWhenClauses",
				"Line": 3,
				"Module": "src/vs/workbench/api/common/extHostApiCommands.ts",
				"Side": "both"
			},

			{
				"Derivation": "oxc:registerCommand",
				"ID": "_executeSampleProvider",
				"Line": 4,
				"Module": "src/vs/editor/contrib/sample/browser/getSample.ts",
				"Side": "browser"
			},

			{
				"Derivation": "oxc:APICommandTarget",
				"ID": "_executeSampleProvider",
				"Line": 5,
				"Module": "src/vs/workbench/api/common/extHostApiCommands.ts",
				"Side": "both"
			},

			{
				"Derivation": "oxc:registerCommand",
				"ID": "testing.startContinuousSampleRun",
				"Line": 6,
				"Module": "src/vs/workbench/contrib/testing/browser/testing.contribution.ts",
				"Side": "browser"
			},

			{
				"Derivation": "oxc:APICommandTarget",
				"ID": "testing.startContinuousSampleRun",
				"Line": 7,
				"Module": "src/vs/workbench/api/common/extHostApiCommands.ts",
				"Side": "both"
			},

			{
				"Derivation": "oxc:registerCommand",
				"ID": "sample.multiSide",
				"Line": 8,
				"Module": "src/vs/workbench/node/sample.ts",
				"Side": "node"
			},

			{
				"Derivation": "oxc:registerCommand",
				"ID": "sample.multiSide",
				"Line": 9,
				"Module": "src/vs/workbench/browser/sample.ts",
				"Side": "browser"
			},

			{
				"Derivation": "oxc:toAction",
				"ID": "_workbench.sample",
				"Line": 10,
				"Module": "src/vs/workbench/browser/workbench.ts",
				"Side": "browser"
			}
		]);

		let Routes = vec![
			Route_Row {
				Command: String::from("workbench.sample.relay"),

				Handler: String::from("CloseSample"),

				Owner: String::from("Sky"),

				Capability: String::from("CommandRelay"),

				State: String::from("Routed"),
			},
			Route_Row {
				Command: String::from("workbench.sample.disabled"),

				Handler: String::from("IgnoredSample"),

				Owner: String::from("Mountain"),

				Capability: String::new(),

				State: String::from("Refused"),
			},
			Route_Row {
				Command: String::from("workbench.sample.routed"),

				Handler: String::from("RunSample"),

				Owner: String::from("Mountain"),

				Capability: String::new(),

				State: String::from("Routed"),
			},
		];

		let Model = Derive(
			&Sample(),
			&Commands,
			&Value::Array(Vec::new()),
			&Value::Array(Vec::new()),
			&Routes,
		)
		.expect("derive dispatch");

		fn Find<'A>(Model: &'A Model, ID: &str) -> &'A Command {
			Model
				.Commands
				.iter()
				.find(|Each| Each.ID == ID)
				.expect("command row")
		}

		let Public = Find(&Model, "workbench.sample.public");

		assert_eq!(Public.Source, "Workbench");

		assert_eq!(Public.Owner, "StockRenderer");

		assert_eq!(Public.Dispatch, "ForwardRenderer");

		assert_eq!(Public.Reply, "None");

		let Api = Find(&Model, "vscode.executeSampleProvider");

		assert_eq!(Api.Source, "ExtHostAPI");

		assert_eq!(Api.Owner, "ExtHost");

		assert_eq!(Api.Dispatch, "ExtHostProxy");

		assert_eq!(Api.Reply, "Reply");

		let ExtHostModule = Find(&Model, "_validateSampleWhenClauses");

		assert_eq!(ExtHostModule.Source, "ExtHostAPI");

		assert_eq!(ExtHostModule.Dispatch, "ExtHostProxy");

		let Target = Find(&Model, "_executeSampleProvider");

		assert_eq!(Target.Source, "Workbench");

		assert_eq!(Target.Owner, "StockRenderer");

		assert_eq!(Target.Dispatch, "AwaitedRenderer");

		assert_eq!(Target.Reply, "Reply");

		assert_eq!(Target.Side, "both");

		assert!(
			Target
				.Derivations
				.iter()
				.any(|Each| Each.as_str() == "oxc:APICommandTarget")
		);

		assert!(
			Target
				.Derivations
				.iter()
				.any(|Each| Each.as_str() == "oxc:registerCommand")
		);

		let Continuous = Find(&Model, "testing.startContinuousSampleRun");

		assert_eq!(Continuous.Source, "Workbench");

		assert_eq!(Continuous.Dispatch, "AwaitedRenderer");

		let Multi = Find(&Model, "sample.multiSide");

		assert_eq!(Multi.Side, "both");

		assert_eq!(Multi.Dispatch, "ForwardRenderer");

		let OnlyManifest = Find(&Model, "publisher.sample.onlyManifest");

		assert_eq!(OnlyManifest.Source, "Extension");

		assert_eq!(OnlyManifest.Owner, "ExtHost");

		assert_eq!(OnlyManifest.Dispatch, "ExtHostProxy");

		assert_eq!(OnlyManifest.Reply, "Reply");

		assert_eq!(OnlyManifest.Side, "unknown");

		let Workbench = Find(&Model, "_workbench.sample");

		assert_eq!(Workbench.Source, "Workbench");

		assert_eq!(Workbench.Dispatch, "Relay");

		assert_eq!(Workbench.Handler_Key, "Relay");

		let Relay = Find(&Model, "workbench.sample.relay");

		assert_eq!(Relay.Source, "Route");

		assert_eq!(Relay.Owner, "StockRenderer");

		assert_eq!(Relay.Dispatch, "Relay");

		assert_eq!(Relay.Reply, "Reply");

		assert_eq!(Relay.Route_Owner, "Sky");

		let Routed = Find(&Model, "workbench.sample.routed");

		assert_eq!(Routed.Source, "Route");

		assert_eq!(Routed.Owner, "Mountain");

		assert_eq!(Routed.Dispatch, "Native");

		let Disabled = Find(&Model, "workbench.sample.disabled");

		assert_eq!(Disabled.Owner, "Disabled");

		assert_eq!(Disabled.Dispatch, "Disabled");

		assert_eq!(Disabled.Reply, "None");

		assert_eq!(Disabled.Reason, "route-state-refused");

		assert!(Model.Findings.iter().all(|Each| Each.Severity != "Error"));
	}

	#[test]
	fn Refuses_Native_Commands_Without_Handler_Keys() {
		let Commands = serde_json::json!([{
			"Derivation": "oxc:toAction",
			"ID": "workbench.sample.routed",
			"Line": 1,
			"Module": "src/vs/workbench/browser/sample.ts",
			"Side": "browser"
		}]);

		let Routes = vec![Route_Row {
			Command: String::from("workbench.sample.routed"),

			Handler: String::new(),

			Owner: String::from("Mountain"),

			Capability: String::new(),

			State: String::from("Routed"),
		}];

		let Model = Derive(
			&Sample(),
			&Commands,
			&Value::Array(Vec::new()),
			&Value::Array(Vec::new()),
			&Routes,
		)
		.expect("derive projection with findings");

		assert!(Model.Findings.iter().any(|Each| {
			Each.Code == "NativeCommandWithoutHandler"
				&& Each.Severity == "Error"
		}));
	}

	#[test]
	fn Validation_Finds_Missing_Catalog_Ids_And_Empty_Classifications() {
		let mut Findings: Vec<Finding> = Vec::new();

		let Commands = vec![Command {
			ID: String::from("sample.command"),
			..Command::default()
		}];

		let mut Catalog: BBTreeSet<String> = BBTreeSet::new();

		Catalog.insert(String::from("sample.command"));

		Catalog.insert(String::from("sample.catalogOnly"));

		Validate_Dispatch(&Commands, &Catalog, &mut Findings);

		assert!(Findings.iter().any(|Each| {
			Each.Code == "MissingCatalogCommand" && Each.Severity == "Error"
		}));

		assert!(Findings.iter().any(|Each| {
			Each.Code == "UnknownCommandSide" && Each.Severity == "Error"
		}));

		assert!(Findings.iter().any(|Each| {
			Each.Code == "UnknownCommandDispatch" && Each.Severity == "Error"
		}));
	}

	#[test]
	fn Classifies_Contributes_Sections_And_Gates_Unknown_Or_Mismatched_Rows() {
		let mut Fact = Sample();

		Fact["Extensions"][0]["Sections"] = serde_json::json!([
			{"Count": 1, "Name": "commands"},

			{"Count": 1, "Name": "problemMatchers"}
		]);

		Fact["Extensions"][0]["SectionEntries"] = serde_json::json!([
			{"Group": "", "ID": "publisher.sample.run", "Index": 0, "Section": "commands", "Value": {"command": "publisher.sample.run"}},

			{"Group": "", "ID": "matcher.one", "Index": 0, "Section": "problemMatchers", "Value": {"name": "matcher.one"}}
		]);

		let Model = Derive(
			&Fact,
			&Sample_Commands(),
			&Sample_Menus(),
			&Sample_Keybindings(),
			&Sample_Routes(),
		)
		.expect("derive projection");

		let Commands = Model
			.Sections
			.iter()
			.find(|Each| Each.Name == "commands")
			.expect("commands section row");

		assert_eq!(Commands.Route, "Typed");

		assert_eq!(Commands.Extensions, 1);

		assert_eq!(Commands.Count, 1);

		assert_eq!(Commands.Entries, 1);

		let Matchers = Model
			.Sections
			.iter()
			.find(|Each| Each.Name == "problemMatchers")
			.expect("problem matchers section row");

		assert_eq!(Matchers.Route, "Stock");

		let Rust = Render_Rust(&Model);

		assert!(Rust.contains("CONTRIBUTION_KEYBINDINGS"));

		assert!(Rust.contains("CONTRIBUTION_SECTIONS"));

		assert!(Rust.contains("ContributionKeybinding"));

		let TypeScript = Render_TypeScript(&Model);

		assert!(TypeScript.contains("CONTRIBUTION_KEYBINDINGS"));

		assert!(TypeScript.contains("CONTRIBUTION_SECTIONS"));

		let mut Unknown = Fact.clone();

		Unknown["Extensions"][0]["Sections"][1]["Name"] =
			serde_json::json!("unknownSection");

		Unknown["Extensions"][0]["SectionEntries"][1]["Section"] =
			serde_json::json!("unknownSection");

		let Unknown_Model = Derive(
			&Unknown,
			&Sample_Commands(),
			&Sample_Menus(),
			&Sample_Keybindings(),
			&Sample_Routes(),
		)
		.expect("derive unknown section");

		assert!(Unknown_Model.Findings.iter().any(|Each| {
			Each.Code == "UnknownContributionSection"
				&& Each.Severity == "Error"
		}));

		let mut Mismatch = Fact.clone();

		Mismatch["Extensions"][0]["Sections"][0]["Count"] =
			serde_json::json!(2);

		let Mismatch_Model = Derive(
			&Mismatch,
			&Sample_Commands(),
			&Sample_Menus(),
			&Sample_Keybindings(),
			&Sample_Routes(),
		)
		.expect("derive mismatched section");

		assert!(Mismatch_Model.Findings.iter().any(|Each| {
			Each.Code == "SectionEntryCountMismatch" && Each.Severity == "Error"
		}));
	}
}

use std::{fmt::Write as _, path::Path};

use bbtree::unsync::{BBTreeMap, BBTreeSet};
use quote::quote;
use Syntactic::TypeScript::{
	Emit::{Module as TypeScript_Module, Section as TypeScript_Section},
	Model::{
		Declare::{
			Kind::DeclareKindEnum as TypeScript_DeclareKind,
			Patch::{
				Body as TypeScript_PatchBody,
				New as TypeScript_Patch_New,
			},
		},
		Module::Section::ModuleSection as TypeScript_ModuleSection,
		Type::TypeScriptModelEnum as TypeScript_Type,
		Value::ModelValueEnum as TypeScript_Value,
	},
};
use serde_json::Value;

use super::ConfigurationModel::Finding;
