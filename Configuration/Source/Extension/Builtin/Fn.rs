//! # Extension::Builtin::Fn: stage pinned built-ins into the extensions root
//!
//! ## Contract
//!
//! - `Fn(&Layout::RestLayoutRow) -> Result<()>`: reads the upstream product's
//!   `builtInExtensions`, selects the mode from `LandBuiltinExtensionMode`, and
//!   stages every pin into `<Target>/<Extension>/<name>` before the manifest
//!   scan runs.
//! - `Stage_With(&Request) -> Result<Outcome>`: for each pin, looks for a
//!   cached archive whose SHA-256 matches the pin, otherwise downloads the
//!   exact version from the configured gallery (unless offline), verifies the
//!   SHA-256 before writing the cache or extracting, extracts into a hidden
//!   sibling temporary directory and publishes it by rename.
//! - `MUST` report a missing, unverified or unstaged pin and continue in the
//!   default `Auto`/`Cache` modes; in `Require` mode it returns an error naming
//!   the pin (mechanism: `Request.Require`).
//! - `MUST` not attempt the network for later pins after a transport error
//!   (mechanism: `NetworkAvailable`), so an offline build fails fast once per
//!   stage rather than waiting on every pin. The default `Auto` mode bounds one
//!   gallery request to a 5 second connect timeout and a 30 second total
//!   timeout, then soft-skips; `LandBuiltinExtensionMode=cache` disables
//!   network entirely for strictly offline builds.
//!
//! ## Limits
//!
//! - The stage does not add a pin to the product document or change the
//!   manifest format; the existing manifest scan records every staged directory
//!   as a built-in.
//! - A checksum mismatch is never staged or cached; in soft mode it is reported
//!   and skipped, in `Require` mode it fails the build.
//! - Downloads are buffered in memory (the pinned archives are small VSIX
//!   files); no streaming download or retry loop is implemented.

/// Explicit inputs of one staging pass.
pub struct Request {
	/// The staging extensions root (`<Target>/extensions`).
	pub ExtensionsRoot: std::path::PathBuf,

	/// The pinned built-in extensions to stage, in product order.
	pub Pins: Vec<super::Pin::BuiltinPin>,

	/// The configured gallery `serviceUrl`, when one is available.
	pub Gallery: Option<String>,

	/// Cache directories in lookup order; the first is written on a fetch.
	pub CacheDirectories: Vec<std::path::PathBuf>,

	/// Whether network access is disabled for this pass.
	pub Offline: bool,

	/// Whether a missing or unverified pin fails the pass.
	pub Require: bool,
}

/// What one staging pass produced.
pub struct Outcome {
	/// The `<name>@<version>` labels that were staged.
	pub Staged: Vec<String>,

	/// The `<name>@<version>` labels that could not be staged.
	pub Missing: Vec<String>,
}

/// Stage the pinned built-ins for the tree Rest is producing.
///
/// # Errors
///
/// Returns an error when the staging root cannot be created, or when
/// `Require` mode is on and a pin cannot be verified and staged.
pub async fn Fn(Paths: &crate::Layout::RestLayoutRow) -> anyhow::Result<()> {
	let Mode = super::Mode::Fn::Fn();

	if Mode == super::Mode::Enum::BuiltinModeEnum::Off {
		println!("builtin-extensions\tdisabled by LandBuiltinExtensionMode");

		return Ok(());
	}

	let Require = Mode == super::Mode::Enum::BuiltinModeEnum::Require;

	let Offline = Mode == super::Mode::Enum::BuiltinModeEnum::Cache
		|| super::Mode::Offline::Fn();

	let ProductPath =
		std::path::Path::new(Paths.Dependency).join("product.json");

	let Product: serde_json::Value = match Hosted::File::Reads::Read::Fn(&ProductPath)
		.map_err(|Cause| format!("{}: {Cause}", ProductPath.display()))
		.and_then(|Text| {
			serde_json::from_str::<serde_json::Value>(&Text)
				.map_err(|Cause| format!("{}: {Cause}", ProductPath.display()))
		}) {
		Ok(Product) => Product,

		Err(Cause) => {
			if Require {
				anyhow::bail!("builtin-extensions: cannot read pins: {Cause}");
			}

			println!(
				"builtin-extensions\twarn: cannot read pins: {Cause}; \
					 skipped"
			);

			return Ok(());
		},
	};

	let Pins = match super::Pin::Fn(&Product) {
		Ok(Pins) => Pins,

		Err(Cause) => {
			if Require {
				anyhow::bail!("builtin-extensions: {Cause}");
			}

			println!("builtin-extensions\twarn: {Cause}; skipped");

			return Ok(());
		},
	};

	if Pins.is_empty() {
		println!("builtin-extensions\tno builtInExtensions declared");

		return Ok(());
	}

	let ExtensionsRoot =
		std::path::Path::new(Paths.Target).join(Paths.Extension);

	Hosted::File::Writes::Ensure::Fn(&ExtensionsRoot).map_err(|Cause| {
		anyhow::anyhow!(
			"builtin-extensions: create {}: {Cause}",
			ExtensionsRoot.display()
		)
	})?;

	let Request = Request {
		ExtensionsRoot,

		Pins,

		Gallery: super::Gallery::Configured::Fn(std::path::Path::new(
			Paths.Target,
		)),

		CacheDirectories: super::Cache::Directories::Fn(),

		Offline,

		Require,
	};

	let Outcome = Stage_With(&Request).await?;

	println!(
		"builtin-extensions\t{} staged, {} missing",
		Outcome.Staged.len(),
		Outcome.Missing.len()
	);

	Ok(())
}

/// Stage explicit pins with explicit gallery, cache and policy inputs.
///
/// # Errors
///
/// Returns an error when `Request.Require` is on and a pin cannot be
/// verified and staged, or when the staging root cannot be created.
pub async fn Stage_With(Request: &Request) -> anyhow::Result<Outcome> {
	Hosted::File::Writes::Ensure::Fn(&Request.ExtensionsRoot).map_err(|Cause| {
		anyhow::anyhow!(
			"builtin-extensions: create {}: {Cause}",
			Request.ExtensionsRoot.display()
		)
	})?;

	let mut Client: Option<reqwest::Client> = None;

	let mut NetworkAvailable = !Request.Offline;

	let mut Outcome = Outcome { Staged: Vec::new(), Missing: Vec::new() };

	for Pin in &Request.Pins {
		let Label = format!("{}@{}", Pin.Name, Pin.Version);

		let mut Selected: Option<(Vec<u8>, String)> = None;

		for Candidate in
			super::Cache::Candidates::Fn(&Request.CacheDirectories, Pin)
		{
			if !Candidate.is_file() {
				continue;
			}

			let Bytes = match Hosted::File::Reads::Bytes::Fn(&Candidate) {
				Ok(Bytes) => Bytes,

				Err(Cause) => {
					println!(
						"builtin-extensions\twarn: cannot read cache {} \
						 for {Label}: {Cause}",
						Candidate.display()
					);

					continue;
				},
			};

			match super::Verify::Fn(&Bytes, &Pin.SHA256) {
				Ok(()) => {
					Selected =
						Some((Bytes, format!("cache {}", Candidate.display())));

					break;
				},

				Err(Cause) => {
					println!(
						"builtin-extensions\twarn: ignoring cache {} for \
						 {Label}: {Cause}",
						Candidate.display()
					);
				},
			}
		}

		if Selected.is_none() && NetworkAvailable {
			let URL = match Request.Gallery.as_deref() {
				Some(Service) => super::Gallery::URL::Fn(Service, Pin),

				None => None,
			};

			match URL {
				None => {
					println!(
						"builtin-extensions\twarn: no configured gallery \
						 URL for {Label}; no extensionsGallery.serviceUrl \
						 in the product documents"
					);

					NetworkAvailable = false;
				},

				Some(URL) => {
					if Client.is_none() {
						match reqwest::Client::builder()
							.user_agent("VSCode Build")
							.connect_timeout(std::time::Duration::from_secs(5))
							.timeout(std::time::Duration::from_secs(30))
							.build()
						{
							Ok(Built) => Client = Some(Built),

							Err(Cause) => {
								println!(
									"builtin-extensions\twarn: cannot \
									 build HTTP client for {Label}: {Cause}"
								);

								NetworkAvailable = false;
							},
						}
					}

					if let Some(Active) = Client.as_ref() {
						match Active
							.get(&URL)
							.header("X-Market-Client-Id", "VSCode Build")
							.header(
								"X-Market-User-Id",
								"291C1CD0-051A-4123-9B4B-30D60EF52EE2",
							)
							.send()
							.await
						{
							Ok(Response) => {
								let Status = Response.status();

								if !Status.is_success() {
									println!(
										"builtin-extensions\twarn: gallery \
										 {URL} answered {Status} for {Label}"
									);
								} else {
									match Response.bytes().await {
										Ok(Bytes) => {
											let Bytes = Bytes.to_vec();

											match super::Verify::Fn(
												&Bytes,
												&Pin.SHA256,
											) {
												Ok(()) => {
													if let Some(
														CacheDirectory,
													) = Request
														.CacheDirectories
														.first()
													{
														if let Err(Cause) =
															super::Cache::Write::Fn(
																CacheDirectory,

																Pin,

																&Bytes,
															)

														{
															println!(
																"builtin-extensions\twarn: cannot cache {Label}: {Cause}"
															);
														}
													}

													Selected = Some((
														Bytes,
														format!(
															"gallery {URL}"
														),
													));
												},

												Err(Cause) => {
													println!(
														"builtin-extensions\twarn: gallery {URL} for {Label}: {Cause}"
													);
												},
											}
										},

										Err(Cause) => {
											println!(
												"builtin-extensions\twarn: \
												 download body for {Label} \
												 failed: {Cause}"
											);

											NetworkAvailable = false;
										},
									}
								}
							},

							Err(Cause) => {
								println!(
									"builtin-extensions\twarn: fetch \
									 {Label} from {URL} failed: {Cause}"
								);

								NetworkAvailable = false;
							},
						}
					}
				},
			}
		}

		let Some((Bytes, Source)) = Selected else {
			let Message = format!(
				"{Label} is not available (no verified cache archive; \
				 network {})",
				match Request.Offline || !NetworkAvailable {
					true => "disabled or unavailable",

					false => "did not provide a verified archive",
				}
			);

			if Request.Require {
				anyhow::bail!("builtin-extensions: {Message}");
			}

			println!("builtin-extensions\twarn: {Message}");

			Outcome.Missing.push(Label);

			continue;
		};

		match Stage_Archive(&Request.ExtensionsRoot, Pin, &Bytes) {
			Ok(Files) => {
				println!(
					"builtin-extensions\tstaged {Label} from {Source} \
					 ({Files} file(s))"
				);

				Outcome.Staged.push(Label);
			},

			Err(Cause) => {
				if Request.Require {
					anyhow::bail!(
						"builtin-extensions: cannot stage {Label}: {Cause}"
					);
				}

				println!(
					"builtin-extensions\twarn: cannot stage {Label}: {Cause}"
				);

				Outcome.Missing.push(Label);
			},
		}
	}

	Ok(Outcome)
}

/// Extract one verified archive into a hidden sibling and publish it by
/// renaming it over the final `<ExtensionsRoot>/<name>` directory.
fn Stage_Archive(
	Root: &std::path::Path,

	Pin: &super::Pin::BuiltinPin,

	Bytes: &[u8],
) -> Result<usize, String> {
	static NEXT: std::sync::atomic::AtomicU64 =
		std::sync::atomic::AtomicU64::new(0);

	let Temp = Root.join(format!(
		".{}.{}.{}.tmp",
		Pin.Name,
		std::process::id(),
		NEXT.fetch_add(1, std::sync::atomic::Ordering::Relaxed)
	));

	let _ = std::fs::remove_dir_all(&Temp);

	std::fs::create_dir_all(&Temp)
		.map_err(|Cause| format!("create {}: {Cause}", Temp.display()))?;

	let Files = match super::Extract::Fn(Bytes, &Temp, Pin.Metadata.as_ref()) {
		Ok(Files) => Files,

		Err(Cause) => {
			let _ = std::fs::remove_dir_all(&Temp);

			return Err(Cause);
		},
	};

	// The verified archive is still one VSIX: its staged manifest must agree
	// with the product pin's `name@version` before the directory is published.
	let ManifestPath = Temp.join("package.json");

	let ManifestValue: serde_json::Value =
		match Hosted::File::Reads::Read::Fn(&ManifestPath).ok().and_then(|Text| {
			serde_json::from_str::<serde_json::Value>(&Text).ok()
		}) {
			Some(Value) => Value,

			None => {
				let _ = std::fs::remove_dir_all(&Temp);

				return Err(format!(
					"staged manifest {} is unreadable",
					ManifestPath.display()
				));
			},
		};

	let Parsed =
		Hosted::ExtensionManifest::Parse::Fn(&Pin.Name, &ManifestValue);

	match Hosted::ExtensionCompatibility::VSIX::Pin_Matches_Manifest::Fn(
		&Pin.Name,

		&Pin.Version,

		&Parsed,
	) {
		Hosted::ExtensionCompatibility::Answer::Compatibility::Enum::Compatible => {},

		Hosted::ExtensionCompatibility::Answer::Compatibility::Enum::Refused(Reasons) => {
			let _ = std::fs::remove_dir_all(&Temp);

			let Detail: Vec<String> =
				Reasons.iter().map(|Each| Each.to_string()).collect();

			return Err(format!(
				"pin {}@{} does not match staged manifest: {}",

				Pin.Name,

				Pin.Version,

				Detail.join("; ")
			));
		},
	}

	let Final = Root.join(&Pin.Name);

	if Final.is_dir() {
		if let Err(Cause) = std::fs::remove_dir_all(&Final) {
			let _ = std::fs::remove_dir_all(&Temp);

			return Err(format!("remove stale {}: {Cause}", Final.display()));
		}
	} else if Final.exists() {
		if let Err(Cause) = std::fs::remove_file(&Final) {
			let _ = std::fs::remove_dir_all(&Temp);

			return Err(format!("remove stale {}: {Cause}", Final.display()));
		}
	}

	if let Err(Cause) = std::fs::rename(&Temp, &Final) {
		let _ = std::fs::remove_dir_all(&Temp);

		return Err(format!("publish {}: {Cause}", Final.display()));
	}

	Ok(Files)
}
