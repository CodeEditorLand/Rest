//! # Fact::Scan::Symbols::Extract: one file's enum/const pairs, cached
//!
//! ## Contract
//!
//! - `Fn(<Path>, <Relative>, <Text>, <SHA>, <Config>, <Session>) ->
//!   Symbols::ScanSymbols`: returns the file's enum pairs and const pairs; the
//!   shared typed redb cache session is `None` when the cache is off.
//! - `Read_Indexed(<Relative>, <SHA>, <Config>, <Session>) ->
//!   Option<Symbols::ScanSymbols>`: the no-text fast path for a file whose matching
//!   index entry says it needs the pre-pass: returns the cached pairs (`Cached`
//!   true) when the symbol record for the content hash is valid, else `None` so
//!   the caller reads the text once and calls `Fn`.
//! - `MUST` treat a file whose text has neither `enum ` nor (`const ` with a
//!   quote) as empty without parsing or touching the cache.
//! - `MUST` parse at most once with a fresh allocator; a parse with diagnostics
//!   contributes nothing, exactly like the sequential scans.
//! - Refuses nothing: a cache miss, unreadable record or failed write is a
//!   miss, never an error of the scan.
//!
//! ## Limits
//!
//! - The record key covers the collector version, the walk-relative path and
//!   the content SHA-256; the output does not depend on other files.

/// Extract one file's enum and const pairs, reusing or storing the cache
/// record when enabled.
pub fn Fn(
	Path:&Path,

	Relative:&str,

	Text:Option<&str>,

	SHA:Option<&str>,

	Config:&Hosted::FactScan::Configuration::FactScanConfigurationRow,

	Session:Option<&Cache::Store::Session>,
) -> super::ScanSymbols {

	let mut Out = super::ScanSymbols::default();

	let Some(Text) = Text else {
		return Out;
	};

	let Needs_Enum = Text.contains("enum ");

	let Needs_Const =
		Text.contains("const ") && (Text.contains('\'') || Text.contains('"'));

	if !Needs_Enum && !Needs_Const {
		return Out;
	}

	let Key = match (Session, SHA) {
		(Some(_), Some(SHA)) => {
			Some(Cache::Key::Symbols::Fn(&Config.Version, Relative, SHA))
		},

		_ => None,
	};

	if let (Some(Session), Some(Key), Some(SHA)) =
		(Session, Key.as_deref(), SHA)

	{
		if let Some((Enums, Consts)) =
			Cache::Store::Read::Fn(Session, Relative, Key).and_then(|Record| {
				Cache::Record::Into_Symbols(
					Record,

					Key,

					&Config.Version,

					Relative,

					SHA,
				)
			}) {
			Out.Enums = Enums;

			Out.Consts = Consts;

			Out.Cached = true;

			return Out;
		}
	}

	let Allocator = Syntactic::TypeScript::Oxc::Allocator::default();

	let Parsed = Syntactic::TypeScript::Parse::File::Fn(
		&Allocator,

		Text,

		&Path.to_string_lossy(),
	);

	Out.Parsed = true;

	if Parsed.diagnostics.is_empty() {
		if Needs_Enum {
			Out.Enums = crate::Fact::Member::Enums::From::Fn(&Parsed.program);
		}

		if Needs_Const {
			Out.Consts = crate::Fact::Member::Consts::From::Fn(&Parsed.program);
		}
	}

	if let (Some(Session), Some(Key), Some(SHA)) =
		(Session, Key.as_deref(), SHA)

	{
		let Record = Cache::Record::Symbols(
			Key,

			&Config.Version,

			Relative,

			SHA,

			Out.Enums.clone(),

			Out.Consts.clone(),
		);

		match Cache::Store::Write::Fn(Session, &Record) {
			Ok(Wrote) => Out.Wrote = Wrote,

			Err(_) => Out.Error = true,
		}
	}

	Out
}

/// Reuse one file's cached enum/const pairs from its content hash without
/// reading the file text; `None` when the symbol record must be recomputed
/// from the file text.
pub fn Read_Indexed(
	Relative:&str,

	SHA:&str,

	Config:&Hosted::FactScan::Configuration::FactScanConfigurationRow,

	Session:Option<&Cache::Store::Session>,
) -> Option<super::ScanSymbols> {

	let Session = Session?;

	let Key = Cache::Key::Symbols::Fn(&Config.Version, Relative, SHA);

	let (Enums, Consts) =
		Cache::Store::Read::Fn(Session, Relative, &Key).and_then(|Record| {
			Cache::Record::Into_Symbols(
				Record,

				&Key,

				&Config.Version,

				Relative,

				SHA,
			)
		})?;

	let mut Out = super::ScanSymbols::default();

	Out.Enums = Enums;

	Out.Consts = Consts;

	Out.Cached = true;

	Some(Out)
}

use std::path::Path;

use super::super::Cache;
