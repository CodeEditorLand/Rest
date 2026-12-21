//! # Fact::EffectClaims: the Track/Effect claim table reflected from source
//!
//! ## Contract
//!
//! - `Fn(<domains dir>, <channel file>) -> Result<Vec<Row>, String>`: reads
//!   every domain module under Mountain's
//!   `Track/Effect/CreateEffectForRequest`, extracts the method strings its
//!   `Matches` function accepts, and resolves each exact string against the
//!   wire vocabulary owned by `Common::IPC::Channel`.
//! - `Row`: `{ Domain, Method, Kind, Known }` where `Kind` is `Exact` (match
//!   arm or `==`), `Prefix` (`starts_with`), `Suffix` (`ends_with`) or `Gate`
//!   (a domain whose predicate carries no literal, e.g. the shim). `Known` is
//!   true when an `Exact` method is a wire in the channel table.
//! - `Write(<dir>, <rows>) -> Result<usize, String>`: writes
//!   `<dir>/effectClaims.json`.
//! - `MUST` derive every claim from the module text; no wire name is listed
//!   here (mechanism: scan of the `Matches` body).
//! - Refuses an unreadable domain directory or channel file with `Err`
//!   (mechanism: `Result`); a module without a `Matches` function is skipped,
//!   never guessed.
//!
//! ## Limits
//!
//! - Reads only the `Matches` predicate, not the `CreateEffect` match arms; the
//!   two are kept in agreement by the consumer's own tests.
//! - Vocabulary resolution is exact string equality against `Channel.rs` wire
//!   literals; legacy dotted aliases are reported with `Known == false`.
//!
//! Because: the claim table was hand-listed in every domain's `Matches` and
//! duplicated the IPC vocabulary; reflecting it makes the build the single
//! author of the routing facts.

use std::{
	collections::BTreeSet,
	path::{Path, PathBuf},
};

/// One claimed method, with its domain and how the domain matches it.
#[derive(Debug, Clone, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
pub struct Row {
	/// The domain module name (e.g. `Clipboard`).
	pub Domain:String,

	/// The method or prefix the domain claims.
	pub Method:String,

	/// `Exact`, `Prefix`, `Suffix` or `Gate`.
	pub Kind:String,

	/// Whether an `Exact` method is a wire in `Common::IPC::Channel`.
	pub Known:bool,
}

/// Reflect every domain's `Matches` predicate into claim rows.
///
/// # Errors
///
/// Returns a message when the domain directory or channel file cannot be
/// read.
pub fn Fn(Domains:&Path, Channel:&Path) -> Result<Vec<Row>, String> {
	let Wires = Wires_Of(Channel)?;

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

	let mut Out:Vec<Row> = Vec::new();

	for File in Files {
		let Some(Domain) =
			File.file_stem().and_then(|Each| Each.to_str()).map(str::to_owned)
		else {
			continue;
		};

		let Text = std::fs::read_to_string(&File).map_err(|Cause| {
			format!("effect claims {}: {Cause}", File.display())
		})?;

		let Some(Body) = Matches_Body(&Text) else {
			continue;
		};

		let Claims = Claims_Of(&Body);

		if Claims.is_empty() {
			Out.push(Row {
				Domain,
				Method:String::from("*"),
				Kind:String::from("Gate"),
				Known:false,
			});

			continue;
		}

		for (Method, Kind) in Claims {
			let Known = Kind == "Exact" && Wires.contains(&Method);

			Out.push(Row {
				Domain:Domain.clone(),
				Method,
				Kind:String::from(Kind),
				Known,
			});
		}
	}

	Ok(Out)
}

/// Write the reflected rows to `<Dir>/effectClaims.json`.
///
/// # Errors
///
/// Returns a message when the directory or table file cannot be written.
pub fn Write(Dir:&Path, Rows:&[Row]) -> Result<usize, String> {
	std::fs::create_dir_all(Dir)
		.map_err(|Cause| format!("fact tree dir {}: {Cause}", Dir.display()))?;

	std::fs::write(
		Dir.join("effectClaims.json"),
		serde_json::to_string_pretty(Rows)
			.map_err(|Cause| format!("fact tree effectClaims: {Cause}"))?,
	)
	.map_err(|Cause| format!("fact tree write effectClaims: {Cause}"))?;

	Ok(Rows.len())
}

/// The wire strings declared in `Common::IPC::Channel`'s `Variant => "wire"`
/// table.
fn Wires_Of(Channel:&Path) -> Result<BTreeSet<String>, String> {
	let Text = std::fs::read_to_string(Channel).map_err(|Cause| {
		format!("effect claims {}: {Cause}", Channel.display())
	})?;

	let mut Wires:BTreeSet<String> = BTreeSet::new();

	for Line in Text.lines() {
		let Line = Line.trim();

		let Some((_, Rest)) = Line.split_once("=>") else {
			continue;
		};

		let Rest = Rest.trim();

		let Some(Rest) = Rest.strip_prefix('"') else {
			continue;
		};

		let Some(End) = Rest.find('"') else {
			continue;
		};

		Wires.insert(Rest[..End].to_owned());
	}

	Ok(Wires)
}

/// The brace-balanced body of `pub fn Matches` in one module.
fn Matches_Body(Text:&str) -> Option<String> {
	let Start = Text.find("pub fn Matches")?;

	let Rest = &Text[Start..];

	let Open = Rest.find('{')?;

	let mut Depth = 0usize;

	for (Index, Char) in Rest[Open..].char_indices() {
		match Char {
			'{' => Depth += 1,

			'}' => {
				Depth -= 1;

				if Depth == 0 {
					return Some(Rest[Open..=Open + Index].to_owned());
				}
			},

			_ => {},
		}
	}

	None
}

/// The `(method, kind)` pairs one `Matches` body claims, in source order.
fn Claims_Of(Body:&str) -> Vec<(String, &'static str)> {
	let mut Out:Vec<(String, &'static str)> = Vec::new();

	let Bytes = Body.as_bytes();

	let mut Index = 0usize;

	while Index < Bytes.len() {
		if Bytes[Index] != b'"' {
			Index += 1;

			continue;
		}

		let Start = Index + 1;

		let mut End = Start;

		while End < Bytes.len() && Bytes[End] != b'"' {
			End += 1;
		}

		if End >= Bytes.len() {
			break;
		}

		let Method = Body[Start..End].to_owned();

		let Before = Body[..Index].trim_end();

		let Kind = if Before.ends_with("starts_with(") {
			"Prefix"
		} else if Before.ends_with("ends_with(") {
			"Suffix"
		} else {
			"Exact"
		};

		if !Out.iter().any(|(Each, _)| *Each == Method) {
			Out.push((Method, Kind));
		}

		Index = End + 1;
	}

	Out
}
