//! # Fact::Upstream::EffectClaimPolicy::Derive: derive the Land effect-claim policy rows
//!
//! ## Contract
//!
//! - `Fn(<domains dir>, <channel file>) -> Result<Vec<Row::ContractRowRow>,
//!   String>`: enumerates the top-level policy domains, reads each domain's
//!   `Matches` predicate and `CreateEffect` literal arms, appends the current
//!   arms as `Exact` claims, derives the `Gate` wildcard for a domain with no
//!   claim and resolves every exact claim against the channel wire set.
//! - `Input_Digest(<Land root>) -> String`: semantic digest of the declared
//!   policy inputs (`Domains_Relative`, `Channel_Relative`) through the shared
//!   `Hosted::Digest::Tree` and `Hosted::Stage::Digest_Parts` owners.
//! - Refuses an unreadable domain directory, leaf/legacy module, constructor
//!   directory or channel file, and an unparseable leaf/legacy module or
//!   channel file with `Err`; a module without its predicate function is
//!   skipped, never guessed.
//!
//! ## Limits
//!
//! - Reads only top-level domain entries; a leaf directory and a same-named
//!   thin legacy router contribute one domain, never duplicate rows.
//! - `CreateEffect` arm scanning reads only literal patterns at the outer
//!   `match MethodName`; a guard or binding arm is not a claim.

/// Relative path of the Land effect-claim policy domains directory.
pub const Domains_Relative: &str =
	"Element/Mountain/Configuration/Source/Track/Effect/CreateEffectForRequest";

/// Relative path of the channel wire vocabulary source.
pub const Channel_Relative: &str =
	"Element/Common/Configuration/Source/Workbench/IPC/Channel.rs";

/// Derive every Land policy domain's current claim rows.
///
/// # Errors
///
/// Returns a message when the domain directory, a leaf or legacy domain source,
/// a constructor file or the channel file cannot be read, or when a leaf or
/// legacy domain source or the channel file does not parse.
pub fn Fn(
	Domains: &Path,

	Channel: &Path,
) -> Result<Vec<Row::ContractRowRow>, String> {
	let Wires: BBTreeSet<String> = Wires::Fn(Channel)?
		.into_iter()
		.map(|Each| Normalise::Fn(&Each))
		.collect();

	let Entries = std::fs::read_dir(Domains).map_err(|Cause| {
		format!("effect claims domain directory {}: {Cause}", Domains.display())
	})?;

	// (domain name, leaf directory or legacy file path, is leaf directory)
	let mut Sources: Vec<(String, PathBuf, bool)> = Vec::new();

	for Entry in Entries {
		let Entry = Entry.map_err(|Cause| {
			format!(
				"effect claims domain directory {}: {Cause}",
				Domains.display()
			)
		})?;

		let Path = Entry.path();

		if Path.is_dir() {
			if Path.join("Matches.rs").is_file() {
				let Some(Domain) = Path
					.file_name()
					.and_then(|Each| Each.to_str())
					.map(str::to_owned)
				else {
					continue;
				};

				Sources.push((Domain, Path, true));
			}

			continue;
		}

		if Path.extension().and_then(|Each| Each.to_str()) != Some("rs") {
			continue;
		}

		if Path.file_stem().and_then(|Each| Each.to_str()) == Some("Utilities")
		{
			continue;
		}

		let Some(Domain) =
			Path.file_stem().and_then(|Each| Each.to_str()).map(str::to_owned)
		else {
			continue;
		};

		Sources.push((Domain, Path, false));
	}

	// Leaf directories own a same-named flat router's rows; the first source
	// wins, so a domain's rows never duplicate.
	Sources.sort_by(|A, B| {
		A.0.cmp(&B.0).then_with(|| B.2.cmp(&A.2)).then_with(|| A.1.cmp(&B.1))
	});

	let Outcomes: Vec<
		Result<(String, bool, Vec<Row::ContractRowRow>), String>,
	> = super::super::Contribution::Parallel_Map(
		&Sources,
		|(Domain, Path, Leaf)| {
			let Leaf = *Leaf;

			let Rows = if Leaf {
				let MatchesPath = Path.join("Matches.rs");

				let Text = Hosted::Scan::File::Text(&MatchesPath).map_err(
					|Cause| {
						format!(
							"effect claims leaf {}: {Cause}",
							MatchesPath.display()
						)
					},
				)?;

				let Source = syn::parse_file(&Text).map_err(|Cause| {
					format!(
						"effect claims leaf {}: {Cause}",
						MatchesPath.display()
					)
				})?;

				let Some(Matches) = Function::Fn(&Source, "Fn") else {
					return Ok((Domain.clone(), Leaf, Vec::new()));
				};

				let Arms = CurrentArms::Fn(Path)?;

				Claims::Fn(Domain, &Matches.block, &Arms, &Wires)
			} else {
				let Text = Hosted::Scan::File::Text(Path).map_err(|Cause| {
					format!("effect claims legacy {}: {Cause}", Path.display())
				})?;

				let Source = syn::parse_file(&Text).map_err(|Cause| {
					format!("effect claims legacy {}: {Cause}", Path.display())
				})?;

				let Some(Matches) = Function::Fn(&Source, "Matches") else {
					return Ok((Domain.clone(), Leaf, Vec::new()));
				};

				let Arms = Function::Fn(&Source, "CreateEffect")
					.map(|Effect| Arms::Fn(&Effect.block.stmts))
					.unwrap_or_default();

				Claims::Fn(Domain, &Matches.block, &Arms, &Wires)
			};

			Ok((Domain.clone(), Leaf, Rows))
		},
	);

	let mut Out: Vec<Row::ContractRowRow> = Vec::new();

	let mut Handled: BBTreeSet<String> = BBTreeSet::new();

	for Outcome in Outcomes {
		let (Domain, Leaf, Rows) = Outcome?;

		if Rows.is_empty() {
			continue;
		}

		if !Leaf && Handled.contains(&Domain) {
			continue;
		}

		Out.extend(Rows);

		Handled.insert(Domain);
	}

	Ok(Out)
}

/// Semantic digest of the declared Land policy inputs the derivation reads.
pub fn Input_Digest(Root: &Path) -> String {
	let mut Parts: Vec<String> = Vec::new();

	match Hosted::Digest::Tree::Directory(&Root.join(Domains_Relative)) {
		Ok((Digest, Bytes)) => {
			Parts.push(format!("directory={Domains_Relative}:{Digest}:{Bytes}"))
		},

		Err(_) => Parts.push(format!("directory={Domains_Relative}:missing")),
	}

	match Hosted::Digest::Tree::File(&Root.join(Channel_Relative)) {
		Ok((Digest, Bytes)) => {
			Parts.push(format!("file={Channel_Relative}:{Digest}:{Bytes}"));
		},

		Err(_) => Parts.push(format!("file={Channel_Relative}:missing")),
	}

	let Refs: Vec<&str> = Parts.iter().map(String::as_str).collect();

	Hosted::Stage::Digest_Parts(&Refs)
}

use std::path::{Path, PathBuf};

use bbtree::unsync::BBTreeSet;

use super::{
	super::EffectClaims::Contract::{Normalise, Row, Wires},
	Claims,
	Source::{Arms, CurrentArms, Function},
};
