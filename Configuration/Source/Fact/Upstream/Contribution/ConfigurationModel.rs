//! # Fact::Upstream::Contribution::ConfigurationModel: one typed configuration model from the contribution fact
//!
//! ## Contract
//!
//! - `Derive(&Value) -> Result<Model, String>`: folds the `Configurations`,
//!   `ConfigurationDefaults` and `ConfigurationKeys` rows of the
//!   `Land.VSCodeContributions/1` fact into one key-sorted model carrying each
//!   key's type, default (canonical JSON text), scope, description, enum
//!   (canonical JSON texts), declaring extension, resolved upstream symbol and
//!   provenance. Source rows whose resolved symbol is classified unsupported
//!   by `Fact::Upstream::Compatibility` are skipped rather than failing.
//! - `Findings(&Model) -> Vec<Finding>`: the drift and exhaustiveness check.
//!   `Error` findings fail the generator: manifest rows that did not reach the
//!   model, missing or wrong CSS lint defaults/enums/scopes, missing CSS
//!   `configurationDefaults`, missing extension-settings anchors. `Warning`
//!   findings are advisory: properties with no default and keys declared only
//!   in TypeScript source (default/scope/enum not captured by the source scan).
//! - `Canonical(&Model) -> String`: deterministic text hashed into `Digest`.
//! - `Render(&Model) -> String`: emits one Rust artifact with a provenance
//!   header, schema tag, digest and `'static` tables (`PROPERTIES`, `DEFAULTS`)
//!   decoded from direct key arrays, shared string pools and index columns by
//!   const builders, plus `Find`/`Find_By_Symbol`/`Resolve_Setting`
//!   helpers keyed by the derived key or upstream symbol.
//! - `Rows(&Model) -> Vec<Store::Derived::Row::Type>`: projects every
//!   configuration key into one typed `Kind::ConfigurationModel` row (key =
//!   setting; columns `Type`, `Default`, `HasDefault`, `Scope` (text list),
//!   `Description`, `Owner`, `Enum`, `Source`, `Symbol`, `Module`, `Line`;
//!   provenance
//!   `Rest.Fact.Upstream.Contribution.ConfigurationModel`, source digest =
//!   `Model.Digest`).
//! - `Publish_To(&Path, &Model) -> Result<usize, String>`: replaces the
//!   `ConfigurationModel` table in the shared redb derived-knowledge store
//!   through `Store::Derived::Publish::Fn`.
//! - `Write(&Path, &Path, &Value) -> Result<usize, String>`: writes
//!   `ConfigurationModel.rs` into Mountain's generated configuration directory
//!   when its bytes changed and publishes the typed rows into the shared
//!   `Target/Knowledge.redb` store in the same `Rest Inspect Fact` stage;
//!   returns 1. No JSON artifact is emitted for this model.
//! - `Check(&Value, &str) -> Result<(), String>`: re-derives the model from the
//!   fact, refuses any `Error` finding and refuses a stale committed artifact.
//!
//! ## Limits
//!
//! - The source-declared key scan (`Contribution::Source`) records key, type,
//!   module, line and the resolved upstream symbol expression; defaults,
//!   scopes and enums for source-only keys stay `None`/empty and are reported
//!   as `SchemaIncomplete` warnings until the source scan captures their
//!   object literals.
//! - `configurationDefaults` rows are language-scoped defaults (`[css]`,
//!   `[scss]`, ...) projected verbatim; Mountain owns the runtime merge.
//! - The `ConfigurationModel` rows cover the configuration keys (`PROPERTIES`);
//!   language-scoped `configurationDefaults` stay in the typed Rust projection.

/// Schema tag of the generated Rust configuration model.
pub const Schema:&str = "Land.ConfigurationModel/1";

/// Repository-relative path of the generated Rust artifact.
pub const Artifact_Path:&str =
	"Element/Mountain/Configuration/Generated/ConfigurationModel.rs";

/// Repository-relative path of the shared knowledge store whose typed
/// `Store::Upstream::Contribution*` rows the model reads.
pub const Contribution_Path:&str = "Target/Knowledge.redb";

/// Provenance stamped into every `Kind::ConfigurationModel` derived row.
pub const Derived_Provenance:&str =
	"Rest.Fact.Upstream.Contribution.ConfigurationModel";

/// One configuration key in the typed model.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Property {
	pub Key:String,

	pub Type:String,

	/// Canonical JSON text of the manifest `default`; `None` when absent.
	pub Default:Option<String>,

	pub Scope:String,

	pub Description:String,

	/// Canonical JSON texts of the manifest `enum` values.
	pub Enum:Vec<String>,

	/// Declaring extension id, or `"source"` for source-declared keys.
	pub Extension:String,

	/// `"manifest"` or `"source"`.
	pub Source:String,

	/// The resolved upstream constant expression when the key was computed from
	/// one; empty for a literal key or manifest row.
	pub Symbol:String,

	pub Module:String,

	pub Line:u64,
}

/// One `contributes.configurationDefaults` entry.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct DefaultRow {
	pub Key:String,

	/// Canonical JSON text of the default value.
	pub Value:String,

	pub Extension:String,
}

/// One drift or exhaustiveness finding.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Finding {
	pub Severity:String,

	pub Code:String,

	pub Message:String,

	pub Subject:Option<String>,
}

/// The typed configuration model.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Model {
	pub Schema:String,

	pub Digest:String,

	pub Properties:Vec<Property>,

	pub Defaults:Vec<DefaultRow>,

	/// Number of distinct manifest-declared property keys read from the fact.
	pub ManifestProperties:usize,

	/// Number of `configurationDefaults` rows read from the fact.
	pub ManifestDefaults:usize,

	/// Number of source-declared configuration keys read from the fact.
	pub SourceKeys:usize,

	pub Findings:Vec<Finding>,
}

fn Text(Value:&Value, Key:&str) -> String {
	Value.get(Key).and_then(Value::as_str).unwrap_or("").to_string()
}

fn JSON_Text(Value:&Value) -> String {
	serde_json::to_string(Value).unwrap_or_else(|_| String::from("null"))
}

fn Push(
	Findings:&mut Vec<Finding>,

	Severity:&str,

	Code:&str,

	Message:String,

	Subject:Option<String>,
) {
	Findings.push(Finding {
		Severity:Severity.to_string(),

		Code:Code.to_string(),

		Message,

		Subject,
	});
}

/// Fold the contribution fact into the typed configuration model.
pub fn Derive(Contributions:&Value) -> Result<Model, String> {
	let Fact_Schema = Text(Contributions, "Schema");

	if Fact_Schema != "Land.VSCodeContributions/1" {
		return Err(format!(
			"configuration model fact has schema `{Fact_Schema}`, expected `Land.VSCodeContributions/1`; run `Rest Fact`"
		));
	}

	let mut Properties:BBTreeMap<String, Property> = BBTreeMap::new();

	let mut Manifest_Keys:BBTreeSet<String> = BBTreeSet::new();

	let mut Defaults:Vec<DefaultRow> = Vec::new();

	for Extension in Contributions
		.get("Extensions")
		.and_then(Value::as_array)
		.map(Vec::as_slice)
		.unwrap_or(&[])
	{
		let ID = Text(Extension, "ID");

		for Row in Extension
			.get("Configurations")
			.and_then(Value::as_array)
			.map(Vec::as_slice)
			.unwrap_or(&[])
		{
			let Key = Text(Row, "Key");

			if Key.is_empty() {
				continue;
			}

			Manifest_Keys.insert(Key.clone());

			let Enum:Vec<String> = Row
				.get("Enum")
				.and_then(Value::as_array)
				.map(|Items| Items.iter().map(JSON_Text).collect())
				.unwrap_or_default();

			let Markdown = Text(Row, "MarkdownDescription");

			let Description = if Markdown.is_empty() {
				Text(Row, "Description")
			} else {
				Markdown
			};

			Properties.insert(
				Key.clone(),
				Property {
					Key,

					Type:Text(Row, "Type"),

					Default:Row.get("Default").map(JSON_Text),

					Scope:Text(Row, "Scope"),

					Description,

					Enum,

					Extension:ID.clone(),

					Source:String::from("manifest"),

					Symbol:String::new(),

					Module:String::new(),

					Line:0,
				},
			);
		}

		for Row in Extension
			.get("ConfigurationDefaults")
			.and_then(Value::as_array)
			.map(Vec::as_slice)
			.unwrap_or(&[])
		{
			let Key = Text(Row, "Key");

			if Key.is_empty() {
				continue;
			}

			Defaults.push(DefaultRow {
				Key,

				Value:Row
					.get("Value")
					.map(JSON_Text)
					.unwrap_or_else(|| String::from("null")),

				Extension:ID.clone(),
			});
		}
	}

	let ManifestDefaults = Defaults.len();

	let mut SourceKeys = 0usize;

	for Row in Contributions
		.get("ConfigurationKeys")
		.and_then(Value::as_array)
		.map(Vec::as_slice)
		.unwrap_or(&[])
	{
		let Key = Text(Row, "Key");

		if Key.is_empty() {
			continue;
		}

		SourceKeys += 1;

		let Symbol = Text(Row, "Symbol");

		if !Symbol.is_empty()
			&& !matches!(
				super::super::Compatibility::Evaluate_Setting(
					&Symbol,
					Some(&Key),
					&[],
					&[],
				),
				super::super::Compatibility::Decision::Supported
			)
		{
			continue;
		}

		if Properties.contains_key(&Key) {
			continue;
		}

		Properties.insert(
			Key.clone(),
			Property {
				Key,

				Type:Text(Row, "Type"),

				Default:None,

				Scope:String::new(),

				Description:String::new(),

				Enum:Vec::new(),

				Extension:String::from("source"),

				Source:String::from("source"),

				Symbol,

				Module:Text(Row, "Module"),

				Line:Row.get("Line").and_then(Value::as_u64).unwrap_or(0),
			},
		);
	}

	Defaults.sort_by(|A, B| {
		A.Key.cmp(&B.Key).then_with(|| A.Extension.cmp(&B.Extension))
	});

	let mut Model = Model {
		Schema:String::from(Schema),

		Digest:String::new(),

		Properties:Properties.into_values().collect(),

		Defaults,

		ManifestProperties:Manifest_Keys.len(),

		ManifestDefaults,

		SourceKeys,

		Findings:Vec::new(),
	};

	Model.Findings = Findings(&Model);

	Model.Digest = Hosted::Digest::Bytes::Fn(Canonical(&Model).as_bytes());

	Ok(Model)
}

/// Compute the drift and exhaustiveness findings of a model.
pub fn Findings(Model:&Model) -> Vec<Finding> {
	let mut Out:Vec<Finding> = Vec::new();

	let Manifest_Rows = Model
		.Properties
		.iter()
		.filter(|Each| Each.Source == "manifest")
		.count();

	if Model.ManifestProperties != Manifest_Rows {
		Push(
			&mut Out,
			"Error",
			"Exhaustiveness",
			format!(
				"manifest declared {} distinct configuration keys but the model holds {} manifest rows",
				Model.ManifestProperties, Manifest_Rows
			),
			None,
		);
	}

	if Model.ManifestDefaults != Model.Defaults.len() {
		Push(
			&mut Out,
			"Error",
			"Exhaustiveness",
			format!(
				"manifest declared {} configurationDefaults rows but the model holds {}",
				Model.ManifestDefaults,
				Model.Defaults.len()
			),
			None,
		);
	}

	for Row in &Model.Properties {
		if Row.Source == "manifest" && Row.Default.is_none() {
			Push(
				&mut Out,
				"Warning",
				"MissingDefault",
				format!(
					"`{}` from {} declares no default; consumers must not invent one",
					Row.Key, Row.Extension
				),
				Some(Row.Key.clone()),
			);
		}

		if Row.Source == "source" {
			Push(
				&mut Out,
				"Warning",
				"SchemaIncomplete",
				format!(
					"`{}` is declared only in TypeScript source at {}:{}; default, scope and enum are not captured",
					Row.Key, Row.Module, Row.Line
				),
				Some(Row.Key.clone()),
			);
		}
	}

	let Severity_Enum:Vec<String> = ["ignore", "warning", "error"]
		.iter()
		.map(|Each| format!("\"{Each}\""))
		.collect();

	let mut Lint_Count = 0usize;

	for Row in
		Model.Properties.iter().filter(|Each| Each.Key.starts_with("css.lint."))
	{
		Lint_Count += 1;

		if Row.Source != "manifest"
			|| Row.Extension != "vscode.css-language-features"
		{
			Push(
				&mut Out,
				"Error",
				"CSSLintProvenance",
				format!(
					"`{}` must come from vscode.css-language-features, found source={} extension={}",
					Row.Key, Row.Source, Row.Extension
				),
				Some(Row.Key.clone()),
			);
		}

		if Row.Key == "css.lint.validProperties" {
			if Row.Type != "array"
				|| Row.Scope != "resource"
				|| Row.Default.as_deref() != Some("[]")
			{
				Push(
					&mut Out,
					"Error",
					"CSSLintValidProperties",
					format!(
						"`{}` must be array/resource with default [], found type={} scope={} default={:?}",
						Row.Key, Row.Type, Row.Scope, Row.Default
					),
					Some(Row.Key.clone()),
				);
			}

			continue;
		}

		if Row.Type != "string" {
			Push(
				&mut Out,
				"Error",
				"CSSLintType",
				format!("`{}` must be string, found {}", Row.Key, Row.Type),
				Some(Row.Key.clone()),
			);
		}

		if Row.Scope != "resource" {
			Push(
				&mut Out,
				"Error",
				"CSSLintScope",
				format!(
					"`{}` must be resource-scoped, found {}",
					Row.Key, Row.Scope
				),
				Some(Row.Key.clone()),
			);
		}

		if Row.Enum != Severity_Enum {
			Push(
				&mut Out,
				"Error",
				"CSSLintEnum",
				format!(
					"`{}` must allow ignore/warning/error, found {:?}",
					Row.Key, Row.Enum
				),
				Some(Row.Key.clone()),
			);
		}

		if !Row
			.Default
			.as_deref()
			.map(|Each| Severity_Enum.iter().any(|Allowed| Allowed == Each))
			.unwrap_or(false)
		{
			Push(
				&mut Out,
				"Error",
				"CSSLintDefault",
				format!(
					"`{}` must default to ignore/warning/error, found {:?}",
					Row.Key, Row.Default
				),
				Some(Row.Key.clone()),
			);
		}
	}

	if Lint_Count != 20 {
		Push(
			&mut Out,
			"Error",
			"CSSLintExhaustiveness",
			format!("expected 20 css.lint.* keys, found {Lint_Count}"),
			None,
		);
	}

	let CSS_Defaults:Vec<&DefaultRow> = Model
		.Defaults
		.iter()
		.filter(|Each| Each.Extension == "vscode.css-language-features")
		.collect();

	for Language in ["[css]", "[scss]", "[less]"] {
		let Found = CSS_Defaults
			.iter()
			.find(|Each| Each.Key == Language)
			.map(|Each| Each.Value.as_str());

		if Found != Some("{\"editor.suggest.insertMode\":\"replace\"}") {
			Push(
				&mut Out,
				"Error",
				"CSSConfigurationDefault",
				format!(
					"`{Language}` must default editor.suggest.insertMode to replace, found {Found:?}"
				),
				Some(Language.to_string()),
			);
		}
	}

	for Anchor in [
		"extensions.autoUpdate",
		"extensions.autoUpdateDelay",
		"extensions.autoCheckUpdates",
		"extensions.ignoreRecommendations",
	] {
		if !Model.Properties.iter().any(|Each| Each.Key == Anchor) {
			Push(
				&mut Out,
				"Error",
				"ExtensionSettingMissing",
				format!(
					"extension setting `{Anchor}` is missing from the model"
				),
				Some(Anchor.to_string()),
			);
		}
	}

	for Row in Model
		.Properties
		.iter()
		.filter(|Each| Each.Key.starts_with("extensions."))
	{
		if Row.Source == "source" {
			Push(
				&mut Out,
				"Warning",
				"ExtensionSettingSchemaGap",
				format!(
					"`{}` is source-declared only; its default, scope and enum are not captured by the fact scan",
					Row.Key
				),
				Some(Row.Key.clone()),
			);
		} else if Row.Default.is_none() || Row.Scope.is_empty() {
			Push(
				&mut Out,
				"Warning",
				"ExtensionSettingSchemaGap",
				format!(
					"`{}` from {} lacks default or scope in the manifest fact",
					Row.Key, Row.Extension
				),
				Some(Row.Key.clone()),
			);
		}
	}

	Out
}

/// Canonical text hashed into `Model.Digest`; deterministic and
/// language-neutral.
pub fn Canonical(Model:&Model) -> String {
	let mut Out = String::new();

	let _ = writeln!(Out, "schema\t{}", Model.Schema);

	for Row in &Model.Properties {
		let _ = writeln!(
			Out,
			"property\t{}\t{}\t{}\t{}\t{}\t{}\t{}\t{}\t{}\t{}",
			Row.Key,
			Row.Type,
			Row.Default.as_deref().unwrap_or(""),
			Row.Scope,
			Row.Description.replace('\n', "\\n").replace('\t', "\\t"),
			Row.Enum.join(","),
			Row.Extension,
			Row.Source,
			Row.Symbol,
			format!("{}:{}", Row.Module, Row.Line)
		);
	}

	for Row in &Model.Defaults {
		let _ = writeln!(
			Out,
			"default\t{}\t{}\t{}",
			Row.Key, Row.Value, Row.Extension
		);
	}

	Out
}

fn Rust_Str(Text:&str) -> String { format!("{:?}", Text) }

fn Rust_Option(Value:&Option<String>) -> String {
	match Value {
		Some(Each) => format!("Some({})", Rust_Str(Each)),

		None => String::from("None"),
	}
}

/// Intern one string into a pool and return its `u16` index.
fn Intern(
	Pool:&mut Vec<String>,

	Seen:&mut BBTreeMap<String, u16>,

	Value:&str,
) -> u16 {
	if let Some(Index) = Seen.get(Value) {
		return *Index;
	}

	let Index = u16::try_from(Pool.len())
		.expect("configuration model string pool exceeds u16::MAX entries");

	Pool.push(Value.to_string());

	Seen.insert(Value.to_string(), Index);

	Index
}

/// Intern one string into a small pool and return its `u8` index.
fn Byte_Intern(Pool:&mut Vec<String>, Value:&str) -> u8 {
	if let Some(Index) = Pool.iter().position(|Each| Each == Value) {
		return u8::try_from(Index)
			.expect("configuration model small pool exceeds u8::MAX entries");
	}

	Pool.push(Value.to_string());

	u8::try_from(Pool.len() - 1)
		.expect("configuration model small pool exceeds u8::MAX entries")
}

/// Append one string array declaration.
fn Push_Strings(Out:&mut String, Name:&str, Values:&[String]) {
	let _ = writeln!(
		Out,
		"/// Packed configuration column {Name}.\nconst {}:&[&'static str] = &[",
		Name
	);

	for Value in Values {
		let _ = writeln!(Out, "\t{},", Rust_Str(Value));
	}

	let _ = writeln!(Out, "];\n");
}

/// Append one `u16` column declaration, sixteen values per line.
fn Push_Column_U16(Out:&mut String, Name:&str, Values:&[u16]) {
	let _ = writeln!(
		Out,
		"/// Packed configuration column {Name}.\nconst {Name}:&[u16] = &["
	);

	for Chunk in Values.chunks(16) {
		let Line:Vec<String> =
			Chunk.iter().map(|Each| Each.to_string()).collect();

		let _ = writeln!(Out, "\t{},", Line.join(", "));
	}

	let _ = writeln!(Out, "];\n");
}

/// Append one `u8` column declaration, sixteen values per line.
fn Push_Column_U8(Out:&mut String, Name:&str, Values:&[u8]) {
	let _ = writeln!(
		Out,
		"/// Packed configuration column {Name}.\nconst {Name}:&[u8] = &["
	);

	for Chunk in Values.chunks(16) {
		let Line:Vec<String> =
			Chunk.iter().map(|Each| Each.to_string()).collect();

		let _ = writeln!(Out, "\t{},", Line.join(", "));
	}

	let _ = writeln!(Out, "];\n");
}

/// Render the generated Rust configuration model.
pub fn Render(Model:&Model) -> String {
	let mut Out = String::new();

	let _ = writeln!(
		Out,
		"// Generated by Rest Fact from {} (Store::Upstream::Contribution* rows); do not edit.",
		Contribution_Path
	);

	let _ = writeln!(Out, "// Schema: {}", Model.Schema);

	let _ = writeln!(
		Out,
		"// Source: {} (Store::Upstream::Contribution* rows; Land.VSCodeContributions/1)",
		Contribution_Path
	);

	let _ =
		writeln!(Out, "// Regenerate: cargo run -q -p Rest -- Inspect Fact");

	let _ = writeln!(Out, "//");

	let _ = writeln!(Out, "// ## Contract");

	let _ = writeln!(Out, "//");

	let _ = writeln!(
		Out,
		"// - `PROPERTIES`: one row per configuration key declared by a built-in extension manifest or by TypeScript source, sorted by key."
	);

	let _ = writeln!(
		Out,
		"// - `DEFAULTS`: one row per `contributes.configurationDefaults` entry, sorted by key then extension."
	);

	let _ = writeln!(
		Out,
		"// - `DIGEST`: SHA-256 of the canonical model text (`Canonical` in the generator)."
	);

	let _ = writeln!(Out, "// - `MUST NOT` be edited by hand.");

	let _ = writeln!(Out);

	let _ = writeln!(
		Out,
		"/// Schema tag of the generated configuration model.\npub const SCHEMA:&str = {};",
		Rust_Str(&Model.Schema)
	);

	let _ = writeln!(
		Out,
		"/// SHA-256 of the canonical typed configuration model.\npub const DIGEST:&str = {};",
		Rust_Str(&Model.Digest)
	);

	let _ = writeln!(
		Out,
		"/// Repository-relative path of the shared knowledge store holding the contribution rows.\npub const SOURCE:&str = {};",
		Rust_Str(Contribution_Path)
	);

	let _ = writeln!(
		Out,
		"/// Number of configuration keys in `PROPERTIES`.\npub const PROPERTY_COUNT:usize = {};",
		Model.Properties.len()
	);

	let _ = writeln!(
		Out,
		"/// Number of `configurationDefaults` rows in `DEFAULTS`.\npub const DEFAULT_COUNT:usize = {};",
		Model.Defaults.len()
	);

	let _ = writeln!(
		Out,
		"\n/// One configuration key in the typed model.\n#[derive(Clone, Copy, Debug, PartialEq, Eq)]\npub struct Property {{\n\tpub Key:&'static str,\n\tpub Type:&'static str,\n\tpub Default:Option<&'static str>,\n\tpub Scope:&'static str,\n\tpub Description:&'static str,\n\tpub Enum:&'static [&'static str],\n\tpub Extension:&'static str,\n\tpub Source:&'static str,\n\tpub Symbol:&'static str,\n}}\n"
	);

	// Pack the model rows into direct key/description arrays plus small pools
	// and index columns; const builders decode the exported tables.
	let mut Keys = String::new();

	for Row in &Model.Properties {
		let _ = writeln!(Keys, "\t{},", Rust_Str(&Row.Key));
	}

	let mut Description_Strings:Vec<String> = Vec::new();

	let mut Description_Seen:BBTreeMap<String, u16> = BBTreeMap::new();

	let mut Description_Column:Vec<u16> = Vec::new();

	let mut Default_Strings:Vec<String> = vec![String::new()];

	let mut Default_Seen:BBTreeMap<String, u16> = BBTreeMap::new();

	let mut Default_Column:Vec<u16> = Vec::new();

	let mut Enum_Strings:Vec<String> = Vec::new();

	let mut Enum_Seen:BBTreeMap<String, u16> = BBTreeMap::new();

	let mut Enum_Item_Column:Vec<u16> = Vec::new();

	let mut Enum_Start:Vec<u16> = Vec::new();

	let mut Type_Strings:Vec<String> = Vec::new();

	let mut Type_Column:Vec<u8> = Vec::new();

	let mut Scope_Strings:Vec<String> = Vec::new();

	let mut Scope_Column:Vec<u8> = Vec::new();

	let mut Extension_Strings:Vec<String> = Vec::new();

	let mut Extension_Column:Vec<u8> = Vec::new();

	let mut Source_Strings:Vec<String> = Vec::new();

	let mut Source_Column:Vec<u8> = Vec::new();

	let mut Symbol_Strings:Vec<String> = Vec::new();

	let mut Symbol_Seen:BBTreeMap<String, u16> = BBTreeMap::new();

	let mut Symbol_Column:Vec<u16> = Vec::new();

	for Row in &Model.Properties {
		Description_Column.push(Intern(
			&mut Description_Strings,
			&mut Description_Seen,
			&Row.Description,
		));

		Default_Column.push(match &Row.Default {
			Some(Value) => {
				Intern(&mut Default_Strings, &mut Default_Seen, Value)
			},

			None => 0,
		});

		Enum_Start.push(Enum_Item_Column.len() as u16);

		for Value in &Row.Enum {
			Enum_Item_Column.push(Intern(
				&mut Enum_Strings,
				&mut Enum_Seen,
				Value,
			));
		}

		Type_Column.push(Byte_Intern(&mut Type_Strings, &Row.Type));

		Scope_Column.push(Byte_Intern(&mut Scope_Strings, &Row.Scope));

		Extension_Column
			.push(Byte_Intern(&mut Extension_Strings, &Row.Extension));

		Source_Column.push(Byte_Intern(&mut Source_Strings, &Row.Source));

		Symbol_Column.push(Intern(
			&mut Symbol_Strings,
			&mut Symbol_Seen,
			&Row.Symbol,
		));
	}

	Enum_Start.push(Enum_Item_Column.len() as u16);

	let _ = writeln!(
		Out,
		"/// Packed configuration column PROPERTY_KEYS.\nconst PROPERTY_KEYS:&[&'static str] = &["
	);

	Out.push_str(&Keys);

	let _ = writeln!(Out, "];\n");

	Push_Strings(
		&mut Out,
		"PROPERTY_DESCRIPTION_STRINGS",
		&Description_Strings,
	);

	Push_Column_U16(&mut Out, "PROPERTY_DESCRIPTION", &Description_Column);

	Push_Strings(&mut Out, "PROPERTY_DEFAULT_STRINGS", &Default_Strings);

	Push_Column_U16(&mut Out, "PROPERTY_DEFAULT", &Default_Column);

	Push_Strings(&mut Out, "PROPERTY_ENUM_STRINGS", &Enum_Strings);

	Push_Column_U16(&mut Out, "PROPERTY_ENUM_ITEM", &Enum_Item_Column);

	Push_Column_U16(&mut Out, "PROPERTY_ENUM_START", &Enum_Start);

	Push_Strings(&mut Out, "PROPERTY_TYPE_STRINGS", &Type_Strings);

	Push_Column_U8(&mut Out, "PROPERTY_TYPE", &Type_Column);

	Push_Strings(&mut Out, "PROPERTY_SCOPE_STRINGS", &Scope_Strings);

	Push_Column_U8(&mut Out, "PROPERTY_SCOPE", &Scope_Column);

	Push_Strings(&mut Out, "PROPERTY_EXTENSION_STRINGS", &Extension_Strings);

	Push_Column_U8(&mut Out, "PROPERTY_EXTENSION", &Extension_Column);

	Push_Strings(&mut Out, "PROPERTY_SOURCE_STRINGS", &Source_Strings);

	Push_Column_U8(&mut Out, "PROPERTY_SOURCE", &Source_Column);

	Push_Strings(&mut Out, "PROPERTY_SYMBOL_STRINGS", &Symbol_Strings);

	Push_Column_U16(&mut Out, "PROPERTY_SYMBOL", &Symbol_Column);

	let Property_Count = Model.Properties.len();

	let Enum_Item_Count = Enum_Item_Column.len();

	let _ = writeln!(
		Out,
		"const fn Text(Pool:&[&'static str], Column:&[u16], Index:usize) -> &'static str {{\n\tPool[Column[Index] as usize]\n}}\n"
	);

	let _ = writeln!(
		Out,
		"const fn Option_Text(Pool:&[&'static str], Column:&[u16], Index:usize) -> Option<&'static str> {{\n\tif Column[Index] == 0 {{\n\t\tNone\n\t}} else {{\n\t\tSome(Pool[Column[Index] as usize])\n\t}}\n}}\n"
	);

	let _ = writeln!(
		Out,
		"const fn Build_Enum_Items() -> [&'static str; {}] {{\n\tlet mut Out:[&'static str; {}] = [\"\"; {}];\n\n\tlet mut Index = 0usize;\n\n\twhile Index < {} {{\n\t\tOut[Index] = PROPERTY_ENUM_STRINGS[PROPERTY_ENUM_ITEM[Index] as usize];\n\n\t\tIndex += 1;\n\t}}\n\n\tOut\n}}\n",
		Enum_Item_Count, Enum_Item_Count, Enum_Item_Count, Enum_Item_Count
	);

	let _ = writeln!(
		Out,
		"/// Packed configuration column PROPERTY_ENUM_ITEMS.\nconst PROPERTY_ENUM_ITEMS:&[&'static str] = &Build_Enum_Items();\n"
	);

	let _ = writeln!(
		Out,
		"const fn Enum_Slice(Index:usize) -> &'static [&'static str] {{\n\tlet Start = PROPERTY_ENUM_START[Index] as usize;\n\n\tlet End = PROPERTY_ENUM_START[Index + 1] as usize;\n\n\tPROPERTY_ENUM_ITEMS.split_at(Start).1.split_at(End - Start).0\n}}\n"
	);

	let _ = writeln!(
		Out,
		"const fn Build_Properties() -> [Property; {}] {{\n\tlet mut Rows:[Property; {}] = [Property {{\n\t\tKey:\"\",\n\t\tType:\"\",\n\t\tDefault:None,\n\t\tScope:\"\",\n\t\tDescription:\"\",\n\t\tEnum:&[],\n\t\tExtension:\"\",\n\t\tSource:\"\",\n\t\tSymbol:\"\",\n\t}}; {}];\n\n\tlet mut Index = 0usize;\n\n\twhile Index < {} {{\n\t\tRows[Index] = Property {{\n\t\t\tKey:PROPERTY_KEYS[Index],\n\t\t\tType:PROPERTY_TYPE_STRINGS[PROPERTY_TYPE[Index] as usize],\n\t\t\tDefault:Option_Text(PROPERTY_DEFAULT_STRINGS, PROPERTY_DEFAULT, Index),\n\t\t\tScope:PROPERTY_SCOPE_STRINGS[PROPERTY_SCOPE[Index] as usize],\n\t\t\tDescription:Text(PROPERTY_DESCRIPTION_STRINGS, PROPERTY_DESCRIPTION, Index),\n\t\t\tEnum:Enum_Slice(Index),\n\t\t\tExtension:PROPERTY_EXTENSION_STRINGS[PROPERTY_EXTENSION[Index] as usize],\n\t\t\tSource:PROPERTY_SOURCE_STRINGS[PROPERTY_SOURCE[Index] as usize],\n\t\t\tSymbol:Text(PROPERTY_SYMBOL_STRINGS, PROPERTY_SYMBOL, Index),\n\t\t}};\n\n\t\tIndex += 1;\n\t}}\n\n\tRows\n}}\n",
		Property_Count, Property_Count, Property_Count, Property_Count
	);

	let _ = writeln!(
		Out,
		"/// Configuration keys sorted by key.\npub const PROPERTIES:&[Property] = &Build_Properties();\n"
	);

	let _ = writeln!(
		Out,
		"/// Finds one configuration property row by exact key.\npub fn Find(Key:&str) -> Option<&'static Property> {{\n\tPROPERTIES.binary_search_by(|Row| Row.Key.cmp(Key)).ok().map(|Index| &PROPERTIES[Index])\n}}\n\n/// Finds one configuration property row by resolved upstream symbol.\npub fn Find_By_Symbol(Symbol:&str) -> Option<&'static Property> {{\n\tif Symbol.is_empty() {{\n\t\treturn None;\n\t}}\n\n\tlet mut Found:Option<&'static Property> = None;\n\n\tlet mut Index = 0usize;\n\n\twhile Index < PROPERTIES.len() {{\n\t\tlet Row = &PROPERTIES[Index];\n\n\t\tif Row.Symbol == Symbol {{\n\t\t\tmatch Found {{\n\t\t\t\tSome(Existing) if Existing.Key != Row.Key => return None,\n\n\t\t\t\t_ => Found = Some(Row),\n\t\t\t}}\n\t\t}}\n\n\t\tIndex += 1;\n\t}}\n\n\tFound\n}}\n\n/// Typed projection of `Fact::Upstream::Compatibility::Decision` for an upstream setting symbol.\n#[derive(Clone, Copy, Debug, PartialEq, Eq)]\npub enum Setting_Decision {{\n\t/// The selected upstream version declares the setting; value is the derived key.\n\tSupported(&'static str),\n\n\t/// The selected upstream version lacks or renames the symbol; callers skip injection.\n\tUnsupported(&'static str),\n}}\n\n/// Resolves an upstream configuration-setting symbol against this generated model.\npub fn Resolve_Setting(Symbol:&str) -> Setting_Decision {{\n\tmatch Find_By_Symbol(Symbol) {{\n\t\tSome(Row) => Setting_Decision::Supported(Row.Key),\n\n\t\tNone => Setting_Decision::Unsupported(\"configuration setting symbol is absent or renamed in this upstream version\"),\n\t}}\n}}\n"
	);

	let _ = writeln!(
		Out,
		"/// One `contributes.configurationDefaults` entry.\n#[derive(Clone, Copy, Debug, PartialEq, Eq)]\npub struct DefaultRow {{\n\tpub Key:&'static str,\n\tpub Value:&'static str,\n\tpub Extension:&'static str,\n}}\n"
	);

	let mut Default_Key_Strings:Vec<String> = Vec::new();

	let mut Default_Key_Seen:BBTreeMap<String, u16> = BBTreeMap::new();

	let mut Default_Key_Column:Vec<u16> = Vec::new();

	let mut Default_Value_Strings:Vec<String> = Vec::new();

	let mut Default_Value_Seen:BBTreeMap<String, u16> = BBTreeMap::new();

	let mut Default_Value_Column:Vec<u16> = Vec::new();

	let mut Default_Extension_Strings:Vec<String> = Vec::new();

	let mut Default_Extension_Seen:BBTreeMap<String, u16> = BBTreeMap::new();

	let mut Default_Extension_Column:Vec<u16> = Vec::new();

	for Row in &Model.Defaults {
		Default_Key_Column.push(Intern(
			&mut Default_Key_Strings,
			&mut Default_Key_Seen,
			&Row.Key,
		));

		Default_Value_Column.push(Intern(
			&mut Default_Value_Strings,
			&mut Default_Value_Seen,
			&Row.Value,
		));

		Default_Extension_Column.push(Intern(
			&mut Default_Extension_Strings,
			&mut Default_Extension_Seen,
			&Row.Extension,
		));
	}

	Push_Strings(&mut Out, "DEFAULT_KEY_STRINGS", &Default_Key_Strings);

	Push_Column_U16(&mut Out, "DEFAULT_KEY", &Default_Key_Column);

	Push_Strings(&mut Out, "DEFAULT_VALUE_STRINGS", &Default_Value_Strings);

	Push_Column_U16(&mut Out, "DEFAULT_VALUE", &Default_Value_Column);

	Push_Strings(
		&mut Out,
		"DEFAULT_EXTENSION_STRINGS",
		&Default_Extension_Strings,
	);

	Push_Column_U16(&mut Out, "DEFAULT_EXTENSION", &Default_Extension_Column);

	let Default_Count = Model.Defaults.len();

	let _ = writeln!(
		Out,
		"const fn Build_Defaults() -> [DefaultRow; {}] {{\n\tlet mut Rows:[DefaultRow; {}] = [DefaultRow {{\n\t\tKey:\"\",\n\t\tValue:\"\",\n\t\tExtension:\"\",\n\t}}; {}];\n\n\tlet mut Index = 0usize;\n\n\twhile Index < {} {{\n\t\tRows[Index] = DefaultRow {{\n\t\t\tKey:Text(DEFAULT_KEY_STRINGS, DEFAULT_KEY, Index),\n\t\t\tValue:Text(DEFAULT_VALUE_STRINGS, DEFAULT_VALUE, Index),\n\t\t\tExtension:Text(DEFAULT_EXTENSION_STRINGS, DEFAULT_EXTENSION, Index),\n\t\t}};\n\n\t\tIndex += 1;\n\t}}\n\n\tRows\n}}\n",
		Default_Count, Default_Count, Default_Count, Default_Count
	);

	let _ = writeln!(
		Out,
		"/// `configurationDefaults` rows sorted by key then extension.\npub const DEFAULTS:&[DefaultRow] = &Build_Defaults();"
	);

	Out
}

/// One typed column for a derived ConfigurationModel row.
fn Column(
	Name:&str,

	Value:Store::Derived::Value::Enum,
) -> Store::Derived::Column::Type {
	Store::Derived::Column::Type { Name:Name.to_string(), Value }
}

/// Split a manifest scope string into the typed scope list.
fn Scope_List(Scope:&str) -> Vec<String> {
	Scope
		.split(',')
		.map(str::trim)
		.filter(|Each| !Each.is_empty())
		.map(str::to_string)
		.collect()
}

/// Build the typed `Derived::ConfigurationModel` rows for the redb store.
pub fn Rows(Model:&Model) -> Vec<Store::Derived::Row::Type> {
	Model
		.Properties
		.iter()
		.map(|Property| {
			let Values = vec![
				Column(
					"Type",
					Store::Derived::Value::Enum::Text(Property.Type.clone()),
				),
				Column(
					"Default",
					Store::Derived::Value::Enum::Text(
						Property.Default.clone().unwrap_or_default(),
					),
				),
				Column(
					"HasDefault",
					Store::Derived::Value::Enum::Flag(
						Property.Default.is_some(),
					),
				),
				Column(
					"Scope",
					Store::Derived::Value::Enum::TextList(Scope_List(
						&Property.Scope,
					)),
				),
				Column(
					"Description",
					Store::Derived::Value::Enum::Text(
						Property.Description.clone(),
					),
				),
				Column(
					"Owner",
					Store::Derived::Value::Enum::Text(
						Property.Extension.clone(),
					),
				),
				Column(
					"Enum",
					Store::Derived::Value::Enum::TextList(
						Property.Enum.clone(),
					),
				),
				Column(
					"Source",
					Store::Derived::Value::Enum::Text(Property.Source.clone()),
				),
				Column(
					"Symbol",
					Store::Derived::Value::Enum::Text(Property.Symbol.clone()),
				),
				Column(
					"Module",
					Store::Derived::Value::Enum::Text(Property.Module.clone()),
				),
				Column(
					"Line",
					Store::Derived::Value::Enum::Unsigned(Property.Line),
				),
			];

			Store::Derived::Row::Type {
				Kind:Store::Derived::Kind::Enum::ConfigurationModel,

				Key:Property.Key.clone(),

				Values,

				Provenance:Derived_Provenance.to_string(),

				Source_Digest:Model.Digest.clone(),
			}
		})
		.collect()
}

/// Publish typed ConfigurationModel rows to an explicit store path.
pub fn Publish_To(StorePath:&Path, Model:&Model) -> Result<usize, String> {
	let Rows = Rows(Model);

	Store::Derived::Publish::Fn(StorePath, &Rows)
}

/// Write `ConfigurationModel.rs` into `Dir` when its bytes changed and publish
/// the typed rows into `StorePath` (`Target/Knowledge.redb`).
pub fn Write(
	Dir:&Path,

	StorePath:&Path,

	Contributions:&Value,
) -> Result<usize, String> {
	let Model = Derive(Contributions)?;

	if let Some(Error) =
		Model.Findings.iter().find(|Each| Each.Severity == "Error")
	{
		return Err(format!(
			"configuration model finding {}: {}",
			Error.Code, Error.Message
		));
	}

	// The generated Rust projection and the typed store rows are independent
	// pure functions of the model, so they render concurrently on the shared
	// rayon pool; the file write and the single-writer store publish still run
	// in the original order.
	let (Text, Rows) = rayon::join(|| Render(&Model), || Rows(&Model));

	let Path = Dir.join("ConfigurationModel.rs");

	Hosted::File::WriteChanged::Fn(&Path, &Text).map_err(|Why| {
		format!("configuration model write {}: {Why}", Path.display())
	})?;

	let _ = Hosted::Scan::Cache::Invalidate_Any(&Path);

	Store::Derived::Publish::Fn(StorePath, &Rows)?;

	Ok(1)
}

/// Refuse any error finding and any stale committed artifact.
pub fn Check(Contributions:&Value, Committed:&str) -> Result<(), String> {
	let Model = Derive(Contributions)?;

	if let Some(Error) =
		Model.Findings.iter().find(|Each| Each.Severity == "Error")
	{
		return Err(format!(
			"configuration model finding {}: {}",
			Error.Code, Error.Message
		));
	}

	if let Some(Finding) = Hosted::Derivation::Drift::Verify_Text(
		Artifact_Path,
		Committed,
		&Render(&Model),
		"Rest Fact",
	) {
		return Err(Finding.Detail);
	}

	Ok(())
}

#[cfg(test)]
mod Tests {
	use super::*;

	fn Sample() -> Value {
		serde_json::json!({
				"ConfigurationKeys": [
					{
						"Key": "sample.sourceOnly",
						"Line": 12,
						"Module": "src/sample.ts",
						"Symbol": "SampleSettingId",
						"Type": "boolean"
					}
				],
			"Extensions": [
				{
					"ConfigurationDefaults": [],
					"Configurations": [
						{
							"Default": "hello",
							"Description": "Sample setting",
							"Enum": ["a", "b"],
							"Key": "editor.sample",
							"Scope": "resource",
							"Type": "string"
						}
					],
					"ID": "publisher.sample"
				}
			],
			"Schema": "Land.VSCodeContributions/1"
		})
	}

	#[test]
	fn Rows_Validate_And_Round_Trip_Through_Codec() {
		let Model = Derive(&Sample()).expect("derive configuration model");

		let Rows = Rows(&Model);

		assert_eq!(Rows.len(), 2);

		assert!(Rows.iter().all(|Row| {
			Row.Kind == Store::Derived::Kind::Enum::ConfigurationModel
		}));

		let Manifest = Rows
			.iter()
			.find(|Row| Row.Key == "editor.sample")
			.expect("manifest setting row");

		Manifest.Validate().expect("valid manifest row");

		assert!(Manifest.Source_Digest == Model.Digest);

		let Column = |Name:&str| {
			Manifest
				.Values
				.iter()
				.find(|Each| Each.Name == Name)
				.map(|Each| Each.Value.clone())
		};

		assert_eq!(
			Column("Type"),
			Some(Store::Derived::Value::Enum::Text("string".into()))
		);

		assert_eq!(
			Column("Default"),
			Some(Store::Derived::Value::Enum::Text("hello".into()))
		);

		assert_eq!(
			Column("Scope"),
			Some(Store::Derived::Value::Enum::TextList(vec![
				"resource".into()
			]))
		);

		assert_eq!(
			Column("Owner"),
			Some(Store::Derived::Value::Enum::Text("publisher.sample".into()))
		);

		for Row in &Rows {
			Row.Validate().expect("valid configuration model row");

			let Bytes = Store::Derived::Codec::Encode(Row).expect("encode row");

			assert_eq!(
				&Store::Derived::Codec::Decode(&Bytes).expect("decode row"),
				Row
			);
		}

			assert!(
				Rows.iter()
					.find(|Row| Row.Key == "sample.sourceOnly")
				.expect("source-only setting row")
				.Values
				.iter()
				.any(|Each| {
					Each.Name == "HasDefault"
						&& Each.Value
							== Store::Derived::Value::Enum::Flag(false)
					})
			);

			let Source = Rows
				.iter()
				.find(|Row| Row.Key == "sample.sourceOnly")
				.expect("source-only setting row");

			assert!(Source.Values.iter().any(|Each| {
				Each.Name == "Symbol"
					&& Each.Value
						== Store::Derived::Value::Enum::Text(
							"SampleSettingId".into(),
						)
			}));

			let Model = Derive(&Sample()).expect("derive configuration model");

			assert!(Model.Properties.iter().any(|Each| {
				Each.Key == "sample.sourceOnly"
					&& Each.Symbol == "SampleSettingId"
			}));

			let Rendered = Render(&Model);

			assert!(Rendered.contains("pub Symbol:&'static str"));

			assert!(Rendered.contains("pub fn Find_By_Symbol("));

			assert!(Rendered.contains("pub fn Resolve_Setting("));
		}

	#[test]
	fn Publish_To_Replaces_The_ConfigurationModel_Kind() {
		let Model = Derive(&Sample()).expect("derive configuration model");

		let Path = std::env::temp_dir().join(format!(
			"land-configuration-model-derived-{}.redb",
			std::process::id()
		));

		let _ = std::fs::remove_file(&Path);

		assert_eq!(
			Publish_To(&Path, &Model).expect("publish configuration model"),
			2
		);

		let Read = Store::Derived::Read::Fn(
			&Path,
			Store::Derived::Kind::Enum::ConfigurationModel,
		)
		.expect("read configuration model rows");

		assert_eq!(Read.len(), 2);

		assert!(Read.iter().any(|Row| Row.Key == "editor.sample"));

		let _ = std::fs::remove_file(&Path);
	}

	#[test]
	fn Fact_Stage_Writes_Projection_And_Publishes_Rows() {
		let Fact = include_str!("../../../CLI/Run/Inspect/Fact.rs");

		assert!(Fact.contains("ConfigurationModel::Write("));

		assert!(Fact.contains("std::path::Path::new(&Store)"));

		let Own = include_str!("ConfigurationModel.rs");

		assert!(Own.contains(concat!(
			"Store::Derived::Publish::Fn(",
			"StorePath, &Rows)"
		)));

		assert!(Own.contains(concat!(
			"Store::Derived::Kind::Enum::",
			"ConfigurationModel"
		)));

		assert!(!Own.contains(concat!("ConfigurationModel", ".json")));
	}

	#[test]
	fn Parallel_Render_And_Rows_Match_Sequential() {
		let Model = Derive(&Sample()).expect("derive configuration model");

		let Sequential = (Render(&Model), Rows(&Model));

		let Concurrent:Vec<(String, Vec<Store::Derived::Row::Type>)> =
			std::thread::scope(|Scope| {
				let Handles:Vec<_> = (0..4)
					.map(|_| {
						Scope.spawn(|| {
							rayon::join(
								|| Render(&Model),
								|| Rows(&Model),
							)
						})
					})
					.collect();

				Handles
					.into_iter()
					.map(|Handle| Handle.join().expect("render worker"))
					.collect()
			});

		for Each in Concurrent {
			assert_eq!(
				Each, Sequential,
				"parallel render text and rows equal the sequential pass"
			);
		}
	}
}

use std::{fmt::Write as _, path::Path};

use bbtree::unsync::{BBTreeMap, BBTreeSet};
use serde_json::Value;
