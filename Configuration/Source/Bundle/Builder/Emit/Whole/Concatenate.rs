//! # Bundle::Builder::Emit::Whole::Concatenate: one map for the whole bundle
//!
//! ## Contract
//!
//! - `Fn(&[Chunk], &str) -> Option<String>`: combines the per-entry source maps
//!   into one version-3 map for the concatenated output. Each chunk carries its
//!   raw map JSON and the final generated line for each original generated
//!   line; segments from lines that `Shake` dropped are omitted.
//! - `MUST` shift every source and name index by the chunk's offset, rewrite
//!   the delta-encoded VLQ fields, and honour a chunk's `sourceRoot` by
//!   applying it to its sources.
//! - `MUST` return `None` when no chunk had a usable map, and ignore a chunk
//!   whose map is absent, malformed or not version 3.
//!
//! ## Limits
//!
//! - Only mappings, sources, sourcesContent, names and sourceRoot are combined;
//!   other map fields (`x_google_ignoreList`, custom extensions) are not
//!   carried over.
//! - The output has no `sourceRoot`; each chunk's root is folded into its
//!   source names.
//! - Segments on generated lines dropped by `Shake` are omitted, while the
//!   surviving lines keep their original generated columns and original
//!   positions.

/// One chunk of the concatenated bundle and where its generated lines landed.
pub(super) struct Chunk {
	/// The raw map JSON `Compiler` produced for this chunk, when any.
	pub(super) Map:Option<String>,

	/// For each original generated line, the final generated line it occupies,
	/// or `None` when `Shake` dropped that line.
	pub(super) Lines:Vec<Option<usize>>,

	/// The final generated line the chunk starts on when it is not shaken.
	pub(super) Offset:usize,

	/// Whether `Shake` removed lines from this chunk.
	pub(super) Shaken:bool,
}

/// One decoded mapping segment in combined coordinates.
struct Segment {
	Column:i64,

	Source:i64,

	Original_Line:i64,

	Original_Column:i64,

	Name:Option<i64>,
}

/// Combine the per-chunk maps into one map for `File`.
pub(super) fn Fn(Chunks:&[Chunk], File:&str) -> Option<String> {
	let mut Sources:Vec<String> = Vec::new();

	let mut Contents:Vec<serde_json::Value> = Vec::new();

	let mut Names:Vec<String> = Vec::new();

	let mut Has_Content = false;

	let mut Any = false;

	let mut Lines:std::collections::BTreeMap<usize, Vec<Segment>> =
		std::collections::BTreeMap::new();

	for Chunk in Chunks {
		let Some(Raw) = Chunk.Map.as_deref() else {
			continue;
		};

		let Ok(Value) = serde_json::from_str::<serde_json::Value>(Raw) else {
			continue;
		};

		let Version = Value.get("version").and_then(|Each| Each.as_u64());

		if Version != Some(3) {
			continue;
		}

		let Some(Source_List) =
			Value.get("sources").and_then(|Each| Each.as_array())
		else {
			continue;
		};

		let Some(Mappings) =
			Value.get("mappings").and_then(|Each| Each.as_str())
		else {
			continue;
		};

		let Some(Map_Sources) = Source_List
			.iter()
			.map(|Each| Each.as_str().map(str::to_string))
			.collect::<Option<Vec<_>>>()
		else {
			continue;
		};

		let Map_Names =
			match Value.get("names").and_then(|Each| Each.as_array()) {
				Some(List) => {
					let Some(Names) = List
						.iter()
						.map(|Each| Each.as_str().map(str::to_string))
						.collect::<Option<Vec<_>>>()
					else {
						continue;
					};

					Names
				},

				None => Vec::new(),
			};

		let Map_Contents = Value
			.get("sourcesContent")
			.and_then(|Each| Each.as_array())
			.cloned();

		let Root = Value
			.get("sourceRoot")
			.and_then(|Each| Each.as_str())
			.unwrap_or("");

		let mut Local:Vec<(usize, Segment)> = Vec::new();

		let mut Source_Index:i64 = 0;

		let mut Original_Line:i64 = 0;

		let mut Original_Column:i64 = 0;

		let mut Name_Index:i64 = 0;

		let mut Valid = true;

		for (Line_Index, Line_Text) in Mappings.split(';').enumerate() {
			let mut Generated_Column:i64 = 0;

			let Final_Line = match Chunk.Lines.get(Line_Index) {
				Some(Some(Line)) => Some(*Line),

				Some(None) => None,

				None => {
					match Chunk.Shaken {
						true => None,

						false => Some(Chunk.Offset + Line_Index),
					}
				},
			};

			if Line_Text.is_empty() {
				continue;
			}

			for Text in Line_Text.split(',') {
				if Text.is_empty() {
					continue;
				}

				let Some(Fields) = Decode(Text) else {
					Valid = false;

					break;
				};

				if Fields.is_empty() {
					continue;
				}

				Generated_Column += Fields[0];

				let Mapped = if Fields.len() >= 4 {
					Source_Index += Fields[1];

					Original_Line += Fields[2];

					Original_Column += Fields[3];

					let Name = match Fields.len() >= 5 {
						true => {
							Name_Index += Fields[4];

							Some(Name_Index)
						},

						false => None,
					};

					Some((Source_Index, Original_Line, Original_Column, Name))
				} else {
					None
				};

				let Some(Final_Line) = Final_Line else {
					continue;
				};

				match Mapped {
					Some((Source, Orig_Line, Orig_Column, Name)) => {
						if Source < 0
							|| Source as usize >= Map_Sources.len()
							|| Orig_Line < 0
							|| Orig_Column < 0
						{
							continue;
						}

						let Name = match Name {
							Some(Name)
								if Name >= 0
									&& (Name as usize) < Map_Names.len() =>
							{
								Some(Name)
							},

							_ => None,
						};

						Local.push((
							Final_Line,
							Segment {
								Column:Generated_Column,

								Source,

								Original_Line:Orig_Line,

								Original_Column:Orig_Column,

								Name,
							},
						));
					},

					None => {
						if Generated_Column < 0 {
							continue;
						}

						Local.push((
							Final_Line,
							Segment {
								Column:Generated_Column,

								Source:-1,

								Original_Line:0,

								Original_Column:0,

								Name:None,
							},
						));
					},
				}
			}

			if !Valid {
				break;
			}
		}

		if !Valid {
			continue;
		}

		Any = true;

		if Map_Contents.is_some() {
			Has_Content = true;
		}

		let Source_Offset = Sources.len() as i64;

		let Name_Offset = Names.len() as i64;

		for (Index, Source) in Map_Sources.iter().enumerate() {
			let Source = match Root.is_empty() || Source.is_empty() {
				true => Source.clone(),

				false => {
					match Root.ends_with('/') || Source.starts_with('/') {
						true => format!("{Root}{Source}"),

						false => format!("{Root}/{Source}"),
					}
				},
			};

			Sources.push(Source);

			// A map without `sourcesContent` contributes `null` rows so the
			// array stays aligned with `sources` across chunks.
			Contents.push(
				Map_Contents
					.as_ref()
					.and_then(|Each| Each.get(Index))
					.cloned()
					.unwrap_or(serde_json::Value::Null),
			);
		}

		Names.extend(Map_Names);

		for (Final_Line, mut Row) in Local {
			if Row.Source >= 0 {
				Row.Source += Source_Offset;

				if Row.Source as usize >= Sources.len() {
					continue;
				}

				if let Some(Name) = Row.Name {
					let Shifted = Name + Name_Offset;

					Row.Name = match Shifted >= 0
						&& (Shifted as usize) < Names.len()
					{
						true => Some(Shifted),

						false => None,
					};
				}
			}

			Lines.entry(Final_Line).or_default().push(Row);
		}
	}

	if !Any {
		return None;
	}

	let Max_Line = Lines.keys().next_back().copied().unwrap_or(0);

	let mut Mappings = String::new();

	let mut Previous_Source:i64 = 0;

	let mut Previous_Original_Line:i64 = 0;

	let mut Previous_Original_Column:i64 = 0;

	let mut Previous_Name:i64 = 0;

	for Line in 0..=Max_Line {
		if Line > 0 {
			Mappings.push(';');
		}

		let Some(Rows) = Lines.get_mut(&Line) else {
			continue;
		};

		Rows.sort_by_key(|Each| Each.Column);

		let mut Previous_Column:i64 = 0;

		for (Index, Row) in Rows.iter().enumerate() {
			if Index > 0 {
				Mappings.push(',');
			}

			Encode(Row.Column - Previous_Column, &mut Mappings);

			Previous_Column = Row.Column;

			if Row.Source < 0 {
				continue;
			}

			Encode(Row.Source - Previous_Source, &mut Mappings);

			Previous_Source = Row.Source;

			Encode(Row.Original_Line - Previous_Original_Line, &mut Mappings);

			Previous_Original_Line = Row.Original_Line;

			Encode(
				Row.Original_Column - Previous_Original_Column,
				&mut Mappings,
			);

			Previous_Original_Column = Row.Original_Column;

			if let Some(Name) = Row.Name {
				Encode(Name - Previous_Name, &mut Mappings);

				Previous_Name = Name;
			}
		}
	}

	let mut Object = serde_json::Map::new();

	Object.insert("version".to_string(), serde_json::Value::from(3));

	Object.insert(
		"file".to_string(),
		serde_json::Value::String(File.to_string()),
	);

	Object.insert(
		"sources".to_string(),
		serde_json::Value::Array(
			Sources.into_iter().map(serde_json::Value::String).collect(),
		),
	);

	if Has_Content {
		Object.insert(
			"sourcesContent".to_string(),
			serde_json::Value::Array(Contents),
		);
	}

	Object.insert(
		"names".to_string(),
		serde_json::Value::Array(
			Names.into_iter().map(serde_json::Value::String).collect(),
		),
	);

	Object.insert("mappings".to_string(), serde_json::Value::String(Mappings));

	serde_json::to_string(&serde_json::Value::Object(Object)).ok()
}

/// The base64 VLQ alphabet source maps use.
const Alphabet:&[u8; 64] =
	b"ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmnopqrstuvwxyz0123456789+/";

/// Decode one base64 VLQ segment into its signed fields.
fn Decode(Text:&str) -> Option<Vec<i64>> {
	let Bytes = Text.as_bytes();

	let mut Out = Vec::new();

	let mut Index = 0usize;

	while Index < Bytes.len() {
		let mut Value:i64 = 0;

		let mut Shift = 0u32;

		loop {
			let Byte = *Bytes.get(Index)?;

			Index += 1;

			let Digit = Alphabet.iter().position(|Each| *Each == Byte)? as i64;

			let Continuation = Digit & 32 != 0;

			Value += (Digit & 31) << Shift;

			if !Continuation {
				break;
			}

			Shift += 5;

			if Shift > 60 {
				return None;
			}
		}

		let Negative = Value & 1 != 0;

		let Magnitude = Value >> 1;

		Out.push(match Negative {
			true => -Magnitude,

			false => Magnitude,
		});
	}

	Some(Out)
}

/// Encode one signed field as base64 VLQ.
fn Encode(Value:i64, Out:&mut String) {
	let mut Value = match Value < 0 {
		true => ((-Value) << 1) | 1,

		false => Value << 1,
	};

	loop {
		let mut Digit = (Value & 31) as usize;

		Value >>= 5;

		if Value > 0 {
			Digit |= 32;
		}

		Out.push(Alphabet[Digit] as char);

		if Value == 0 {
			break;
		}
	}
}

#[cfg(test)]
mod Tests;
