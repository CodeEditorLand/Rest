//! # CLI::Dispatch::Match: the branch over the verbs
//!
//! ## What this is
//!
//! Dispatches one already-parsed surface: the `compile` verb hands its typed
//! options to `Compiler::Run::Fn`, the `watch` verb hands the same options to
//! `Compiler::Watch::Fn`, and the absence of a verb walks the tree and builds
//! each entry.
//!
//! ## Why it exists
//!
//! A probe can dispatch an argument vector without a process to read, which is
//! why the parse and the branch are separate addresses.
//!
//! ## What it refuses
//!
//! - A second parse: the matches arrive already parsed.
//! - A silent fallback: a missing required value is a panic with a named
//!   message, and a failed compile returns the error to the caller.
//! - A flag one verb honours and the other drops: both build their options
//!   through `Dispatch::Options::Fn`.

use std::path::PathBuf;

use clap::ArgMatches;

use crate::{
	CLI::{Entry, Parallel, Sequential},
	Compiler,
	Configuration,
};
use super::Options;

/// Dispatch one already-parsed command surface.
pub async fn Fn(Matches:ArgMatches) -> anyhow::Result<()> {
	// `artifact` is a placement, not a compilation: it reads a declared
	// candidate set and realises it, so it returns before the compile/watch
	// branch rather than joining their shared options.
	if Matches.subcommand_matches("reach").is_some() {
		let Flavor = crate::Server::Product();

		return match Flavor.Entries() {
			Some(Entries) => {
				crate::Reach::Fn(&crate::Layout::Default::Fn(), Entries)
			},

			None => {
				eprintln!(
					"refused	reach has no entry set for Product={} (declared, \
					 not implemented)",
					Flavor.As_str()
				);

				Ok(())
			},
		};
	}

	if Matches.subcommand_matches("land").is_some() {
		return crate::Land::Fn().await;
	}

	if Matches.subcommand_matches("facts").is_some() {
		// A facts-only pass: one OXC walk over the pinned source, writing the
		// state-family and event tables - no tree rebuild.
		let Store = R!(std::env::var("LAND_STORE")
			|> Or(String::from("../../Target/Knowledge.redb")));

		let mut Kinds = crate::Facts::Kinds::Defaults();

		for Row in R!(Store::FactKind::Read(std::path::Path::new(&Store))
			|> Default)
		{
			if Row.Claimed && !Kinds.iter().any(|Each| Each.Id == Row.Id) {
				Kinds.push(Row);
			}
		}

		let Outcome =
			crate::Facts::Scan::With(&crate::Layout::Default::Fn(), &Kinds)?;

		let Matched = Outcome
			.Matched
			.iter()
			.map(|(Id, Count)| format!("{Id}={Count}"))
			.collect::<Vec<_>>()
			.join(" ");

		println!("matched	{Matched}");

		match Store::StateFamily::Write(
			std::path::Path::new(&Store),
			&Outcome.StateFamilies,
		) {
			Ok(Count) => {
				println!(
					"statefamilies	{Count} record(s) written ({} scanned, {} \
					 skipped)",
					Outcome.Scanned, Outcome.Skipped
				)
			},

			Err(Why) => eprintln!("not written: {Why}"),
		}

		match Store::Event::Write(std::path::Path::new(&Store), &Outcome.Events)
		{
			Ok(Count) => {
				println!("events	{Count} record(s) written")
			},

			Err(Why) => eprintln!("not written: {Why}"),
		}

		match Store::Keybinding::Write_With(
			std::path::Path::new(&Store),
			&Outcome.Keybindings,
			Outcome.Scanned,
			Outcome.Skipped,
			"rest:oxc:registerKeybinding",
			"keybindings",
		) {
			Ok(Count) => {
				println!(
					"keybindings\t{Count} record(s) written ({} scanned, {} \
					 skipped)",
					Outcome.Scanned, Outcome.Skipped
				)
			},

			Err(Why) => eprintln!("not written: {Why}"),
		}

		match Store::ExtensionPoint::Write_With(
			std::path::Path::new(&Store),
			&Outcome.ExtensionPoints,
			Outcome.Scanned,
			Outcome.Skipped,
			"rest:oxc:registerExtensionPoint",
			"extensionpoints",
		) {
			Ok(Count) => {
				println!(
					"extensionpoints\t{Count} record(s) written ({} scanned, \
					 {} skipped)",
					Outcome.Scanned, Outcome.Skipped
				)
			},

			Err(Why) => eprintln!("not written: {Why}"),
		}

		match Store::Menu::Write_With(
			std::path::Path::new(&Store),
			&Outcome.Menus,
			Outcome.Scanned,
			Outcome.Skipped,
			"rest:oxc:appendMenuItem",
			"menus",
		) {
			Ok(Count) => {
				println!(
					"menus\t{Count} record(s) written ({} scanned, {} skipped)",
					Outcome.Scanned, Outcome.Skipped
				)
			},

			Err(Why) => eprintln!("not written: {Why}"),
		}

		// Keep the claims a review already made: re-mining refreshes the counts
		// and the sample but never unclaims a motif.
		let Existing = R!(Store::Mined::Read(std::path::Path::new(&Store))
			|> Default);

		let mut Mined = Outcome.Mined;

		for Row in &mut Mined {
			if Existing
				.iter()
				.any(|Prev| Prev.Motif == Row.Motif && Prev.Claimed)
			{
				Row.Claimed = true;
			}
		}

		match Store::Mined::Write(std::path::Path::new(&Store), &Mined) {
			Ok(Count) => {
				println!("mined	{Count} motif(s) written")
			},

			Err(Why) => eprintln!("not written: {Why}"),
		}

		// The facts pass changed tables; refresh the derived key space so the
		// store stays consistent for the next gate.
		match Store::Reducer::Run(std::path::Path::new(&Store), "Keys::Collect")
		{
			Ok(Text) => println!("{Text}"),

			Err(Why) => eprintln!("keys not collected: {Why}"),
		}

		return Ok(());
	}

	if Matches.subcommand_matches("model").is_some() {
		// A projection refresh reads the store and writes Model/*.md; no tree
		// rebuild.
		let Store = std::env::var("LAND_STORE")
			.unwrap_or_else(|_| String::from("../../Target/Knowledge.redb"));

		let ElementDir = std::path::Path::new(env!("CARGO_MANIFEST_DIR"));

		let Revision = std::env::var("LAND_REVISION")
			.unwrap_or_else(|_| String::from("working-tree"));

		return match crate::Model::Emit(
			std::path::Path::new(&Store),
			ElementDir,
			&Revision,
		) {
			Ok(Paths) => {
				for At in Paths {
					println!("model	projected {}", At.display());
				}

				Ok(())
			},

			Err(Why) => Err(anyhow::anyhow!(Why)),
		};
	}

	if Matches.subcommand_matches("server").is_some() {
		let Outcome = crate::Server::Fn().await;

		// Say what was built, so the next Element's Notice can be satisfied. A
		// failure here does not fail the build: the tree exists either way, and
		// a missing record makes *consumers* refuse rather than making them
		// proceed - the failure is fail-safe, which is why it is a warning and
		// not an error.
		if Outcome.is_ok() {
			let Store = std::env::var("LAND_STORE").unwrap_or_else(|_| {
				String::from("../../Target/Knowledge.redb")
			});

			// The variant this build produced; empty means "any" to a consumer.
			let Variant = R!(std::env::var("Product") |> Default);

			// The address the build actually wrote to, from the layout that
			// wrote it. A repo-relative guess resolved against this process's
			// working directory (`Element/Output`) and named a path that does
			// not exist - which the refusal caught rather than recording a
			// phantom artefact.
			let At = crate::Layout::Default::Fn().Target;

			match Store::Publish::Fn(
				std::path::Path::new(&Store),
				"Rest",
				"Tree",
				&At,
				&Variant,
			) {
				Ok(Published) => {
					println!(
						"published {} {} digest {}",
						Published.Element, Published.Kind, Published.Digest
					)
				},

				Err(Why) => eprintln!("not published: {Why}"),
			}

			// The derivation, written down: the same declaration the macro
			// expanded into this crate, as a file a reader can diff and a
			// consumer can verify.
			let Text = Store::Derive::Notice("Rest", &[]);

			match Text {
				Ok(Text) => {
					let At = std::path::Path::new(
						crate::Layout::Default::Projection,
					)
					.join("Notice")
					.join("Rest.rs");

					match Store::Project::Fn(
						std::path::Path::new(&Store),
						&At,
						"Rest",
						"Notice",
						&Text,
					) {
						Ok(Projected) => {
							println!(
								"projected {} {} digest {}",
								Projected.Element,
								Projected.Kind,
								Projected.Digest
							)
						},

						Err(Why) => eprintln!("not projected: {Why}"),
					}
				},

				Err(Why) => eprintln!("not projected: {Why}"),
			}

			// One OXC pass over the pinned source feeds every fact table.
			match crate::Facts::Scan::Fn(&crate::Layout::Default::Fn()) {
				Ok(Outcome) => {
					// The earlier JSON projection named a file that no longer
					// exists; remove the artefact so `Poll` does not verify a
					// vanished path.
					if let Ok(true) = Store::Publish::Forget(
						std::path::Path::new(&Store),
						"Rest",
						"Services",
					) {
						println!(
							"forgot Rest Services (moved to the Service table)"
						);
					}

					match Store::Service::Write_With(
						std::path::Path::new(&Store),
						&Outcome.Services,
						Outcome.Scanned,
						Outcome.Skipped,
						"rest:oxc:createDecorator",
						"services",
					) {
						Ok(Count) => {
							println!(
								"services\t{Count} record(s) written ({} \
								 scanned, {} skipped)",
								Outcome.Scanned, Outcome.Skipped
							)
						},

						Err(Why) => eprintln!("not written: {Why}"),
					}

					match Store::Channel::Write_With(
						std::path::Path::new(&Store),
						&Outcome.Channels,
						Outcome.Scanned,
						Outcome.Skipped,
						"rest:oxc:registerChannel",
						"channels",
					) {
						Ok(Count) => {
							println!(
								"channels\t{Count} record(s) written ({} \
								 scanned, {} skipped)",
								Outcome.Scanned, Outcome.Skipped
							)
						},

						Err(Why) => eprintln!("not written: {Why}"),
					}

					match Store::Command::Write_With(
						std::path::Path::new(&Store),
						&Outcome.Commands,
						Outcome.Scanned,
						Outcome.Skipped,
						"rest:oxc:registerCommand",
						"commands",
					) {
						Ok(Count) => {
							println!(
								"commands\t{Count} record(s) written ({} \
								 scanned, {} skipped)",
								Outcome.Scanned, Outcome.Skipped
							)
						},

						Err(Why) => eprintln!("not written: {Why}"),
					}

					match Store::Keybinding::Write_With(
						std::path::Path::new(&Store),
						&Outcome.Keybindings,
						Outcome.Scanned,
						Outcome.Skipped,
						"rest:oxc:registerKeybinding",
						"keybindings",
					) {
						Ok(Count) => {
							println!(
								"keybindings\t{Count} record(s) written ({} \
								 scanned, {} skipped)",
								Outcome.Scanned, Outcome.Skipped
							)
						},

						Err(Why) => eprintln!("not written: {Why}"),
					}

					match Store::StateFamily::Write(
						std::path::Path::new(&Store),
						&Outcome.StateFamilies,
					) {
						Ok(Count) => {
							println!("statefamilies	{Count} record(s) written")
						},

						Err(Why) => eprintln!("not written: {Why}"),
					}

					match Store::Event::Write(
						std::path::Path::new(&Store),
						&Outcome.Events,
					) {
						Ok(Count) => {
							println!("events	{Count} record(s) written")
						},

						Err(Why) => eprintln!("not written: {Why}"),
					}

					match Store::Condition::Write_With(
						std::path::Path::new(&Store),
						&Outcome.Conditions,
						Outcome.Scanned,
						Outcome.Skipped,
						"rest:oxc:condition",
						"conditions",
					) {
						Ok(Count) => {
							println!(
								"conditions	{Count} record(s) written ({} \
								 scanned, {} skipped)",
								Outcome.Scanned, Outcome.Skipped
							)
						},

						Err(Why) => eprintln!("not written: {Why}"),
					}

					match Store::Proxy::Write_With(
						std::path::Path::new(&Store),
						&Outcome.Proxies,
						Outcome.Scanned,
						Outcome.Skipped,
						"rest:oxc:createProxyIdentifier",
						"proxies",
					) {
						Ok(Count) => {
							println!(
								"proxies	{Count} record(s) written ({} \
								 scanned, {} skipped)",
								Outcome.Scanned, Outcome.Skipped
							)
						},

						Err(Why) => eprintln!("not written: {Why}"),
					}

					match Store::Schema::Write_With(
						std::path::Path::new(&Store),
						&Outcome.Schemas,
						Outcome.Scanned,
						Outcome.Skipped,
						"rest:oxc:declaration",
						"schemas",
					) {
						Ok(Count) => {
							println!(
								"schemas\t{Count} record(s) written ({} \
								 scanned, {} skipped)",
								Outcome.Scanned, Outcome.Skipped
							)
						},

						Err(Why) => eprintln!("not written: {Why}"),
					}
				},

				Err(Why) => eprintln!("not written: {Why}"),
			}

			// Rest's own model projection: how the facts were derived, written
			// in the shared Model template's shape for git review.
			let ElementDir = std::path::Path::new(env!("CARGO_MANIFEST_DIR"));

			let Revision = std::env::var("LAND_REVISION")
				.unwrap_or_else(|_| String::from("working-tree"));

			match crate::Model::Emit(
				std::path::Path::new(&Store),
				ElementDir,
				&Revision,
			) {
				Ok(Paths) => {
					for At in Paths {
						println!("model\tprojected {}", At.display());
					}
				},

				Err(Why) => eprintln!("not projected: {Why}"),
			}
		}

		return Outcome;
	}

	if let Some(Artifact) = Matches.subcommand_matches("artifact") {
		// No `--config` means the server tree: the placements are a mutation in
		// this crate, so the build does not serialise a list only to parse it
		// back. A config is still honoured for an ad-hoc placement.
		return match Artifact.get_one::<String>("config") {
			Some(Config) => {
				crate::Artifact::Place::Fn(std::path::Path::new(Config))
			},

			None => crate::Artifact::Server::Fn(&crate::Layout::Default::Fn()),
		};
	}

	match (
		Matches.subcommand_matches("compile"),
		Matches.subcommand_matches("watch"),
	) {
		(Some(Compile), _) => {
			let Input = Compile
				.get_one::<String>("Input")
				.expect("Cannot get Input.")
				.to_owned();

			let Output = Compile
				.get_one::<String>("Output")
				.expect("Cannot get Output.")
				.to_owned();

			let Parallel = Compile.get_flag("Parallel");

			let UseDefineForClassFields =
				Compile.get_flag("UseDefineForClassFields");

			Compiler::Run::Fn(
				Configuration::Compile::Struct {
					Entry:vec![vec![Input]],

					Exclude:R!(Compile
						.get_one::<String>("Exclude")
						.map(|Each| {
							Each.split(',')
								.map(|One| One.trim().to_string())
								.filter(|One| !One.is_empty())
								.collect()
						})
						|> Default),

					Config:Options::Fn(Compile),

					Output,

					UseDefineForClassFields,

					// The separator and the suffix are not flags: the default
					// carries both, so a caller cannot set them to a value the
					// walker would not match.
					..Configuration::Compile::Struct::default()
				},
				Parallel,
			)
			.await
		},

		(None, Some(Watch)) => {
			let Input = Watch
				.get_one::<String>("Input")
				.expect("Cannot get Input.")
				.to_owned();

			let Output = Watch
				.get_one::<String>("Output")
				.expect("Cannot get Output.")
				.to_owned();

			let UseDefineForClassFields =
				Watch.get_flag("UseDefineForClassFields");

			// The watched root is the input directory: every write under it
			// is a candidate for a rebuild.
			Compiler::Watch::Fn(
				PathBuf::from(&Input),
				Configuration::Compile::Struct {
					Entry:vec![vec![Input]],

					// A watched rebuild carries no exclusion flag: it rebuilds
					// the file that changed, not a selected set.
					Exclude:vec![],

					Config:Options::Fn(Watch),

					Output,

					UseDefineForClassFields,

					..Configuration::Compile::Struct::default()
				},
			)
			.await
		},

		(None, None) => {
			let Options = crate::CLI::Options::Struct::Fn(&Matches);

			let Entry = Entry::Struct::Fn(&Options);

			match Entry.Parallel {
				true => {
					Parallel::Fn(Entry).await.map_err(anyhow::Error::msg)?;
				},

				false => {
					Sequential::Fn(Entry).await;
				},
			}

			Ok(())
		},
	}
}
