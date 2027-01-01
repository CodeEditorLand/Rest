//! # Bundle::Builder::Emit::Whole::Concatenate: one map for the whole bundle
//!
//! ## Contract
//!
//! - `Fn(&[Chunk], &str) -> Option<String>`: combines the per-entry source maps
//!   into one version-3 map for the concatenated output. Each chunk carries its
//!   raw map JSON and the final generated line for each original generated
//!   line; segments from lines that `Shake` dropped are omitted.
//! - `MUST` shift every source and name index by the chunk's offset, let
//!   `oxc_sourcemap` decode the input VLQ and encode the combined VLQ, and
//!   honour a chunk's `sourceRoot` by applying it to its sources.
//! - `MUST` return `None` when no chunk had a usable map, and ignore a chunk
//!   whose map is absent, malformed or not version 3.
//!
//! ## Limits
//!
//! - Only mappings, sources, sourcesContent, names and sourceRoot are combined;
//!   other map fields (`x_google_ignoreList`, scopes, custom extensions) are
//!   not carried over.
//! - The output has no `sourceRoot`; each chunk's root is folded into its
//!   source names.
//! - Segments on generated lines dropped by `Shake` are omitted, while the
//!   surviving lines keep their original generated columns and original
//!   positions.

/// One chunk of the concatenated bundle and where its generated lines landed.
pub(super) struct Chunk {

	/// The raw map JSON `Compiler` produced for this chunk, when any.
	pub(super) Map: Option<String>,

	/// For each original generated line, the final generated line it occupies,
	/// or `None` when `Shake` dropped that line.
	pub(super) Lines: Vec<Option<usize>>,

	/// The final generated line the chunk starts on when it is not shaken.
	pub(super) Offset: usize,

	/// Whether `Shake` removed lines from this chunk.
	pub(super) Shaken: bool,
}

/// Combine the per-chunk maps into one map for `File`.
pub(super) fn Fn(Chunks: &[Chunk], File: &str) -> Option<String> {

	let mut Any = false;

	let mut Names: Vec<Cow<'static, str>> = Vec::new();

	let mut Sources: Vec<Option<Cow<'static, str>>> = Vec::new();

	let mut Contents: Vec<Option<Cow<'static, str>>> = Vec::new();

	let mut Tokens: Vec<Token> = Vec::new();

	for Chunk in Chunks {
		let Some(Raw) = Chunk.Map.as_deref() else {
			continue;
		};

		// `oxc_sourcemap` is the one VLQ codec: it rejects a malformed map,
		// an unsupported version and an invalid source/name reference.
		let Ok(Map) = SourceMap::from_json_string(Raw) else {
			continue;
		};

		let Map_Sources: Vec<Option<&str>> = Map.get_sources().collect();

		if Map_Sources.iter().any(Option::is_none) {
			continue;
		}

		let Map_Names: Vec<&str> = Map.get_names().collect();

		let Map_Contents: Vec<Option<&str>> =
			Map.get_source_contents().collect();

		let Root = Map.get_source_root().unwrap_or("");

		let Source_Offset = Sources.len() as u32;

		let Name_Offset = Names.len() as u32;

		let Token_Start = Tokens.len();

		for (Index, Source) in Map_Sources.iter().enumerate() {
			let Source = Source.unwrap_or_default();

			Sources.push(Some(Cow::Owned(
				match Root.is_empty() || Source.is_empty() {
					true => Source.to_string(),

					false => {
						match Root.ends_with('/') || Source.starts_with('/') {
							true => format!("{Root}{Source}"),

							false => format!("{Root}/{Source}"),
						}
					},
				},
			)));

			// A map without `sourcesContent` contributes `None` rows so the
			// array stays aligned with `sources` across chunks.
			Contents.push(
				Map_Contents
					.get(Index)
					.copied()
					.flatten()
					.map(|Each| Cow::Owned(Each.to_string())),
			);
		}

		Names.extend(
			Map_Names.iter().map(|Each| Cow::Owned((*Each).to_string())),
		);

		let Source_Count = Map_Sources.len() as u32;

		let Name_Count = Map_Names.len() as u32;

		let mut Valid = true;

		for Token in Map.get_tokens() {
			let Original_Line = Token.get_dst_line() as usize;

			let Final_Line = match Chunk.Lines.get(Original_Line) {
				Some(Some(Line)) => Some(*Line),

				Some(None) => None,

				None => {
					match Chunk.Shaken {
						true => None,

						false => Some(Chunk.Offset + Original_Line),
					}
				},
			};

			let Some(Final_Line) = Final_Line else {
				continue;
			};

			let Source = match Token.get_source_id() {
				Some(ID) if ID < Source_Count => Some(ID + Source_Offset),

				Some(_) => {
					Valid = false;

					break;
				},

				None => None,
			};

			let Name = match Token.get_name_id() {
				Some(ID) if ID < Name_Count => Some(ID + Name_Offset),

				Some(_) => {
					Valid = false;

					break;
				},

				None => None,
			};

			let Some(Final_Line) = u32::try_from(Final_Line).ok() else {
				Valid = false;

				break;
			};

			Tokens.push(Token::new(
				Final_Line,

				Token.get_dst_col(),

				Token.get_src_line(),

				Token.get_src_col(),

				Source,

				match Source {
					Some(_) => Name,

					None => None,
				},
			));
		}

		if !Valid {
			// Drop the unusable chunk's contributions; the other chunks still
			// combine, matching the historical skip.
			Sources.truncate(Source_Offset as usize);

			Contents.truncate(Source_Offset as usize);

			Names.truncate(Name_Offset as usize);

			Tokens.truncate(Token_Start);

			continue;
		}

		Any = true;
	}

	if !Any {
		return None;
	}

	let Combined = SourceMap::new(
		Some(Cow::Borrowed(File)),

		Names,

		None,

		Sources,

		Contents,

		Tokens.into_boxed_slice(),

		None,
	);

	Some(Combined.to_json_string())
}

use std::borrow::Cow;

use Syntactic::TypeScript::Oxc::SourceMap::{SourceMap, Token};

#[cfg(test)]
mod Tests;
