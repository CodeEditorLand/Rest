//! # Fact::Scan::Collect: one file, read once, every collector fed
//!
//! ## Contract
//!
//! - `Fn(<Path>, <Relative>, <Text>, <Kinds>, <Enums>) -> Partial::Struct`:
//!   receives one candidate file's already-read text (the caller reads once),
//!   digests it once, parses it once with OXC and runs every collector over the
//!   same AST.
//! - `MUST` set `Module` to `<Relative>` before inspecting the text, so a
//!   skipped file still names its file (mechanism: assignment before the
//!   `Option` match).
//! - `MUST` set `SourceSHA256` and `Side` on Services, Channels, Schemas,
//!   Proxies, Conditions and Commands (mechanism: row assignment).
//! - Refuses a missing read (`None`) or parse diagnostic as a scan: `Skipped`
//!   is 1 and `Scanned` stays 0 (mechanism: `let Some`/early return).
//! - Refuses a record without its module: every row gets `Module` (mechanism:
//!   per-row assignment).
//!
//! ## Limits
//!
//! - Keybindings, ExtensionPoints, Menus, StateFamilies and Events carry
//!   `Module` (and a line) only; their row shapes have no digest or side.
//! - Keybindings and extension points are interpreted from generic matcher
//!   hits; menus are read by `Fact::Member::Menus::Fn` because the
//!   `appendMenuItems` array form carries no `1.command` (the `Menus`
//!   `FactKind` row still counts in `Matched`); a `FactKind` row other than
//!   `Keybindings`, `ExtensionPoints`, `Menus`, `ChannelUse`,
//!   `RemoteServiceMain` or `RemoteServiceShared` contributes only to
//!   `Matched`.
//! - Does not filter test fixtures; the caller's file list decides selection.
//!
//! Because: each fact once had its own walk, read, hash and parse of the whole
//! tree; the caller reads each file once, and the parse happens here and, for
//! `enum `-bearing text only, in the enum pre-pass.

/// Collect every fact one file contributes.
pub fn Fn(
	Path:&Path,

	Relative:&str,

	Text:Option<&str>,

	Kinds:&[Store::Knowledge::FactKind::Type],

	Enums:&bbtree::unsync::BBTreeMap<String, String>,
) -> Partial::Struct {

	let mut Out = Partial::Struct::default();

	Out.Module = Relative.to_string();

	let Some(Text) = Text else {
		Out.Skipped = 1;

		return Out;
	};

	let SHA = Projective::File::Digest_Of::Fn(Text);

	let Allocator = Allocator::default();

	let Parsed = Syntactic::TypeScript::Parse::File::Fn(
		&Allocator,

		Text,

		&Path.to_string_lossy(),
	);

	if !Parsed.diagnostics.is_empty() {
		Out.Skipped = 1;

		return Out;
	}

	Out.Scanned = 1;

	let Side = crate::Fact::Declaration::Services::Side_Of::Fn(Relative);

	let (Found, Names) = crate::Fact::Declaration::Services::From_With::Fn(
		Text,

		&Parsed.program,

		Kinds,
	);

	for mut One in Found {
		One.Module = Relative.to_string();

		One.SourceSHA256 = Some(SHA.clone());

		One.Side = Side.clone();

		Out.Services.push(One);
	}

	for Name in Names {
		Out.References.push((Name, Relative.to_string()));
	}

	for mut One in crate::Fact::Declaration::Channels::From_With::Fn(
		Text,

		&Parsed.program,

		Kinds,

		Enums,
	) {
		One.Module = Relative.to_string();

		One.SourceSHA256 = Some(SHA.clone());

		One.Side = Side.clone();

		Out.Channels.push(One);
	}

	for mut One in
		crate::Fact::Declaration::Schemas::From::Fn(Text, &Parsed.program)

	{
		One.ID = format!("{}#{}", Relative, One.Name);

		One.Module = Relative.to_string();

		One.SourceSHA256 = Some(SHA.clone());

		One.Side = Side.clone();

		Out.Schemas.push(One);
	}

	for mut One in crate::Fact::Declaration::Proxies::From_With::Fn(
		Text,

		&Parsed.program,

		Kinds,
	) {
		One.Module = Relative.to_string();

		One.SourceSHA256 = Some(SHA.clone());

		One.Side = Side.clone();

		Out.Proxies.push(One);
	}

	for mut One in
		crate::Fact::Declaration::Conditions::From::Fn(Text, &Parsed.program)

	{
		One.Module = Relative.to_string();

		One.SourceSHA256 = Some(SHA.clone());

		One.Side = Side.clone();

		Out.Conditions.push(One);
	}

	for mut One in crate::Fact::Declaration::Commands::From::With(
		Text,

		&Parsed.program,

		Enums,
	) {
		One.Module = Relative.to_string();

		One.SourceSHA256 = Some(SHA.clone());

		One.Side = Side.clone();

		Out.Commands.push(One);
	}

	// The prompt and agent folders are upstream knowledge: the collector runs
	// only on the one pointer file and resolves its own constants and arrays.
	if Relative
		.ends_with(crate::Fact::Upstream::PromptLocations::Pointer::Const)

	{
		Out.PromptLocations.extend(
			crate::Fact::Upstream::PromptLocations::Fn::Fn(
				Text,

				&Parsed.program,

				Relative,
			),
		);
	}

	// The managed-settings and workspace paths are upstream constants: the
	// collector runs only on the pointer files and resolves each requested
	// symbol through the file's own constant table.
	if crate::Fact::Upstream::Constants::Matches::Fn(Relative) {
		Out.Constants.extend(crate::Fact::Upstream::Constants::Fn(
			Text,

			&Parsed.program,

			Relative,
		));
	}

	// Keybindings and extension points are rows of `FactKind`, interpreted by
	// the one generic matcher: no bespoke visitor per family. Menus are read
	// by their own collector because the array form carries no `1.command`.
	for Hit in crate::Fact::Analysis::Match::Entry::From_With::Fn(
		Text,

		&Parsed.program,

		Kinds,

		Enums,
	) {
		*Out.Matched.entry(Hit.ID.clone()).or_insert(0) += 1;

		let Prop = |Name:&str| {
			R!(Hit.Props
				.iter()
				.find(|(Key, _)| Key == Name)
				.map(|(_, Text)| Text.clone())
				|> Default)
		};

		match Hit.ID.as_str() {
			"Keybindings" => {
				let mut Key = Prop("primary");

				if Key.is_empty() {
					Key = Prop("keybinding");
				}

				if Key.is_empty() {
					Key = Prop("secondary");
				}

				if Hit.Key.is_empty() || Key.is_empty() {
					continue;
				}

				Out.Keybindings.push(Store::Inventory::Keybinding::Type {
					Command:Hit.Key.clone(),

					Key,

					Line:Some(Hit.Call_Line),

					Module:Relative.to_string(),

					Platform:Prop("platform"),

					When:Prop("when"),
				});
			},

			"ExtensionPoints" => {
				Out.ExtensionPoints.push(
					Store::Interface::ExtensionPoint::Type {
						ID:Hit.Key.clone(),

						Line:Some(Hit.Line),

						Module:Relative.to_string(),

						Owner:Relative.to_string(),
					},
				);
			},

			"Menus" => {},

			"ChannelUse" => {
				let Plane = String::from("RendererMain");

				let Mechanism = String::from("getChannel");

				Out.Surfaces.push(Store::Inventory::Surface::Type {
					Derivation:String::from("oxc:getChannel"),

					ID:Store::Inventory::Surface::ID_Of::Fn(
						&Plane, &Mechanism, &Hit.Key, "",
					),

					Key:Hit.Key.clone(),

					Mechanism,

					Method:String::new(),

					Owner:String::new(),

					Plane,

					Provider:String::from("Unknown"),

					Signature:String::new(),

					Source:format!("{Relative}:{}", Hit.Call_Line),

					Status:String::from("Derived"),
				});
			},

			"RemoteServiceMain" | "RemoteServiceShared" => {
				let (Plane, Mechanism) = match Hit.ID.as_str() {
					"RemoteServiceMain" => {
						(
							String::from("RendererMain"),

							String::from("registerMainProcessRemoteService"),
						)
					},

					_ => {
						(
							String::from("SharedProcess"),

							String::from("registerSharedProcessRemoteService"),
						)
					},
				};

				Out.Surfaces.push(Store::Inventory::Surface::Type {
					Derivation:format!("oxc:{}", Hit.ID),

					ID:Store::Inventory::Surface::ID_Of::Fn(
						&Plane, &Mechanism, &Hit.Key, "",
					),

					Key:Hit.Key.clone(),

					Mechanism,

					Method:String::new(),

					Owner:String::new(),

					Plane,

					Provider:String::from("Unknown"),

					Signature:String::new(),

					Source:format!("{Relative}:{}", Hit.Call_Line),

					Status:String::from("Derived"),
				});
			},

			_ => {},
		}
	}

	for mut One in
		crate::Fact::Member::Menus::Fn::Fn(Text, &Parsed.program, Enums)

	{
		One.Module = Relative.to_string();

		Out.Menus.push(One);
	}

	Out.Surfaces.extend(crate::Fact::Surface::IPCRendererUse::From::Fn(
		Text,

		&Parsed.program,

		Relative,

		Enums,
	));

	Out.Surfaces.extend(crate::Fact::Surface::ChannelCall::From::Fn(
		Text,

		&Parsed.program,

		Relative,

		Enums,
	));

	Out.Surfaces.extend(crate::Fact::Surface::VSCodeAPI::From::Fn(
		Text,

		&Parsed.program,

		Relative,
	));

	for mut One in
		crate::Fact::Member::StateFamilies::From::Fn(Text, &Parsed.program)

	{
		One.Module = Relative.to_string();

		Out.StateFamilies.push(One);
	}

	for mut One in crate::Fact::Member::Events::From::Fn(Text, &Parsed.program)

	{
		One.Module = Relative.to_string();

		Out.Events.push(One);
	}

	Out.Mined
		.extend(crate::Fact::Analysis::Mine::From::Fn(Text, &Parsed.program));

	Out
}

use std::path::Path;

use Syntactic::TypeScript::Oxc::Allocator;

use super::Partial;
