//! # Facts::Scan::Collect: one file, read once, every collector fed
//!
//! ## What this is
//!
//! Reads one candidate file, digests it once, parses it once with OXC, and
//! runs every collector over the same AST: services, channels, schemas,
//! proxies, conditions, commands, the generic `FactKind` matcher (keybindings,
//! extension points, menus), state families, events and mined motifs.
//!
//! ## Why it exists
//!
//! Each fact used to have its own walk, read, hash and parse of all 8,823
//! files. One function per file is where that is made true: the parse happens
//! here and nowhere else in the scan.
//!
//! ## What it refuses
//!
//! - A file that does not parse: counted as skipped (`Skipped = 1`), never
//!   guessed at.
//! - A read failure counted as scanned: `Scanned` stays 0 when the read fails.
//! - A record without its module: every row carries `Module`; the families
//!   whose row type has `SourceSha256`/`Side` (Services, Channels, Schemas,
//!   Proxies, Conditions, Commands) carry those too - Keybindings,
//!   ExtensionPoints, Menus, StateFamilies and Events carry `Module` (and a
//!   line) only, by their record shape.

use std::path::Path;

use oxc_allocator::Allocator;
use oxc_parser::Parser;

use super::Partial;

/// Collect every fact one file contributes.
pub fn Fn(
	Path:&Path,

	Relative:&str,

	Kinds:&[Store::FactKind::Type],

	Enums:&std::collections::HashMap<String, String>,
) -> Partial::Struct {
	let mut Out = Partial::Struct::default();

	Out.Module = Relative.to_string();

	let Text = R!(Take_Ok_Or(std::fs::read_to_string(Path), Each, _, {
		Out.Skipped = 1;

		return Out;
	}));

	let SHA = Store::Model::Digest_Of(&Text);

	let Allocator = Allocator::default();

	let Kind = crate::Classify::SourceType::Fn(&Path.to_string_lossy());

	let Parsed = Parser::new(&Allocator, &Text, Kind).parse();

	if !Parsed.diagnostics.is_empty() {
		Out.Skipped = 1;

		return Out;
	}

	Out.Scanned = 1;

	let Side = crate::Facts::Services::Side_Of(Relative);

	let (Found, Names) = crate::Facts::Services::From(&Text, &Parsed.program);

	for mut One in Found {
		One.Module = Relative.to_string();

		One.SourceSha256 = Some(SHA.clone());

		One.Side = Side.clone();

		Out.Services.push(One);
	}

	for Name in Names {
		Out.References.push((Name, Relative.to_string()));
	}

	for mut One in
		crate::Facts::Channels::From_With(&Text, &Parsed.program, Enums)
	{
		One.Module = Relative.to_string();

		One.SourceSha256 = Some(SHA.clone());

		One.Side = Side.clone();

		Out.Channels.push(One);
	}

	for mut One in crate::Facts::Schemas::From(&Text, &Parsed.program) {
		One.Id = format!("{}#{}", Relative, One.Name);

		One.Module = Relative.to_string();

		One.SourceSha256 = Some(SHA.clone());

		One.Side = Side.clone();

		Out.Schemas.push(One);
	}

	for mut One in crate::Facts::Proxies::From(&Text, &Parsed.program) {
		One.Module = Relative.to_string();

		One.SourceSha256 = Some(SHA.clone());

		One.Side = Side.clone();

		Out.Proxies.push(One);
	}

	for mut One in crate::Facts::Conditions::From(&Text, &Parsed.program) {
		One.Module = Relative.to_string();

		One.SourceSha256 = Some(SHA.clone());

		One.Side = Side.clone();

		Out.Conditions.push(One);
	}

	for mut One in crate::Facts::Commands::From(&Text, &Parsed.program) {
		One.Module = Relative.to_string();

		One.SourceSha256 = Some(SHA.clone());

		One.Side = Side.clone();

		Out.Commands.push(One);
	}

	// Keybindings, extension points and menus are rows of `FactKind`,
	// interpreted by the one generic matcher: no bespoke visitor per family.
	for Hit in
		crate::Facts::Match::From_With(&Text, &Parsed.program, Kinds, Enums)
	{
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

				Out.Keybindings.push(Store::Keybinding::Type {
					Command:Hit.Key.clone(),

					Key,

					When:Prop("when"),

					Platform:Prop("platform"),

					Module:Relative.to_string(),

					Line:Some(Hit.Call_Line),
				});
			},

			"ExtensionPoints" => {
				Out.ExtensionPoints.push(Store::ExtensionPoint::Type {
					Id:Hit.Key.clone(),

					Owner:Relative.to_string(),

					Module:Relative.to_string(),

					Line:Some(Hit.Line),
				});
			},

			"Menus" => {
				Out.Menus.push(Store::Menu::Type {
					Command:Hit.Key.clone(),

					Group:Prop("group"),

					When:Prop("when"),

					Module:Relative.to_string(),

					Line:Some(Hit.Call_Line),
				});
			},

			"ChannelUse" => {
				let Plane = String::from("RendererMain");

				let Mechanism = String::from("getChannel");

				Out.Surfaces.push(Store::Surface::Type {
					Id:Store::Surface::Id_Of(&Plane, &Mechanism, &Hit.Key, ""),

					Plane,

					Mechanism,

					Key:Hit.Key.clone(),

					Method:String::new(),

					Signature:String::new(),

					Owner:String::new(),

					Provider:String::from("Unknown"),

					Source:format!("{Relative}:{}", Hit.Call_Line),

					Status:String::from("Derived"),

					Derivation:String::from("oxc:getChannel"),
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

				Out.Surfaces.push(Store::Surface::Type {
					Id:Store::Surface::Id_Of(&Plane, &Mechanism, &Hit.Key, ""),

					Plane,

					Mechanism,

					Key:Hit.Key.clone(),

					Method:String::new(),

					Signature:String::new(),

					Owner:String::new(),

					Provider:String::from("Unknown"),

					Source:format!("{Relative}:{}", Hit.Call_Line),

					Status:String::from("Derived"),

					Derivation:format!("oxc:{}", Hit.ID),
				});
			},

			_ => {},
		}
	}

	Out.Surfaces.extend(crate::Facts::IpcRendererUse::From(
		&Text,
		&Parsed.program,
		Relative,
		Enums,
	));

	Out.Surfaces.extend(crate::Facts::ChannelCall::From(
		&Text,
		&Parsed.program,
		Relative,
		Enums,
	));

	Out.Surfaces.extend(crate::Facts::VscodeApi::From(
		&Text,
		&Parsed.program,
		Relative,
	));

	for mut One in crate::Facts::StateFamilies::From(&Text, &Parsed.program) {
		One.Module = Relative.to_string();

		Out.StateFamilies.push(One);
	}

	for mut One in crate::Facts::Events::From(&Text, &Parsed.program) {
		One.Module = Relative.to_string();

		Out.Events.push(One);
	}

	Out.Mined.extend(crate::Facts::Mine::From(&Text, &Parsed.program));

	Out
}
