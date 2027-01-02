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
	pub(crate) async fn Package(&self, Name: &str) -> Result<(), String> {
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
			Hosted::Execution::Lane::ExecutionLane::Background,
			move || {
				let Arguments = vec![
					String::from("exec"),
					String::from("turbo"),
					String::from("run"),
					String::from("prepublishOnly"),
					String::from("--framework-inference=false"),
					String::from("--filter=@codeeditorland/sky..."),
					format!("--filter={Name}..."),
				];

				let mut Environment = vec![(
					String::from("NODE_OPTIONS"),
					String::from("--max-old-space-size=16384"),
				)];

				if let Some(Increment) = Increment.as_deref() {
					Environment.push((
						String::from("Increment"),
						Increment.to_string(),
					));
				}

				Environment
					.push((String::from("__INCREMENT__"), Final.clone()));

				Environment.push((String::from("__DEV__"), Dev.to_string()));

				Environment.push((
					String::from("__TRACK_DISPOSABLES__"),
					Track.to_string(),
				));

				Environment
					.push((String::from("__LAND_DEFINES__"), Defines.clone()));

				if let Some(Variant) = Variant.as_deref() {
					Environment
						.push((String::from("Variant"), Variant.to_string()));
				}

				let Specification =
					Hosted::Process::Specification::Specification::New(Program::Fn("pnpm"))
						.With_Arguments(Arguments)
						.With_WorkingDirectory(Land.as_path())
						.With_Environment(Environment)
						.With_Stdin(Hosted::Process::Stdin::Stdin::Inherit)
						.With_Stdout(Hosted::Process::Output::Output::Inherit)
						.With_Stderr(Hosted::Process::Output::Output::Inherit);

				let Outcome = R!((
					Hosted::Process::Run::Block(
						&Specification,

						&Hosted::Process::Cancellation::New(),
					)
				) |> Context("turbo"))?;

				match Outcome.Success {
					true => Ok(()),

					false => {
						let Status = Outcome
							.ExitCode
							.map(|Code| format!("exit status: {Code}"))
							.unwrap_or_else(|| {
								String::from("exit status: terminated")
							});

						Err(format!(
							"turbo prepublishOnly failed for {Name} ({Status})"
						))
					},
				}
			},
		);

		let Outcome: Result<(), String> =
			Task.await.await.map_err(|Cause| {
				format!("turbo prepublishOnly task failed: {Cause}")
			})?;

		Outcome
	}
}

use super::super::{Owner::Program, Runner};
