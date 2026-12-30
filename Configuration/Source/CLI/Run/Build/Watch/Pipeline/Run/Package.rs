//! # CLI::Run::Build::Watch::Pipeline::Run::Package: re-run turbo's prepublishOnly
//!
//! ## Contract
//!
//! - `Package(&self, <Name>) -> Result<(), String>`: runs turbo's
//!   `prepublishOnly` for `@codeeditorland/sky...` and the changed package
//!   (`--filter=<name>...`), passing the increment and build defines.
//!
//! ## Limits
//!
//! - It relies on turbo's own input hashing and passes no `--force`.

impl Runner {
	/// Re-run turbo's `prepublishOnly` for Sky and the changed package.
	pub(crate) async fn Package(&self, Name:&str) -> Result<(), String> {
		let Land = self.Land.clone();

		let Name = Name.to_string();

		let Variant = self.Variant.clone();

		let Increment = self.Increment();

		let (Final, Dev, Track, Defines) = {
			let mut Env = Common::Build::Define::Environment::Fn();

			if let Some(Increment) = Increment.as_deref() {
				Env.insert("Increment".to_string(), Increment.to_string());
			}

			(
				Common::Build::Increment::Resolve::Fn(&Env),
				Common::Build::Dev::Provider::Resolve::Fn(&Env),
				Common::Build::Dev::Tracking::Track::Fn(&Env),
				Common::Build::Define::JSON::Fn(&Env),
			)
		};

		let Task = Hosted::Execution::Spawn::Blocking(
			Hosted::Execution::Lane::Enum::Background,
			move || {
				let mut Command = Command::new(Program::Fn("pnpm"));
	
				Command
					.current_dir(&Land)
					.args(["exec", "turbo", "run", "prepublishOnly"])
					.arg("--framework-inference=false")
					.arg("--filter=@codeeditorland/sky...")
					.arg(format!("--filter={Name}..."))
					.env("NODE_OPTIONS", "--max-old-space-size=16384");
	
				if let Some(Increment) = Increment.as_deref() {
					Command.env("Increment", Increment);
				}
	
				Command.env("__INCREMENT__", &Final);
	
				Command.env("__DEV__", Dev.to_string());
	
				Command.env("__TRACK_DISPOSABLES__", Track.to_string());
	
				Command.env("__LAND_DEFINES__", &Defines);
	
				if let Some(Variant) = Variant.as_deref() {
					Command.env("Variant", Variant);
				}
	
				let Status = R!((Command.status()) |> Context("turbo"))?;
	
				match Status.success() {
					true => Ok(()),
	
					false => {
						Err(format!(
							"turbo prepublishOnly failed for {Name} ({Status})"
						))
					},
				}
			},
		)
		.await;

		Task.await.map_err(|Each| format!("turbo task: {Each}"))?
	}
}

use std::process::Command;

use super::super::{Owner::Program, Runner};
