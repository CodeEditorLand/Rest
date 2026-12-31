//! # Fact::Upstream::EffectClaims::Fn: reflect every domain's claim predicate and arms
//!
//! ## Contract
//!
//! - `Fn(<domains dir>, <channel file>) -> Result<Vec<Row::Struct>, String>`:
//!   parses every domain under Mountain's `Track/Effect/CreateEffectForRequest`
//!   with `syn`, extracts the method strings its predicate accepts and the
//!   literal arms its effect constructor dispatches, and resolves each exact
//!   string against the wire vocabulary owned by `Common::IPC::Channel`.
//! - A domain is either a leaf directory `<Name>/` containing `Matches.rs`
//!   (predicate `Fn`) and normally `CreateEffect.rs` (constructor `Fn`), or a
//!   legacy flat module `<Name>.rs` containing `Matches` and `CreateEffect`
//!   under those old names. The domain name is the directory name or file stem.
//!   A leaf directory and its thin `<Name>.rs` router contribute one domain,
//!   never duplicate rows.
//! - Scans only top-level entries of the domains directory: directories without
//!   `Matches.rs` (such as `Utilities` and `Domains`) are skipped, and
//!   `MainThread`'s subdomain directories are not recursed into. Legacy flat
//!   files without `Matches` (thin routers) are skipped, and `Utilities.rs` is
//!   skipped by name.
//! - Leaf predicates and constructors go through the same Syntax readers as
//!   legacy modules: a predicate that delegates to `crate::EffectClaims` reads
//!   the generated `Rows` for the domain and prunes every `Exact` row whose
//!   method is not among the current `CreateEffect` literal arms (including
//!   nested family constructors), while `Prefix`, `Suffix` and `Gate` rows
//!   stay. Every current literal `CreateEffect` arm not already an `Exact`
//!   claim is appended as `Exact` through `Prune::Append` (for leaf and legacy
//!   domains, delegated or literal), so a warm store gains newly added arms
//!   (for example the Webview custom-editor backup/outline/navigation arms)
//!   while retired exact claims are pruned. A generated table whose only rows
//!   are `Gate` placeholders falls back to the constructor's current literal
//!   arms, so a delegated domain that was previously empty gains its claims on
//!   the next reflection instead of staying a wildcard forever. Otherwise its
//!   literal forms and the constructor's literal match arms are read. A module
//!   without its predicate function is skipped, never guessed.
//! - Refuses an unreadable domain directory, leaf/legacy module or channel
//!   file, and an unparseable leaf/legacy module or channel file with `Err`.
//!
//! ## Limits
//!
//! - `CreateEffect` arm scanning reads only literal patterns at the outer
//!   `match MethodName`; a guard or binding arm is not a claim.
//! - Vocabulary resolution is a normalised comparison; a domain alias whose
//!   prefix differs still reports `Known == false`.
//! - Reads only top-level domain entries; a nested `Matches.rs` (for example
//!   under `MainThread`'s family directories) is not a domain.

/// Reflect every domain's predicate and effect constructor arms into claim
/// rows.
///
/// A domain is a leaf directory `<Name>/` with `Matches.rs` (and normally
/// `CreateEffect.rs`) or a legacy flat `<Name>.rs` module with `Matches` (and
/// `CreateEffect`). Only top-level domain entries are read.
///
/// # Errors
///
/// Returns a message when the domain directory, a leaf or legacy domain source
/// or the channel file cannot be read, or when a leaf or legacy domain source
/// or the channel file does not parse.
pub fn Fn(Domains:&Path, Channel:&Path) -> Result<Vec<Row::ContractRowRow>, String> {
	let Wires:BBTreeSet<String> = Wires::Fn(Channel)?
		.into_iter()
		.map(|Each| Normalise::Fn(&Each))
		.collect();

	let Generated = Generated::Fn(Domains);

	let Entries = std::fs::read_dir(Domains).map_err(|Cause| {
		format!("effect claims domain directory {}: {Cause}", Domains.display())
	})?;

	// (domain name, leaf directory or legacy file path, is leaf directory)
	let mut Sources:Vec<(String, PathBuf, bool)> = Vec::new();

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

	// Domain-name order matches the legacy flat-file order; a leaf directory
	// sorts before a same-named flat module so it owns the domain's rows.
	Sources.sort_by(|A, B| {
		A.0.cmp(&B.0).then_with(|| B.2.cmp(&A.2)).then_with(|| A.1.cmp(&B.1))
	});

	// Each domain source is independent; parse and derive its rows concurrently
	// on the shared Hosted Rayon pool and fold in sorted source order below so
	// first-error and first-source-wins (leaf directory before same-named flat
	// module) semantics match a sequential pass.
	let Outcomes:Vec<Result<Domain_Outcome, String>> =
		super::super::Contribution::Parallel_Map(&Sources, |(Domain, Path, Leaf)| {
			let Leaf = *Leaf;

			let mut Claims:Vec<(String, &'static str)>;

			if Leaf {
				let MatchesPath = Path.join("Matches.rs");

				let Text = Hosted::Scan::File::Text(&MatchesPath)
					.map_err(|Cause| {
						format!(
							"effect claims leaf {}: {Cause}",
							MatchesPath.display()
						)
					})?;

				let Source = syn::parse_file(&Text).map_err(|Cause| {
					format!(
						"effect claims leaf {}: {Cause}",
						MatchesPath.display()
					)
				})?;

				let Some(Matches) = Function::Fn(&Source, "Fn") else {
					return Ok(Domain_Outcome::Skipped);
				};

				let Delegated = Delegates::Fn(&Matches.block);

				let CurrentArms = CurrentArms::Fn(Path)?;

				Claims = match Delegated {
					true => Prune::Fn(
						Generated.get(Domain).cloned().unwrap_or_default(),
						&CurrentArms,
					),

					false => Forms::Fn(&Matches.block.stmts),
				};

				if Claims.iter().all(|(_, Kind)| *Kind == "Gate")
					&& !CurrentArms.is_empty()
				{
					Claims.clear();
				}

				Claims = Prune::Append(Claims, &CurrentArms);
			} else {
				let Text = Hosted::Scan::File::Text(Path).map_err(|Cause| {
					format!("effect claims legacy {}: {Cause}", Path.display())
				})?;

				let Source = syn::parse_file(&Text).map_err(|Cause| {
					format!("effect claims legacy {}: {Cause}", Path.display())
				})?;

				let Some(Matches) = Function::Fn(&Source, "Matches") else {
					return Ok(Domain_Outcome::Skipped);
				};

				let Delegated = Delegates::Fn(&Matches.block);

				let CurrentArms:Vec<String> = Function::Fn(&Source, "CreateEffect")
					.map(|Effect| Arms::Fn(&Effect.block.stmts))
					.unwrap_or_default();

				Claims = match Delegated {
					true => Prune::Fn(
						Generated.get(Domain).cloned().unwrap_or_default(),
						&CurrentArms,
					),

					false => Forms::Fn(&Matches.block.stmts),
				};

				if Claims.iter().all(|(_, Kind)| *Kind == "Gate")
					&& !CurrentArms.is_empty()
				{
					Claims.clear();
				}

				Claims = Prune::Append(Claims, &CurrentArms);
			}

			let Rows = match Claims.is_empty() {
				true => vec![Row::ContractRowRow {
					Domain:Domain.clone(),

					Method:String::from("*"),

					Kind:String::from("Gate"),

					Known:false,
				}],

				false => Claims
					.into_iter()
					.map(|(Method, Kind)| {
						let Known = Kind == "Exact"
							&& Resolves::Fn(&Wires, &Normalise::Fn(&Method));

						Row::ContractRowRow {
							Domain:Domain.clone(),

							Method,

							Kind:String::from(Kind),

							Known,
						}
					})
					.collect(),
			};

			Ok(Domain_Outcome::Done { Domain:Domain.clone(), Leaf, Rows })
		});

	let mut Out:Vec<Row::ContractRowRow> = Vec::new();

	let mut Handled:BBTreeSet<String> = BBTreeSet::new();

	for Outcome in Outcomes {
		let Domain_Outcome::Done { Domain, Leaf, Rows } = Outcome? else {
			continue;
		};

		if !Leaf && Handled.contains(&Domain) {
			continue;
		}

		Out.extend(Rows);

		Handled.insert(Domain);
	}

	Ok(Out)
}

/// One domain source's independent effect-claims derivation.
enum Domain_Outcome {
	Skipped,

	Done { Domain:String, Leaf:bool, Rows:Vec<Row::ContractRowRow> },
}

use std::path::{Path, PathBuf};

use bbtree::unsync::BBTreeSet;

use super::{
	Contract::{Generated, Normalise, Prune, Resolves, Row, Wires},
	Syntax::{Arms, CurrentArms, Delegates, Forms, Function},
};
