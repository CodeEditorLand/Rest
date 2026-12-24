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

/// Watch the workspace, serve it from the working tree and reload after every
/// successful rebuild.
///
/// # Errors
///
/// Returns an error when the Land root cannot be found, the payload directory
/// cannot be created, the dev server cannot bind, or the watcher cannot be
/// created.
pub async fn Fn(Options:&Struct) -> anyhow::Result<()> {
	let Land = Root::Land::Fn()?;

	let Packages = Root::Packages::Fn(&Land);

	let Dev = Land.join("Element/Rest/Target/Dev/Rewrite");

	std::fs::create_dir_all(&Dev)?;

	// SAFETY: set once, before the watcher thread or any action reads it;
	// `Payload::Entries` reads it on every transform.
	unsafe {
		std::env::set_var("RestPayloadDir", &Dev);
	}

	let State = Arc::new(Mutex::new(Reload::Session::State::Struct {
		Root:Land.to_string_lossy().to_string(),

		Payload:Dev.to_string_lossy().to_string(),

		Packages:Packages.len(),

		..Reload::Session::State::Struct::default()
	}));

	let Tls = Land.join("Element/Sky");

	let Reload =
		Reload::Listen::Fn_Mounted_Tls::Fn(
			Options.Port,
			Mount::Table::Fn(&Land),
			State,
			&Tls,
		)
		.await?;

	let Url_File = Land.join("Target/dev/URL");

	if let Some(Parent) = Url_File.parent() {
		let _ = std::fs::create_dir_all(Parent);

		// Stage the loopback certificate beside the URL so Mountain/Sky can
		// read it without knowing the Sky layout.
		let Cert = match Tls.join("dev-server.pem").is_file() {
			true => Tls.join("dev-server.pem"),

			false => Tls.join("cert.pem"),
		};

		let _ = std::fs::copy(Cert, Parent.join("cert.pem"));
	}

	let _ = std::fs::write(&Url_File, format!("{}\n", Reload.Url()));

	let Sky = Land.join("Element/Sky/Target");

	let Patched = Inject::Fn::Fn(&Sky, Reload.Port);

	let Tree = Land.join("Element/Rest/Target/Microsoft/VSCode/out/vs/code");

	let _ = Inject::Fn_File::Fn(
		&Tree.join("browser/workbench/workbench.html"),
		Reload.Port,
	);

	let _ = Inject::Fn_File::Fn(
		&Tree.join("electron-browser/workbench/workbench.html"),
		Reload.Port,
	);

	println!("[watch] app {}", Reload.Url());

	println!("[watch] live reload {}", Reload.Url());

	println!("[watch] root {}", Land.display());

	println!("[watch] payload dir {}", Dev.display());

	println!("[watch] tls cert {}", Tls.join("dev-server.pem").display());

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

	let mut Watch = |Path:&std::path::Path, Mode:notify::RecursiveMode| {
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

	let Vscode = Land.join("Dependency/Microsoft/Dependency/Editor/src");

	Watch(&Vscode, notify::RecursiveMode::Recursive);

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

	let mut Pending:bbtree::unsync::BBTreeSet<String> =
		bbtree::unsync::BBTreeSet::new();

	let mut Deadline:Option<tokio::time::Instant> = None;

	loop {
		tokio::select! {
			Maybe = Receive.recv() => {
				let Some(Event) = Maybe else {
					break;
				};

				match Event.kind {
					notify::EventKind::Modify(_)

					| notify::EventKind::Create(_)

					| notify::EventKind::Remove(_)

					| notify::EventKind::Any => {
						for Path in Event.paths {
							Pending.insert(Path.to_string_lossy().to_string());
						}

						Deadline = Some(
							tokio::time::Instant::now()
								+ Duration::from_millis(150),
						);
					},

					_ => {},
				}
			},

			_ = async {
				match Deadline {
					Some(At) => tokio::time::sleep_until(At).await,

					None => std::future::pending().await,
				}
			} => {
				Deadline = None;

				let Batch:Vec<String> =
					Pending.iter().cloned().collect();

				Pending.clear();

				let mut Vscode:Vec<PathBuf> = Vec::new();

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
						Some(Pipeline::Kind::Enum::Vscode(File)) => {
							if !Vscode.contains(&File) {
								Vscode.push(File);
							}
						},

						Some(Pipeline::Kind::Enum::Rewrite(File)) => {
							if !Rewrite.contains(&File) {
								Rewrite.push(File);
							}
						},

						Some(Pipeline::Kind::Enum::Rest(File)) => {
							Rest_File = Some(File);
						},

						Some(Pipeline::Kind::Enum::Package(Name)) => {
							if !Changed_Packages.contains(&Name) {
								Changed_Packages.push(Name);
							}
						},

						Some(Pipeline::Kind::Enum::Rust) => Rust = true,

						None => {},
					}
				}

				if Vscode.is_empty()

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

				for File in Vscode {
					match Runner
						.Apply(&Pipeline::Kind::Enum::Vscode(File.clone()))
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
						.Apply(&Pipeline::Kind::Enum::Rewrite(File.clone()))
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
						.Apply(&Pipeline::Kind::Enum::Package(Name.clone()))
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
					match Runner.Apply(&Pipeline::Kind::Enum::Rust).await {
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
						.Apply(&Pipeline::Kind::Enum::Rest(File.clone()))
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

use std::{
	path::PathBuf,
	sync::{Arc, Mutex},
	time::Duration,
};

use notify::Watcher as _;
use tokio::sync::mpsc;

use super::super::{Inject, Mount, Pipeline, Reload, Root};
use super::Struct;
