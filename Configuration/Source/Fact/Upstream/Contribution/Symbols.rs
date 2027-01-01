//! # Fact::Upstream::Contribution::Symbols: imported constant and settings-key resolution
//!
//! ## Contract
//!
//! - `Build(Files, Known) -> Index`: parses each TypeScript source module into
//!   its local string constants, string enums, namespaces, object-literal
//!   string maps, import bindings and export bindings.
//! - `Resolve_Expression(Index, Module, Expr) -> Option<String>`: resolves one
//!   computed property-key expression through local declarations, relative
//!   imports, re-exports, `export *`, aliases and member access.
//! - `Resolve_Object_Entries(Index, Module, Expr) ->
//!   Option<Vec<Resolved_Entry>>`: resolves an object literal declaration
//!   (local or imported) into its property entries, including computed keys and
//!   spreads.
//! - `Extract_Properties(Index, Module, Text, Open) -> Vec<Resolved_Entry>`:
//!   resolves the top-level property entries of a `properties: { ... }` object
//!   literal, inlining spread objects from the same or imported modules.
//! - Refuses malformed or unterminated text with empty/None results; an
//!   unresolved computed key is a hole, never guessed.
//!
//! ## Limits
//!
//! - Not a full TypeScript parser: template interpolation, bracket indexing,
//!   class static members and arbitrary runtime expressions are not evaluated.
//! - Relative imports only; package imports and path aliases are unresolved.

use bbtree::unsync::{BBTreeMap, BBTreeSet};

use super::Text as TextScan;

/// One resolved configuration property entry.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Resolved_Entry {
	pub Key: String,

	pub Type: String,

	pub Symbol: String,

	pub Index: usize,
}

#[derive(Clone, Debug, Default)]
struct Module {
	Values: BBTreeMap<String, String>,

	Containers: BBTreeMap<String, BBTreeMap<String, String>>,

	Aliases: BBTreeMap<String, String>,

	Imports: BBTreeMap<String, Import_Binding>,

	Exported_Local: BBTreeMap<String, String>,

	ReExports: BBTreeMap<String, (String, String)>,

	Star: Vec<String>,

	Objects: BBTreeMap<String, Vec<Object_Entry>>,
}

#[derive(Clone, Debug)]
struct Import_Binding {
	Target: String,

	Imported: Option<String>,

	Namespace: bool,
}

#[derive(Clone, Debug)]
enum Object_Key {
	Literal(String),

	Computed(String),

	Spread(String),
}

#[derive(Clone, Debug)]
struct Object_Entry {
	Key: Object_Key,

	Value_String: Option<String>,

	Type: String,

	Index: usize,
}

/// The symbol index over every candidate source module.
#[derive(Clone, Debug, Default)]
pub struct Index {
	Modules: BBTreeMap<String, Module>,
}

fn Re(Pattern: &str) -> Option<std::sync::Arc<regex::Regex>> {
	Hosted::Regex::Cache::Fn(Pattern).ok()
}

/// Replace comments with spaces while preserving byte offsets and newlines.
pub fn Strip_Comments(Text: &str) -> String {
	let Bytes = Text.as_bytes();

	let mut Out = Bytes.to_vec();

	let mut At = 0usize;

	while At < Bytes.len() {
		let Byte = Bytes[At];

		if Byte == b'/' && Bytes.get(At + 1) == Some(&b'/') {
			let mut End = At + 2;

			while End < Bytes.len() && Bytes[End] != b'\n' {
				Out[End] = b' ';

				End += 1;
			}

			At = End;

			continue;
		}

		if Byte == b'/' && Bytes.get(At + 1) == Some(&b'*') {
			let mut End = At + 2;

			Out[At] = b' ';

			Out[At + 1] = b' ';

			while End < Bytes.len() {
				if Bytes[End] == b'*' && Bytes.get(End + 1) == Some(&b'/') {
					Out[End] = b' ';

					Out[End + 1] = b' ';

					End += 2;

					break;
				}

				if Bytes[End] != b'\n' {
					Out[End] = b' ';
				}

				End += 1;
			}

			At = End;

			continue;
		}

		if Byte == b'\'' || Byte == b'"' || Byte == b'`' {
			At = TextScan::Skip(Text, At).unwrap_or(Bytes.len());

			continue;
		}

		At += 1;
	}

	String::from_utf8(Out).unwrap_or_default()
}

fn Read_Ident(Text: &str, At: usize) -> Option<(String, usize)> {
	let Bytes = Text.as_bytes();

	let First = *Bytes.get(At)?;

	if !(First.is_ascii_alphabetic() || First == b'_' || First == b'$') {
		return None;
	}

	let mut End = At + 1;

	while End < Bytes.len() {
		let Byte = Bytes[End];

		if Byte.is_ascii_alphanumeric() || Byte == b'_' || Byte == b'$' {
			End += 1;
		} else {
			break;
		}
	}

	Some((Text[At..End].to_string(), End))
}

fn Skip_Trivia(Text: &str, At: usize) -> usize {
	let Bytes = Text.as_bytes();

	let mut Index = At;

	while Index < Bytes.len()
		&& (Bytes[Index].is_ascii_whitespace() || Bytes[Index] == b',')
	{
		Index += 1;
	}

	Index
}

fn Matching_Bracket(Text: &str, Open: usize) -> Option<usize> {
	let Bytes = Text.as_bytes();

	let mut Depth = 0isize;

	let mut At = Open;

	while At < Bytes.len() {
		if let Some(Next) = TextScan::Skip(Text, At) {
			At = Next;

			continue;
		}

		match Bytes[At] {
			b'[' => Depth += 1,

			b']' => {
				Depth -= 1;

				if Depth == 0 {
					return Some(At);
				}
			},

			_ => {},
		}

		At += 1;
	}

	None
}

fn Value_End(Text: &str, At: usize, Close: usize) -> usize {
	let Bytes = Text.as_bytes();

	let mut Depth = 0isize;

	let mut Index = At;

	while Index < Close {
		if let Some(Next) = TextScan::Skip(Text, Index) {
			Index = Next;

			continue;
		}

		match Bytes[Index] {
			b'{' | b'[' | b'(' => Depth += 1,

			b'}' | b']' | b')' => {
				if Depth > 0 {
					Depth -= 1;
				}
			},

			b',' if Depth == 0 => return Index,

			_ => {},
		}

		Index += 1;
	}

	Close
}

fn Value_Type(Raw: &str) -> String {
	if !Raw.starts_with('{') {
		return String::new();
	}

	let Pattern = Re(r#"type\s*:\s*(?:\[\s*)?['"]([^'"]+)['"]"#);

	let Some(Pattern) = Pattern else {
		return String::new();
	};

	Pattern
		.captures(Raw)
		.and_then(|Captures| Captures.get(1))
		.map(|Each| Each.as_str().to_string())
		.unwrap_or_default()
}

fn Parse_Object(Text: &str, Open: usize) -> Vec<Object_Entry> {
	let Some(Close) = TextScan::Matching(Text, Open) else {
		return Vec::new();
	};

	let Bytes = Text.as_bytes();

	let mut Out: Vec<Object_Entry> = Vec::new();

	let mut At = Open + 1;

	while At < Close {
		At = Skip_Trivia(Text, At);

		if At >= Close {
			break;
		}

		if Bytes[At..].starts_with(b"...") {
			let Start = At;

			let Expr_Start = Skip_Trivia(Text, At + 3);

			let End = Value_End(Text, Expr_Start, Close);

			let Expr = Text[Expr_Start..End].trim().to_string();

			if !Expr.is_empty() {
				Out.push(Object_Entry {
					Key: Object_Key::Spread(Expr),

					Value_String: None,

					Type: String::new(),

					Index: Start,
				});
			}

			At = End + 1;

			continue;
		}

		let (Key, Key_End, Key_Start) = match Bytes[At] {
			b'\'' | b'"' => {
				let Some((Key, End)) = TextScan::String_At(Text, At) else {
					break;
				};

				(Object_Key::Literal(Key), End, At)
			},

			b'[' => {
				let Some(End) = Matching_Bracket(Text, At) else {
					break;
				};

				let Expr = Text[At + 1..End].trim().to_string();

				(Object_Key::Computed(Expr), End + 1, At)
			},

			_ => {
				let Some((Name, End)) = Read_Ident(Text, At) else {
					At = Value_End(Text, At, Close) + 1;

					continue;
				};

				(Object_Key::Literal(Name), End, At)
			},
		};

		let After_Key = Skip_Trivia(Text, Key_End);

		if Bytes.get(After_Key) != Some(&b':') {
			At = Value_End(Text, Key_End, Close) + 1;

			continue;
		}

		let Value_Start = Skip_Trivia(Text, After_Key + 1);

		let End = Value_End(Text, Value_Start, Close);

		let Raw = Text[Value_Start..End].trim();

		let Value_String = if Raw.starts_with('\'') || Raw.starts_with('"') {
			TextScan::String_At(Raw, 0).map(|(Value, _)| Value)
		} else {
			None
		};

		Out.push(Object_Entry {
			Key,

			Value_String,

			Type: Value_Type(Raw),

			Index: Key_Start,
		});

		At = End + 1;
	}

	Out
}

fn Parse_Named_List(List: &str) -> Vec<(String, String)> {
	let mut Out: Vec<(String, String)> = Vec::new();

	for Part in List.split(',') {
		let Trimmed = Part.trim();

		if Trimmed.is_empty() || Trimmed.starts_with("type ") {
			continue;
		}

		let Clean = Trimmed.trim_start_matches("type ").trim();

		let Mut = Clean.split(" as ");

		let Mut_Items: Vec<&str> = Mut.collect();

		match Mut_Items.as_slice() {
			[One] => {
				if let Some((Name, _)) = Read_Ident(One.trim(), 0) {
					Out.push((Name.clone(), Name));
				}
			},

			[Imported, Local] => {
				if let (Some((From, _)), Some((To, _))) = (
					Read_Ident(Imported.trim(), 0),
					Read_Ident(Local.trim(), 0),
				) {
					Out.push((From, To));
				}
			},

			_ => {},
		}
	}

	Out
}

fn Parse_Module(
	Relative: &str,

	Text: &str,

	Known: &BBTreeMap<String, usize>,
) -> Module {
	let Stripped = Strip_Comments(Text);

	let mut Module = Module::default();

	if let Some(Import) = Re(
		r#"(?ms)^[ \t]*import\s+(?!['"])(?:type\s+)?([^;]+?)\s+from\s+['"]([^'"]+)['"]"#,
	) {
		for Captures in Import.captures_iter(&Stripped) {
			let Some(Clause) = Captures.get(1) else {
				continue;
			};

			let Some(Spec) = Captures.get(2) else {
				continue;
			};

			let Some(Target) =
				super::Source::Resolve(Relative, Spec.as_str(), Known)
			else {
				continue;
			};

			let Clause_Text = Clause.as_str();

			let Mut_Brace = Clause_Text.find('{');

			let Prefix = match Mut_Brace {
				Some(Open) => &Clause_Text[..Open],

				None => Clause_Text,
			};

			if let Some(Open) = Mut_Brace {
				if let Some(Close) = Clause_Text[Open..].find('}') {
					let Named = &Clause_Text[Open + 1..Open + Close];

					for (Imported, Local) in Parse_Named_List(Named) {
						Module.Imports.insert(
							Local,
							Import_Binding {
								Target: Target.clone(),

								Imported: Some(Imported),

								Namespace: false,
							},
						);
					}
				}
			}

			for Part in Prefix.split(',') {
				let Trimmed = Part.trim();

				if Trimmed.is_empty() || Trimmed.starts_with("type ") {
					continue;
				}

				if let Some(Rest) = Trimmed.strip_prefix("* as ") {
					if let Some((Name, _)) = Read_Ident(Rest.trim(), 0) {
						Module.Imports.insert(
							Name,
							Import_Binding {
								Target: Target.clone(),

								Imported: None,

								Namespace: true,
							},
						);
					}
				} else if let Some((Name, _)) = Read_Ident(Trimmed, 0) {
					Module.Imports.insert(
						Name,
						Import_Binding {
							Target: Target.clone(),

							Imported: Some(String::from("default")),

							Namespace: false,
						},
					);
				}
			}
		}
	}

	if let Some(ReExport) =
		Re(r#"(?ms)^[ \t]*export\s*\{([^}]*)\}\s*from\s*['"]([^'"]+)['"]"#)
	{
		for Captures in ReExport.captures_iter(&Stripped) {
			let (Some(Names), Some(Spec)) = (Captures.get(1), Captures.get(2))
			else {
				continue;
			};

			let Some(Target) =
				super::Source::Resolve(Relative, Spec.as_str(), Known)
			else {
				continue;
			};

			for (Imported, Exported) in Parse_Named_List(Names.as_str()) {
				Module.ReExports.insert(Exported, (Target.clone(), Imported));
			}
		}
	}

	if let Some(Star) =
		Re(r#"(?ms)^[ \t]*export\s*\*\s*from\s*['"]([^'"]+)['"]"#)
	{
		for Captures in Star.captures_iter(&Stripped) {
			if let Some(Spec) = Captures.get(1) {
				if let Some(Target) =
					super::Source::Resolve(Relative, Spec.as_str(), Known)
				{
					if !Module.Star.contains(&Target) {
						Module.Star.push(Target);
					}
				}
			}
		}
	}

	if let Some(Local_Export) =
		Re(r#"(?m)^[ \t]*export\s*\{([^}]*)\}\s*;?[ \t]*$"#)
	{
		for Captures in Local_Export.captures_iter(&Stripped) {
			if let Some(Names) = Captures.get(1) {
				for (Local, Exported) in Parse_Named_List(Names.as_str()) {
					Module.Exported_Local.insert(Exported, Local);
				}
			}
		}
	}

	if let Some(Const) = Re(
		r#"(?m)^(export\s+)?(?:declare\s+)?const\s+([A-Za-z_$][A-Za-z0-9_$]*)\s*(?::\s*[^=\n]+)?=\s*(?:'([^'\n]*)'|"([^"\n]*)"|([A-Za-z_$][A-Za-z0-9_$.]*)\s*(?:;|$))"#,
	) {
		for Captures in Const.captures_iter(&Stripped) {
			let Name = Captures
				.get(2)
				.map(|Each| Each.as_str().to_string())
				.unwrap_or_default();

			if Name.is_empty() {
				continue;
			}

			let Exported = Captures.get(1).is_some();

			if let Some(Value) = Captures
				.get(3)
				.or_else(|| Captures.get(4))
				.map(|Each| Each.as_str().to_string())
			{
				Module.Values.insert(Name.clone(), Value);
			} else if let Some(Alias) = Captures.get(5) {
				Module.Aliases.insert(Name.clone(), Alias.as_str().to_string());
			}

			if Exported {
				Module.Exported_Local.insert(Name.clone(), Name);
			}
		}
	}

	if let Some(Enum) = Re(
		r#"(?m)^(export\s+)?(?:declare\s+)?(?:const\s+)?enum\s+([A-Za-z_$][A-Za-z0-9_$]*)\s*\{"#,
	) {
		for Captures in Enum.captures_iter(&Stripped) {
			let Some(Name) = Captures.get(2) else {
				continue;
			};

			let Name = Name.as_str().to_string();

			let Open = Captures.get(0).map(|Each| Each.end()).unwrap_or(0) - 1;

			let Some(Close) = TextScan::Matching(&Stripped, Open) else {
				continue;
			};

			let Body = &Stripped[Open + 1..Close];

			let Member = Re(
				r#"([A-Za-z_$][A-Za-z0-9_$]*)\s*=\s*(?:'([^'\n]*)'|"([^"\n]*)")"#,
			);

			if let Some(Member) = Member {
				for Part in Member.captures_iter(Body) {
					let Some(Key) = Part.get(1) else {
						continue;
					};

					let Some(Value) = Part
						.get(2)
						.or_else(|| Part.get(3))
						.map(|Each| Each.as_str().to_string())
					else {
						continue;
					};

					Module.Values.insert(
						format!("{Name}.{}", Key.as_str()),
						Value.clone(),
					);

					Module
						.Containers
						.entry(Name.clone())
						.or_default()
						.insert(Key.as_str().to_string(), Value);
				}
			}

			if Captures.get(1).is_some() {
				Module.Exported_Local.insert(Name.clone(), Name);
			}
		}
	}

	if let Some(Namespace) =
		Re(r#"(?m)^(export\s+)?namespace\s+([A-Za-z_$][A-Za-z0-9_$]*)\s*\{"#)
	{
		for Captures in Namespace.captures_iter(&Stripped) {
			let Some(Name) = Captures.get(2) else {
				continue;
			};

			let Name = Name.as_str().to_string();

			let Open = Captures.get(0).map(|Each| Each.end()).unwrap_or(0) - 1;

			let Some(Close) = TextScan::Matching(&Stripped, Open) else {
				continue;
			};

			let Body = &Stripped[Open + 1..Close];

			if let Some(Inner) = Re(
				r#"(?m)^[ \t]*(?:export\s+)?const\s+([A-Za-z_$][A-Za-z0-9_$]*)\s*(?::\s*[^=\n]+)?=\s*(?:'([^'\n]*)'|"([^"\n]*)")"#,
			) {
				for Part in Inner.captures_iter(Body) {
					let Some(Key) = Part.get(1) else {
						continue;
					};

					let Some(Value) = Part
						.get(2)
						.or_else(|| Part.get(3))
						.map(|Each| Each.as_str().to_string())
					else {
						continue;
					};

					Module.Values.insert(
						format!("{Name}.{}", Key.as_str()),
						Value.clone(),
					);

					Module
						.Containers
						.entry(Name.clone())
						.or_default()
						.insert(Key.as_str().to_string(), Value);
				}
			}

			if Captures.get(1).is_some() {
				Module.Exported_Local.insert(Name.clone(), Name);
			}
		}
	}

	if let Some(Object) = Re(
		r#"(?m)^(export\s+)?const\s+([A-Za-z_$][A-Za-z0-9_$]*)\s*(?::\s*[^=\n]+)?=\s*\{"#,
	) {
		for Captures in Object.captures_iter(&Stripped) {
			let Some(Name) = Captures.get(2) else {
				continue;
			};

			let Name = Name.as_str().to_string();

			let Open = Captures.get(0).map(|Each| Each.end()).unwrap_or(0) - 1;

			let Entries = Parse_Object(&Stripped, Open);

			Module.Objects.insert(Name.clone(), Entries);

			if let Some(Parsed) = Module.Objects.get(&Name).cloned() {
				for Entry in Parsed {
					if let (Object_Key::Literal(Key), Some(Value)) =
						(&Entry.Key, &Entry.Value_String)
					{
						Module
							.Values
							.insert(format!("{Name}.{Key}"), Value.clone());

						Module
							.Containers
							.entry(Name.clone())
							.or_default()
							.insert(Key.clone(), Value.clone());
					}
				}
			}

			if Captures.get(1).is_some() {
				Module.Exported_Local.insert(Name.clone(), Name);
			}
		}
	}

	Module
}

/// Build the symbol index over all candidate source files.
pub fn Build(
	Files: &[(String, String)],

	Known: &BBTreeMap<String, usize>,
) -> Index {
	let Modules: Vec<(String, Module)> =
		super::Parallel_Map(Files, |(Relative, Text)| {
			(Relative.clone(), Parse_Module(Relative, Text, Known))
		});

	let mut Out: Index = Index::default();

	for (Relative, Module) in Modules {
		Out.Modules.insert(Relative, Module);
	}

	Out
}

fn Path_Segments(Expr: &str) -> Option<(String, Vec<String>)> {
	let Text = Expr.trim();

	let (Base, mut At) = Read_Ident(Text, 0)?;

	let mut Segments: Vec<String> = Vec::new();

	let Bytes = Text.as_bytes();

	loop {
		while At < Bytes.len() && Bytes[At].is_ascii_whitespace() {
			At += 1;
		}

		if At >= Bytes.len() {
			break;
		}

		match Bytes[At] {
			b'.' => {
				let (Member, End) = Read_Ident(Text, At + 1)?;

				Segments.push(Member);

				At = End;
			},

			b'!' | b'?' => {
				At += 1;
			},

			_ => {
				if Text[At..].starts_with("as ") {
					break;
				}

				return None;
			},
		}
	}

	Some((Base, Segments))
}

fn Resolve_Local(
	Module: &Module,

	Base: &str,

	Segments: &[String],
) -> Option<String> {
	if Segments.is_empty() {
		return Module.Values.get(Base).cloned();
	}

	let mut Path = Base.to_string();

	for (Index, Segment) in Segments.iter().enumerate() {
		let Map = Module.Containers.get(&Path)?;

		let Value = Map.get(Segment)?;

		if Index + 1 == Segments.len() {
			return Some(Value.clone());
		}

		Path = format!("{Path}.{Segment}");
	}

	None
}

fn Resolve_Local_Binding(
	Index: &Index,

	Module_Key: &str,

	Module: &Module,

	Local: &str,

	Segments: &[String],

	Visited: &mut BBTreeSet<String>,
) -> Option<String> {
	if let Some(Value) = Resolve_Local(Module, Local, Segments) {
		return Some(Value);
	}

	if let Some(Alias) = Module.Aliases.get(Local) {
		if Segments.is_empty() {
			let Guard = format!("{Module_Key}#alias:{Local}");

			if !Visited.insert(Guard.clone()) {
				return None;
			}

			let Out =
				Resolve_Expression_Visited(Index, Module_Key, Alias, Visited);

			Visited.remove(&Guard);

			return Out;
		}
	}

	if Module.Imports.contains_key(Local) {
		let Binding = Module.Imports.get(Local)?.clone();

		if Binding.Namespace {
			let (First, Rest) = Segments.split_first()?;

			return Resolve_Export_Visited(
				Index,
				&Binding.Target,
				First,
				Rest,
				Visited,
			);
		}

		return Resolve_Export_Visited(
			Index,
			&Binding.Target,
			Binding.Imported.as_deref().unwrap_or("default"),
			Segments,
			Visited,
		);
	}

	None
}

fn Resolve_Export_Visited(
	Index: &Index,

	Module_Key: &str,

	Name: &str,

	Segments: &[String],

	Visited: &mut BBTreeSet<String>,
) -> Option<String> {
	let Guard = format!("{Module_Key}#export:{Name}");

	if !Visited.insert(Guard.clone()) {
		return None;
	}

	let Out = (|| {
		let Module = Index.Modules.get(Module_Key)?;

		if let Some(Local) = Module.Exported_Local.get(Name) {
			if let Some(Value) = Resolve_Local_Binding(
				Index, Module_Key, Module, Local, Segments, Visited,
			) {
				return Some(Value);
			}
		}

		if let Some((Target, Imported)) = Module.ReExports.get(Name) {
			if let Some(Value) = Resolve_Export_Visited(
				Index, Target, Imported, Segments, Visited,
			) {
				return Some(Value);
			}
		}

		for Target in &Module.Star {
			if let Some(Value) =
				Resolve_Export_Visited(Index, Target, Name, Segments, Visited)
			{
				return Some(Value);
			}
		}

		None
	})();

	Visited.remove(&Guard);

	Out
}

fn Resolve_Expression_Visited(
	Index: &Index,

	Module_Key: &str,

	Expr: &str,

	Visited: &mut BBTreeSet<String>,
) -> Option<String> {
	let Expr = Expr.trim();

	if Expr.starts_with('\'') || Expr.starts_with('"') {
		return TextScan::String_At(Expr, 0).map(|(Value, _)| Value);
	}

	let (Base, Segments) = Path_Segments(Expr)?;

	let Module = Index.Modules.get(Module_Key)?;

	if let Some(Alias) = Module.Aliases.get(&Base) {
		if Segments.is_empty() {
			let Guard = format!("{Module_Key}#alias:{Base}");

			if !Visited.insert(Guard.clone()) {
				return None;
			}

			let Out =
				Resolve_Expression_Visited(Index, Module_Key, Alias, Visited);

			Visited.remove(&Guard);

			return Out;
		}
	}

	Resolve_Local_Binding(Index, Module_Key, Module, &Base, &Segments, Visited)
}

/// Resolve one computed property-key expression in `Module`.
pub fn Resolve_Expression(
	Index: &Index,

	Module: &str,

	Expr: &str,
) -> Option<String> {
	Resolve_Expression_Visited(Index, Module, Expr, &mut BBTreeSet::new())
}

fn Resolve_Object_Target(
	Index: &Index,

	Module_Key: &str,

	Expr: &str,

	Visited: &mut BBTreeSet<String>,
) -> Option<(String, String)> {
	let Expr = Expr.trim();

	if Expr.starts_with('\'') || Expr.starts_with('"') {
		return None;
	}

	let (Base, Segments) = Path_Segments(Expr)?;

	let Module = Index.Modules.get(Module_Key)?;

	if Segments.is_empty() && Module.Objects.contains_key(&Base) {
		return Some((Module_Key.to_string(), Base));
	}

	if Segments.is_empty() {
		if let Some(Local) = Module.Exported_Local.get(&Base) {
			if Module.Objects.contains_key(Local) {
				return Some((Module_Key.to_string(), Local.clone()));
			}
		}
	}

	if let Some(Binding) = Module.Imports.get(&Base) {
		if Binding.Namespace {
			let (First, Rest) = Segments.split_first()?;

			if !Rest.is_empty() {
				return None;
			}

			return Resolve_Exported_Object(
				Index,
				&Binding.Target,
				First,
				Visited,
			);
		}

		if !Segments.is_empty() {
			return None;
		}

		return Resolve_Exported_Object(
			Index,
			&Binding.Target,
			Binding.Imported.as_deref().unwrap_or("default"),
			Visited,
		);
	}

	None
}

fn Resolve_Exported_Object(
	Index: &Index,

	Module_Key: &str,

	Name: &str,

	Visited: &mut BBTreeSet<String>,
) -> Option<(String, String)> {
	let Guard = format!("{Module_Key}#object:{Name}");

	if !Visited.insert(Guard.clone()) {
		return None;
	}

	let Out = (|| {
		let Module = Index.Modules.get(Module_Key)?;

		if let Some(Local) = Module.Exported_Local.get(Name) {
			if Module.Objects.contains_key(Local) {
				return Some((Module_Key.to_string(), Local.clone()));
			}

			if Module.Imports.contains_key(Local) {
				let Binding = Module.Imports.get(Local)?.clone();

				if Binding.Namespace {
					return None;
				}

				return Resolve_Exported_Object(
					Index,
					&Binding.Target,
					Binding.Imported.as_deref().unwrap_or("default"),
					Visited,
				);
			}
		}

		if let Some((Target, Imported)) = Module.ReExports.get(Name) {
			if let Some(Found) =
				Resolve_Exported_Object(Index, Target, Imported, Visited)
			{
				return Some(Found);
			}
		}

		for Target in &Module.Star {
			if let Some(Found) =
				Resolve_Exported_Object(Index, Target, Name, Visited)
			{
				return Some(Found);
			}
		}

		None
	})();

	Visited.remove(&Guard);

	Out
}

fn Resolve_Object_Entries_At(
	Index: &Index,

	Module_Key: &str,

	Entries: &[Object_Entry],

	Visited: &mut BBTreeSet<String>,
) -> Vec<Resolved_Entry> {
	let mut Out: Vec<Resolved_Entry> = Vec::new();

	for Entry in Entries {
		match &Entry.Key {
			Object_Key::Literal(Key) => {
				Out.push(Resolved_Entry {
					Key: Key.clone(),

					Type: Entry.Type.clone(),

					Symbol: String::new(),

					Index: Entry.Index,
				});
			},

			Object_Key::Computed(Expr) => {
				if let Some(Key) =
					Resolve_Expression_Visited(Index, Module_Key, Expr, Visited)
				{
					Out.push(Resolved_Entry {
						Key,

						Type: Entry.Type.clone(),

						Symbol: Expr.trim().to_string(),

						Index: Entry.Index,
					});
				}
			},

			Object_Key::Spread(Expr) => {
				if let Some((Target_Module, Target_Object)) =
					Resolve_Object_Target(Index, Module_Key, Expr, Visited)
				{
					if let Some(Target) = Index.Modules.get(&Target_Module) {
						if let Some(Inner) = Target.Objects.get(&Target_Object)
						{
							let Guard = format!(
								"{Target_Module}#object-entry:{Target_Object}"
							);

							if Visited.insert(Guard.clone()) {
								let Nested = Resolve_Object_Entries_At(
									Index,
									&Target_Module,
									Inner,
									Visited,
								);

								Visited.remove(&Guard);

								for mut Each in Nested {
									Each.Index = Entry.Index;

									if Each.Symbol.is_empty() {
										Each.Symbol =
											format!("{Expr}.{}", Each.Key);
									}

									Out.push(Each);
								}
							}
						}
					}
				}
			},
		}
	}

	Out
}

/// Resolve an object literal declaration (local or imported) into its entries.
pub fn Resolve_Object_Entries(
	Index: &Index,

	Module: &str,

	Expr: &str,
) -> Option<Vec<Resolved_Entry>> {
	let (Target_Module, Target_Object) =
		Resolve_Object_Target(Index, Module, Expr, &mut BBTreeSet::new())?;

	let Target = Index.Modules.get(&Target_Module)?;

	let Entries = Target.Objects.get(&Target_Object)?;

	Some(Resolve_Object_Entries_At(
		Index,
		&Target_Module,
		Entries,
		&mut BBTreeSet::new(),
	))
}

/// Resolve the top-level entries of a `properties: { ... }` object literal.
pub fn Extract_Properties(
	Index: &Index,

	Module: &str,

	Text: &str,

	Open: usize,
) -> Vec<Resolved_Entry> {
	let Stripped = Strip_Comments(Text);

	let Entries = Parse_Object(&Stripped, Open);

	Resolve_Object_Entries_At(Index, Module, &Entries, &mut BBTreeSet::new())
}

/// Resolve a `properties: SomeObject` reference into its entries.
pub fn Extract_Properties_Reference(
	Index: &Index,

	Module: &str,

	Expr: &str,

	Index_At: usize,
) -> Vec<Resolved_Entry> {
	let mut Out =
		Resolve_Object_Entries(Index, Module, Expr).unwrap_or_default();

	for Each in &mut Out {
		Each.Index = Index_At;
	}

	Out
}

#[cfg(test)]
mod Tests {
	use super::*;

	fn Files(
		Entries: &[(&str, &str)],
	) -> (Vec<(String, String)>, BBTreeMap<String, usize>) {
		let Files: Vec<(String, String)> = Entries
			.iter()
			.map(|(Path, Text)| ((*Path).to_string(), (*Text).to_string()))
			.collect();

		let Known: BBTreeMap<String, usize> = Files
			.iter()
			.enumerate()
			.map(|(Index, (Path, _))| (Path.clone(), Index))
			.collect();

		(Files, Known)
	}

	#[test]
	fn resolves_imported_constants_reexports_enums_objects_and_spreads() {
		let (Files, Known) = Files(&[
			(
				"vs/platform/chat/common/chatSettings.ts",
				"export const ChatAIDisabledSettingId = 'chat.disableAIFeatures';\n",
			),
			(
				"vs/workbench/contrib/chat/common/constants.ts",
				"export { ChatAIDisabledSettingId } from '../../../../platform/chat/common/chatSettings.js';\nexport const enum ChatConfiguration {\n\tSimple = 'chat.simple',\n}\n",
			),
			(
				"vs/platform/other/constants.ts",
				"export const OtherSetting = 'other.setting';\nexport const map = { alpha: 'map.alpha', beta: 'map.beta' };\n",
			),
			(
				"vs/workbench/contrib/chat/browser/chat.shared.contribution.ts",
				"import { ChatAIDisabledSettingId, ChatConfiguration } from '../common/constants.js';\nimport { OtherSetting as Renamed, map } from '../../../../platform/other/constants.js';\nconst props = {\n\t[ChatAIDisabledSettingId]: { type: 'boolean' },\n\t[ChatConfiguration.Simple]: { type: 'string' },\n\t[Renamed]: { type: 'string' },\n\t[map.alpha]: { type: 'string' },\n};\nregisterConfiguration({ properties: { ...props } });\n",
			),
		]);

		let Index = Build(&Files, &Known);

		let Module =
			"vs/workbench/contrib/chat/browser/chat.shared.contribution.ts";

		assert_eq!(
			Resolve_Expression(&Index, Module, "ChatAIDisabledSettingId"),
			Some(String::from("chat.disableAIFeatures"))
		);

		assert_eq!(
			Resolve_Expression(&Index, Module, "ChatConfiguration.Simple"),
			Some(String::from("chat.simple"))
		);

		assert_eq!(
			Resolve_Expression(&Index, Module, "Renamed"),
			Some(String::from("other.setting"))
		);

		assert_eq!(
			Resolve_Expression(&Index, Module, "map.alpha"),
			Some(String::from("map.alpha"))
		);

		let Entries = Resolve_Object_Entries(&Index, Module, "props")
			.expect("props entries");

		let Keys: Vec<&str> =
			Entries.iter().map(|Each| Each.Key.as_str()).collect();

		assert_eq!(
			Keys,
			vec![
				"chat.disableAIFeatures",
				"chat.simple",
				"other.setting",
				"map.alpha"
			]
		);

		let Chat = Entries
			.iter()
			.find(|Each| Each.Key == "chat.disableAIFeatures")
			.expect("chat row");

		assert_eq!(Chat.Symbol, "ChatAIDisabledSettingId");
	}

	#[test]
	fn unresolved_computed_keys_are_skipped() {
		let (Files, Known) = Files(&[(
			"vs/workbench/contrib/x/browser/x.ts",
			"registerConfiguration({ properties: { [MissingSymbol]: { type: 'string' } } });\n",
		)]);

		let Index = Build(&Files, &Known);

		let Module = "vs/workbench/contrib/x/browser/x.ts";

		let Text = Strip_Comments(&Files[0].1);

		let Open = Text.find("{ [MissingSymbol]").expect("properties open");

		let Entries = Extract_Properties(&Index, Module, &Text, Open);

		assert!(Entries.is_empty(), "unresolved key must not be guessed");
	}
}
