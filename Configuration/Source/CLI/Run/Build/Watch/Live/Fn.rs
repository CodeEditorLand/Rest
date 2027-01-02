//! # CLI::Run::Build::Watch::Live::Fn: watch the workspace, serve it and reload
//!
//! ## Contract
//!
//! - `Fn(&Struct) -> anyhow::Result<()>`: discovers the Land root and its turbo
//!   packages, creates the live payload directory, starts the HTTPS dev server
//!   over the working-tree mount table, injects the reload client, watches the
//!   workspace and runs one pipeline action per distinct owner, recording the
//!   outcome and broadcasting a reload after a clean batch.
//! - `MUST` keep listening after a failed action.
//! - `MUST` set `RestPayloadDir` before any watcher thread can run a transform.
//!
//! ## Limits
//!
//! - One action per owner per batch.
//! - A Rest compiler change rebuilds the binary but does not restart the
//!   running watcher.

/// Debounce delay for one live-reload batch (shared coalescer policy).
const Debounce_Delay: Duration = Duration::from_millis(150);

/// Maximum distinct changed paths pending in one debounce window.
const Debounce_Capacity: usize = 65_536;

/// Watch the workspace, serve it from the working tree and reload after every
/// successful rebuild.
///
/// # Errors
///
/// Returns an error when the Land root cannot be found, the payload directory
/// cannot be created, the dev server cannot bind, or the watcher cannot be
/// created.
pub async fn Fn(Options: &WatchLive) -> anyhow::Result<()> {
	let Land = Root::Land::Fn()?;

	let Packages = Root::Packages::Fn(&Land);

	let Dev = Land.join("Element/Rest/Target/Dev/Rewrite");

	std::fs::create_dir_all(&Dev)?;

	// SAFETY: set once, before the watcher thread or any action reads it;
	// `Payload::Entries` reads it on every transform.
	unsafe {
		std::env::set_var("RestPayloadDir", &Dev);
	}

	let State = Arc::new(Mutex::new(Reload::Session::State::SessionStateRow {
		Root: Land.to_string_lossy().to_string(),

		Payload: Dev.to_string_lossy().to_string(),

		Packages: Packages.len(),

		..Reload::Session::State::SessionStateRow::default()
	}));

	let TLS = Land.join("Element/Sky");

	let Reload = Reload::Listen::Fn_Mounted_TLS::Fn(
		Options.Port,
		Mount::Table::Fn(&Land),
		State,
		&TLS,
	)
	.await?;

	let URL_File = Land.join("Target/dev/URL");

	if let Some(Parent) = URL_File.parent() {
		std::fs::create_dir_all(Parent).map_err(|Error| {
			anyhow::anyhow!("create {}: {Error}", Parent.display())
		})?;

		// Stage the loopback certificate beside the URL so Mountain/Sky can
		// read it without knowing the Sky layout.
		let Cert = match TLS.join("dev-server.pem").is_file() {
			true => TLS.join("dev-server.pem"),

			false => TLS.join("cert.pem"),
		};

		Hosted::File::Writes::CopyChanged::Fn(&Cert, &Parent.join("cert.pem"))
			.map_err(|Why| {
				anyhow::anyhow!("stage certificate {}: {Why}", Cert.display())
			})?;
	}

	Hosted::File::Writes::WriteChanged::Fn(&URL_File, &format!("{}\n", Reload.URL()))
		.map_err(|Error| {
		anyhow::anyhow!("write {}: {Error}", URL_File.display())
	})?;

	let _ = Hosted::Scan::Cache::Invalidate_Any(&URL_File);

	let Sky = Land.join("Element/Sky/Target");

	let Patched = Inject::Fn::Fn(&Sky, Reload.Port);

	let Tree = Land.join("Element/Rest/Target/Microsoft/VSCode/out/vs/code");

	for Page in [
		"browser/workbench/workbench.html",
		"electron-browser/workbench/workbench.html",
	] {
		if !Inject::Fn_File::Fn(&Tree.join(Page), Reload.Port) {
			println!("[watch] warning: reload client not injected into {Page}");
		}
	}

	println!("[watch] app {}", Reload.URL());

	println!("[watch] live reload {}", Reload.URL());

	println!("[watch] root {}", Land.display());

	println!("[watch] payload dir {}", Dev.display());

	println!("[watch] tls cert {}", TLS.join("dev-server.pem").display());

	println!(
		"[watch] watching {} package(s), Editor src, Rest sources, Mountain; \
		 patched {Patched} Sky page(s)",
		Packages.len()
	);

	let (Send, mut Receive) = mpsc::unbounded_channel::<notify::Event>();

	let mut Watcher = notify::RecommendedWatcher::new(
		move |Result| {
			if let Ok(Event) = Result {
				let _ = Send.send(Event);
			}
		},
		notify::Config::default(),
	)?;

	let mut Watch = |Path: &std::path::Path, Mode: notify::RecursiveMode| {
		if let Err(Cause) = Watcher.watch(Path, Mode) {
			println!("[watch] cannot watch {}: {Cause}", Path.display());
		}
	};

	for Package in &Packages {
		let Source = Package.Dir.join("Source");

		if Source.is_dir() {
			Watch(&Source, notify::RecursiveMode::Recursive);
		}

		Watch(&Package.Dir, notify::RecursiveMode::NonRecursive);
	}

	let VSCode = Land.join("Dependency/Microsoft/Dependency/Editor/src");

	Watch(&VSCode, notify::RecursiveMode::Recursive);

	let Rest_Source = Land.join("Element/Rest/Configuration/Source");

	if Rest_Source.is_dir() {
		Watch(&Rest_Source, notify::RecursiveMode::Recursive);
	}

	let Rest_Manifest = Land.join("Element/Rest/Cargo.toml");

	if Rest_Manifest.is_file() {
		Watch(&Rest_Manifest, notify::RecursiveMode::NonRecursive);
	}

	let Rest_Build = Land.join("Element/Rest/Configuration/Build.rs");

	if Rest_Build.is_file() {
		Watch(&Rest_Build, notify::RecursiveMode::NonRecursive);
	}

	let Mountain = Land.join("Element/Mountain");

	for Dir in [Mountain.join("Configuration/Source"), Mountain.join("Source")]
	{
		if Dir.is_dir() {
			Watch(&Dir, notify::RecursiveMode::Recursive);
		}
	}

	let Mountain_Build = Mountain.join("Configuration/Build.rs");

	if Mountain_Build.is_file() {
		Watch(&Mountain_Build, notify::RecursiveMode::NonRecursive);
	}

	if Mountain.is_dir() {
		Watch(&Mountain, notify::RecursiveMode::NonRecursive);
	}

	drop(Watch);

	let Runner = Pipeline::Runner::New(
		Land.clone(),
		Dev.clone(),
		Reload.Port,
		Options.Variant.clone(),
	);

	let Rewrites = Runner.Apply_Tree_Rewrites().unwrap_or(0);

	if Rewrites > 0 {
		println!("[watch] tree rewrites {Rewrites} module(s)");
	}

	let Seeded = Runner.Seed_Polyfills().unwrap_or_else(|Cause| {
		println!("[watch] polyfill seed failed: {Cause}");

		0
	});

	if Seeded > 0 {
		println!("[watch] seeded {Seeded} polyfill bundle(s)");
	}

	let (Wake_Send, mut Wake_Receive) = mpsc::channel::<u64>(1);

	let mut Session = Hosted::File::Port::Watch::PortWatch::New(
		Land.clone(),
		true,
		None,
		Hosted::Debounce::Options::Options::New(Debounce_Delay, Debounce_Capacity),
	);

	let mut Timer = Hosted::Debounce::Timer::Timer::New();

	loop {
		tokio::select! {
			Maybe = Receive.recv() => {
				let Some(Event) = Maybe else {
					Session.Dispose();

					Timer.Dispose();

					break;
				};

				for Each in Watch_Events_Of(&Event) {
					match Session.Notify(&Each.Path, Each.Kind) {
						Hosted::Watch::Submit_Outcome::Submit_Outcome::Full => {
							println!(
								"[watch] warning: pending change limit \
								 {Debounce_Capacity} reached; dropping change"
							);
						},

						Hosted::Watch::Submit_Outcome::Submit_Outcome::Closed => break,

						_ => {},
					}
				}

				if let Some(Arm) = Session.Arm_After() {
					let Wake = Wake_Send.clone();

					Timer.Arm(Arm.Delay, Arm.Generation, move |Generation| {
						let _ = Wake.try_send(Generation);
					});
				}
			},

			Wake = Wake_Receive.recv() => {
				let Some(Generation) = Wake else {
					break;
				};

				let Events = match Session.Drain(Generation) {
					Hosted::Watch::Tick_Outcome::Tick_Outcome::Ready { Events } => Events,

					Hosted::Watch::Tick_Outcome::Tick_Outcome::Pending => Vec::new(),

					// A superseded timer wake carries no work; fall through to
					// re-arm from the session's current generation so pending
					// paths can never be left without a timer.
					Hosted::Watch::Tick_Outcome::Tick_Outcome::Stale => Vec::new(),

					Hosted::Watch::Tick_Outcome::Tick_Outcome::Closed => break,
				};

				if let Some(Arm) = Session.Arm_After() {
					let Wake = Wake_Send.clone();

					Timer.Arm(Arm.Delay, Arm.Generation, move |Generation| {
						let _ = Wake.try_send(Generation);
					});
				}

				if Events.is_empty() {
					continue;
				}

				let Batch:Vec<String> = Events
					.into_iter()
					.map(|Each| Each.Path.to_string_lossy().to_string())
					.collect();

				let mut VSCode:Vec<PathBuf> = Vec::new();

				let mut Rewrite:Vec<PathBuf> = Vec::new();

				let mut Changed_Packages:Vec<String> = Vec::new();

				let mut Rust = false;

				let mut Rest_File:Option<PathBuf> = None;

				for Path in &Batch {
					match Pipeline::Owner::Classify::Fn(
						&Land,

						&Packages,

						std::path::Path::new(Path),
					) {
						Some(Pipeline::Kind::PipelineKindEnum::VSCode(File)) => {
							if !VSCode.contains(&File) {
								VSCode.push(File);
							}
						},

						Some(Pipeline::Kind::PipelineKindEnum::Rewrite(File)) => {
							if !Rewrite.contains(&File) {
								Rewrite.push(File);
							}
						},

						Some(Pipeline::Kind::PipelineKindEnum::Rest(File)) => {
							Rest_File = Some(File);
						},

						Some(Pipeline::Kind::PipelineKindEnum::Package(Name)) => {
							if !Changed_Packages.contains(&Name) {
								Changed_Packages.push(Name);
							}
						},

						Some(Pipeline::Kind::PipelineKindEnum::Rust) => Rust = true,

						None => {},
					}
				}

				if VSCode.is_empty()

					&& Rewrite.is_empty()

					&& Changed_Packages.is_empty()

					&& Rest_File.is_none()

					&& !Rust
				{
					continue;
				}

				let mut Clean = true;

				let mut Last = String::new();

				let mut Error:Option<String> = None;

				for File in VSCode {
					match Runner
						.Apply(&Pipeline::Kind::PipelineKindEnum::VSCode(File.clone()))
						.await
					{
						Ok(()) => {
							println!("[watch] compiled {}", File.display());

							Last = format!("compiled {}", File.display());
						},

						Err(Cause) => {
							println!("[watch] error {Cause}");

							Error = Some(Cause);

							Clean = false;
						},
					}
				}

				for File in Rewrite {
					match Runner
						.Apply(&Pipeline::Kind::PipelineKindEnum::Rewrite(File.clone()))
						.await
					{
						Ok(()) => {
							println!("[watch] payload {}", File.display());

							Last = format!("payload {}", File.display());
						},

						Err(Cause) => {
							println!("[watch] error {Cause}");

							Error = Some(Cause);

							Clean = false;
						},
					}
				}

				for Name in Changed_Packages {
					match Runner
						.Apply(&Pipeline::Kind::PipelineKindEnum::Package(Name.clone()))
						.await
					{
						Ok(()) => {
							println!("[watch] rebuilt {Name}");

							Last = format!("rebuilt {Name}");

							let _ = Inject::Fn::Fn(&Sky, Reload.Port);
						},

						Err(Cause) => {
							println!("[watch] error {Cause}");

							Error = Some(Cause);

							Clean = false;
						},
					}
				}

				if Rust {
					match Runner.Apply(&Pipeline::Kind::PipelineKindEnum::Rust).await {
						Ok(()) => {
							println!(
								"[watch] Mountain rebuilt (Tauri dev restarts the app)"
							);

							Last = String::from("Mountain rebuilt");
						},

						Err(Cause) => {
							println!("[watch] error {Cause}");

							Error = Some(Cause);

							Clean = false;
						},
					}
				}

				if let Some(File) = Rest_File {
					match Runner
						.Apply(&Pipeline::Kind::PipelineKindEnum::Rest(File.clone()))
						.await
					{
						Ok(()) => {
							println!(
								"[watch] Rest rebuilt (restart the watcher to \
								 use the new binary)"
							);

							Last = format!("Rest rebuilt ({})", File.display());
						},

						Err(Cause) => {
							println!("[watch] error {Cause}");

							Error = Some(Cause);

							Clean = false;
						},
					}
				}

				Reload.Record(&Last, Error);

				if Clean {
					Reload.Broadcast();

					println!("[watch] reload");
				}
			},
		}
	}

	Ok(())
}

/// Map one notify event to the shared watch vocabulary; event kinds the live
/// loop does not consume map to no events.
fn Watch_Events_Of(Event: &notify::Event) -> Vec<Hosted::Watch::Event::Event> {
	let Kind = match &Event.kind {
		notify::EventKind::Modify(_) => Hosted::Watch::Kind::Kind::Modify,

		notify::EventKind::Create(_) => Hosted::Watch::Kind::Kind::Create,

		notify::EventKind::Remove(_) => Hosted::Watch::Kind::Kind::Remove,

		notify::EventKind::Any => Hosted::Watch::Kind::Kind::Modify,

		_ => return Vec::new(),
	};

	Event
		.paths
		.iter()
		.map(|Path| Hosted::Watch::Event::Event { Path: Path.clone(), Kind })
		.collect()
}

#[cfg(test)]
mod Test {
	fn Event_Of(Kind: notify::EventKind, Paths: &[&str]) -> notify::Event {
		let mut Event = notify::Event::new(Kind);

		Event.paths = Paths.iter().map(|Each| PathBuf::from(*Each)).collect();

		Event
	}

	#[test]
	fn maps_consumed_kinds_to_watch_events() {
		let Created = Watch_Events_Of(&Event_Of(
			notify::EventKind::Create(notify::event::CreateKind::File),
			&["a.ts"],
		));

		assert_eq!(Created.len(), 1);

		assert_eq!(Created[0].Kind, Hosted::Watch::Kind::Kind::Create);

		assert_eq!(Created[0].Path, PathBuf::from("a.ts"));

		let Modified = Watch_Events_Of(&Event_Of(
			notify::EventKind::Modify(notify::event::ModifyKind::Data(
				notify::event::DataChange::Any,
			)),
			&["b.ts", "c.ts"],
		));

		assert_eq!(Modified.len(), 2);

		assert!(
			Modified
				.iter()
				.all(|Each| Each.Kind == Hosted::Watch::Kind::Kind::Modify)
		);

		let Removed = Watch_Events_Of(&Event_Of(
			notify::EventKind::Remove(notify::event::RemoveKind::File),
			&["d.ts"],
		));

		assert_eq!(Removed.len(), 1);

		assert_eq!(Removed[0].Kind, Hosted::Watch::Kind::Kind::Remove);

		let Any = Watch_Events_Of(&Event_Of(notify::EventKind::Any, &["e.ts"]));

		assert_eq!(Any.len(), 1);

		assert_eq!(Any[0].Kind, Hosted::Watch::Kind::Kind::Modify);

		assert!(
			Watch_Events_Of(&Event_Of(
				notify::EventKind::Access(notify::event::AccessKind::Any),
				&["f.ts"],
			))
			.is_empty()
		);
	}

	use std::path::PathBuf;

	use super::Watch_Events_Of;
}

use std::{
	path::PathBuf,
	sync::{Arc, Mutex},
	time::Duration,
};

use notify::Watcher as _;
use tokio::sync::mpsc;

use super::{
	super::{Inject, Mount, Pipeline, Reload, Root},
	WatchLive,
};
