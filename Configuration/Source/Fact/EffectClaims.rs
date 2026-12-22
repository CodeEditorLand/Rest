//! # Fact::EffectClaims: the Track/Effect claim table reflected from source
//!
//! ## Contract
//!
//! - Declares the leaves: `Row` (`{ Domain, Method, Kind, Known }`), `Write`
//!   (the JSON table), `Alias` (domain-to-wire prefix aliases), `Normalise`
//!   (comparison spelling), `Resolves` (does an exact claim name a wire),
//!   `WireRow`/`Wires` (the channel table read), `Generated` (the committed
//!   generated rows), `Array`, `Delegates`, `Function`, `Find`, `Forms`,
//!   `ExprForms`, `Arms`, `Patterns`, `IsMethod` and `Literal` (the `syn`
//!   readers).
//! - `Fn(<domains dir>, <channel file>) -> Result<Vec<Row::Struct>, String>`:
//!   parses every domain module under Mountain's
//!   `Track/Effect/CreateEffectForRequest` with `syn`, extracts the method
//!   strings its `Matches` function accepts and the literal arms its
//!   `CreateEffect` match dispatches, and resolves each exact string against
//!   the wire vocabulary owned by `Common::IPC::Channel`.
//! - `CreateEffect` match arms are the claim source for a domain whose
//!   `Matches` carries no literal (the generated `Claims` shape), so such a
//!   domain can switch to `Claims` without circularity; a domain whose
//!   `Matches` has a literal keeps that predicate as its authority.
//! - A domain whose `Matches` delegates to `crate::EffectClaims::Matches` or
//!   `Claims` keeps its reflected kind (`Exact`/`Prefix`/`Suffix`/`Gate`) from
//!   the committed generated `Rows` table (`Generated/EffectClaims.rs` beside
//!   the domains' `Source` ancestor), so switching a prefix domain does not
//!   lose its prefix claim on the next fact scan.
//! - `MUST` derive every claim from the parsed module AST (`syn::File`), never
//!   by byte or line scanning (mechanism: `syn` items, `ExprMatch` arms, `Pat`
//!   literals); no wire name is listed here.
//! - Refuses an unreadable domain directory, an unparseable module or channel
//!   file with `Err` (mechanism: `Result`); a module without a `Matches`
//!   function is skipped, never guessed.
//!
//! ## Limits
//!
//! - `CreateEffect` arm scanning reads only literal patterns at the outer
//!   `match MethodName`; a guard or binding arm is not a claim.
//! - Vocabulary resolution is a normalised comparison (case, `.` and `:` folded
//!   to `:`); a domain alias whose prefix differs (`Authentication` vs `auth`)
//!   still reports `Known == false`.
//!
//! Because: the claim table was hand-listed in every domain's `Matches` and
//! duplicated the IPC vocabulary; reflecting it makes the build the single
//! author of the routing facts.

pub mod Alias;

pub mod Array;

pub mod Arms;

pub mod Delegates;

pub mod ExprForms;

pub mod Find;

pub mod Forms;

pub mod Function;

pub mod Generated;

pub mod IsMethod;

pub mod Literal;

pub mod Normalise;

pub mod Patterns;

pub mod Resolves;

pub mod Row;

pub mod WireRow;

pub mod Wires;

pub mod Write;

use std::{
	collections::{
		BTreeMap,
		BTreeSet,
	},
	path::{
		Path,
		PathBuf,
	},
};

/// Reflect every domain's `Matches` predicate and `CreateEffect` arms into
/// claim rows.
///
/// # Errors
///
/// Returns a message when the domain directory or channel file cannot be
/// read, or when a module or the channel file does not parse.
pub fn Fn(Domains:&Path, Channel:&Path) -> Result<Vec<Row::Struct>, String> {
	let Wires:BTreeSet<String> = Wires::Fn(Channel)?
		.into_iter()
		.map(|Each| Normalise::Fn(&Each))
		.collect();

	let Generated = Generated::Fn(Domains);

	let Entries = std::fs::read_dir(Domains).map_err(|Cause| {
		format!("effect claims {}: {Cause}", Domains.display())
	})?;

	let mut Files:Vec<PathBuf> = Vec::new();

	for Entry in Entries {
		let Entry = Entry.map_err(|Cause| {
			format!("effect claims {}: {Cause}", Domains.display())
		})?;

		let Path = Entry.path();

		if Path.extension().and_then(|Each| Each.to_str()) != Some("rs") {
			continue;
		}

		if Path.file_stem().and_then(|Each| Each.to_str()) == Some("Utilities")
		{
			continue;
		}

		Files.push(Path);
	}

	Files.sort();

	let mut Out:Vec<Row::Struct> = Vec::new();

	for File in Files {
		let Some(Domain) =
			File.file_stem().and_then(|Each| Each.to_str()).map(str::to_owned)
		else {
			continue;
		};

		let Text = std::fs::read_to_string(&File).map_err(|Cause| {
			format!("effect claims {}: {Cause}", File.display())
		})?;

		let Source = syn::parse_file(&Text)
			.map_err(|Cause| format!("{}: {Cause}", File.display()))?;

		let Some(Matches) = Function::Fn(&Source, "Matches") else {
			continue;
		};

		let mut Claims:Vec<(String, &'static str)> =
			match Delegates::Fn(&Matches.block) {
				true => Generated.get(&Domain).cloned().unwrap_or_default(),

				false => Forms::Fn(&Matches.block.stmts),
			};

		if Claims.is_empty() {
			if let Some(Effect) = Function::Fn(&Source, "CreateEffect") {
				for Arm in Arms::Fn(&Effect.block.stmts) {
					Claims.push((Arm, "Exact"));
				}
			}
		}

		if Claims.is_empty() {
			Out.push(Row::Struct {
				Domain,

				Method:String::from("*"),

				Kind:String::from("Gate"),

				Known:false,
			});

			continue;
		}

		for (Method, Kind) in Claims {
			let Known = Kind == "Exact"
				&& Resolves::Fn(&Wires, &Normalise::Fn(&Method));

			Out.push(Row::Struct {
				Domain:Domain.clone(),

				Method,

				Kind:String::from(Kind),

				Known,
			});
		}
	}

	Ok(Out)
}
