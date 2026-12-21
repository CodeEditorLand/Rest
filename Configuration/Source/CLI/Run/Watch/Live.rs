//! # CLI::Run::Watch::Live: the workspace live loop
//!
//! ## Contract
//!
//! - `Struct { Port: u16 }`: the live-reload port.
//! - `Fn(&Struct) -> anyhow::Result<()>`: discovers the Land root and its turbo
//!   packages (`Root`), creates the live payload directory
//!   (`Element/Rest/Target/Dev/Rewrite`, exported as `RestPayloadDir`), starts
//!   the reload endpoint (`Reload`), injects the reload client into the Sky
//!   pages and the workbench HTML (`Inject`), watches the pinned Editor `src`,
//!   the Rest rewrite sources, every package's turbo inputs and the Mountain
//!   Rust tree, then coalesces writes (150 ms) and runs one `Pipeline::Apply`
//!   per distinct owner, re-injecting the reload client and broadcasting a
//!   reload after a successful batch.
//! - `MUST` keep listening after a failed action: the error is printed and the
//!   loop continues (mechanism: `match` on the action result).
//! - `MUST` set `RestPayloadDir` before any watcher thread can run a transform
//!   (mechanism: `set_var` before the watcher is created).
//! - Refuses a missing Land root or an unbindable reload port as `Err`
//!   (mechanism: `?`).
//!
//! ## Limits
//!
//! - One action per owner per batch; a write during an action is picked up by
//!   the next batch.
//! - Does not rebuild Rest itself (`cargo build -p Rest`): a change to Rest's
//!   Rust source needs the watcher restarted.
//! - The `Package` action relies on turbo's input hashing and does not pass
//!   `--force`.

use std::{path::PathBuf, time::Duration};

use notify::Watcher as _;
use tokio::sync::mpsc;

use super::{Inject, Pipeline, Reload, Root};

/// The live loop's arguments.
pub struct Struct {
	/// The live-reload port.
	pub Port:u16,
}

/// Watch the workspace and reload the page after every successful rebuild.
///
/// # Errors
///
/// Returns an error when the Land root cannot be found, the payload directory
/// cannot be created, the reload endpoint cannot bind, or the watcher cannot
/// be created.
pub async fn Fn(Options:&Struct) -> anyhow::Result<()> {
	let Land = Root::Land()?;

	let Packages = Root::Packages(&Land);

	let Dev = Land.join("Element/Rest/Target/Dev/Rewrite");

	std::fs::create_dir_all(&Dev)?;

	// SAFETY: set once, before the watcher thread or any action reads it;
	// `Payload::Entries` reads it on every transform.
	unsafe {
		std::env::set_var("RestPayloadDir", &Dev);
	}

	let Reload = Reload::Fn(Options.Port).await?;

	let Sky = Land.join("Element/Sky/Target");

	let Patched = Inject::Fn(&Sky, Reload.Port);

	let Tree = Land.join("Element/Rest/Target/Microsoft/VSCode/out/vs/code");

	let _ = Inject::Fn_File(
		&Tree.join("browser/workbench/workbench.html"),
		Reload.Port,
	);

	let _ = Inject::Fn_File(
		&Tree.join("electron-browser/workbench/workbench.html"),
		Reload.Port,
	);

	println!("[watch] live reload {}", Reload.Url());

	println!("[watch] root {}", Land.display());

	println!("[watch] payload dir {}", Dev.display());

	println!(
		"[watch] watching {} package(s), Editor src, Rewrite, Mountain; patched {Patched} Sky page(s)",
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

	for Package in &Packages {
		for Dir in
			[Package.Dir.join("Source"), Package.Dir.join("Configuration")]
		{
			if Dir.is_dir() {
				let _ = Watcher.watch(&Dir, notify::RecursiveMode::Recursive);
			}
		}

		let _ =
			Watcher.watch(&Package.Dir, notify::RecursiveMode::NonRecursive);
	}

	let Vscode = Land.join("Dependency/Microsoft/Dependency/Editor/src");

	let _ = Watcher.watch(&Vscode, notify::RecursiveMode::Recursive);

	let Rewrite = Land.join("Element/Rest/Configuration/Source/Rewrite");

	if Rewrite.is_dir() {
		let _ = Watcher.watch(&Rewrite, notify::RecursiveMode::Recursive);
	}

	let Mountain = Land.join("Element/Mountain");

	for Dir in [Mountain.join("Configuration"), Mountain.join("Source")] {
		if Dir.is_dir() {
			let _ = Watcher.watch(&Dir, notify::RecursiveMode::Recursive);
		}
	}

	if Mountain.is_dir() {
		let _ = Watcher.watch(&Mountain, notify::RecursiveMode::NonRecursive);
	}

	let Runner = Pipeline::Runner::New(Land.clone(), Dev.clone(), Reload.Port);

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

				for Path in &Batch {
					match Pipeline::Classify(
						&Land,

						&Packages,

						std::path::Path::new(Path),
					) {
						Some(Pipeline::Kind::Vscode(File)) => {
							if !Vscode.contains(&File) {
								Vscode.push(File);
							}
						},

						Some(Pipeline::Kind::Rewrite(File)) => {
							if !Rewrite.contains(&File) {
								Rewrite.push(File);
							}
						},

						Some(Pipeline::Kind::Package(Name)) => {
							if !Changed_Packages.contains(&Name) {
								Changed_Packages.push(Name);
							}
						},

						Some(Pipeline::Kind::Rust) => Rust = true,

						None => {},
					}
				}

				if Vscode.is_empty()

					&& Rewrite.is_empty()

					&& Changed_Packages.is_empty()

					&& !Rust
				{
					continue;
				}

				let mut Clean = true;

				for File in Vscode {
					match Runner
						.Apply(&Pipeline::Kind::Vscode(File.clone()))
						.await
					{
						Ok(()) => println!("[watch] compiled {}", File.display()),

						Err(Cause) => {
							println!("[watch] error {Cause}");

							Clean = false;
						},
					}
				}

				for File in Rewrite {
					match Runner
						.Apply(&Pipeline::Kind::Rewrite(File.clone()))
						.await
					{
						Ok(()) => println!("[watch] payload {}", File.display()),

						Err(Cause) => {
							println!("[watch] error {Cause}");

							Clean = false;
						},
					}
				}

				for Name in Changed_Packages {
					match Runner
						.Apply(&Pipeline::Kind::Package(Name.clone()))
						.await
					{
						Ok(()) => {
							println!("[watch] rebuilt {Name}");

							let _ = Inject::Fn(&Sky, Reload.Port);
						},

						Err(Cause) => {
							println!("[watch] error {Cause}");

							Clean = false;
						},
					}
				}

				if Rust {
					match Runner.Apply(&Pipeline::Kind::Rust).await {
						Ok(()) => {
							println!(
								"[watch] Mountain rebuilt (Tauri dev restarts the app)"
							);
						},

						Err(Cause) => {
							println!("[watch] error {Cause}");

							Clean = false;
						},
					}
				}

				if Clean {
					Reload.Broadcast();

					println!("[watch] reload");
				}
			},
		}
	}

	Ok(())
}
