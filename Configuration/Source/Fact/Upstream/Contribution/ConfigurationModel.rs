//! # Fact::Upstream::Contribution::ConfigurationModel: one typed configuration model from the contribution fact
//!
//! ## Contract
//!
//! - `Derive(&Value) -> Result<Model, String>`: folds the `Configurations`,
//!   `ConfigurationDefaults` and `ConfigurationKeys` rows of the
//!   `Land.VSCodeContributions/1` fact into one key-sorted model carrying each
//!   key's type, default (canonical JSON text), scope, description, enum
//!   (canonical JSON texts), declaring extension and provenance.
//! - `Findings(&Model) -> Vec<Finding>`: the drift and exhaustiveness check.
//!   `Error` findings fail the generator: manifest rows that did not reach the
//!   model, missing or wrong CSS lint defaults/enums/scopes, missing CSS
//!   `configurationDefaults`, missing extension-settings anchors. `Warning`
//!   findings are advisory: properties with no default and keys declared only
//!   in TypeScript source (default/scope/enum not captured by the source scan).
//! - `Canonical(&Model) -> String`: deterministic text hashed into `Digest`.
//! - `Render(&Model) -> String`: emits one Rust artifact with a provenance
//!   header, schema tag, digest and `'static` tables (`PROPERTIES`,
//!   `DEFAULTS`).
//! - `Rows(&Model) -> Vec<Store::Derived::Row::Type>`: projects every
//!   configuration key into one typed `Kind::ConfigurationModel` row (key =
//!   setting; columns `Type`, `Default`, `HasDefault`, `Scope` (text list),
//!   `Description`, `Owner`, `Enum`, `Source`, `Module`, `Line`; provenance
//!   `Rest.Fact.Upstream.Contribution.ConfigurationModel`, source digest =
//!   `Model.Digest`).
//! - `Publish_To(&Path, &Model) -> Result<usize, String>`: replaces the
//!   `ConfigurationModel` table in the shared redb derived-knowledge store
//!   through `Store::Derived::Publish::Fn`.
//! - `Write(&Path, &Path, &Value) -> Result<usize, String>`: writes
//!   `ConfigurationModel.rs` into the generated configuration directory when
//!   its bytes changed and publishes the typed rows into the shared
//!   `Target/Knowledge.redb` store in the same `Rest Inspect Fact` stage;
//!   returns 1. No JSON artifact is emitted for this model.
//! - `Check(&Value, &str) -> Result<(), String>`: re-derives the model from the
//!   fact, refuses any `Error` finding and refuses a stale committed artifact.
//!
//! ## Limits
//!
//! - The source-declared key scan (`Contribution::Source`) records only key,
//!   type, module and line; defaults/scopes/enums for source-only keys stay
//!   `None`/empty and are reported as `SchemaIncomplete` warnings until the
//!   source scan captures their object literals.
//! - `configurationDefaults` rows are language-scoped defaults (`[css]`,
//!   `[scss]`, ...) projected verbatim; Mountain owns the runtime merge.
//! - The `ConfigurationModel` rows cover the configuration keys (`PROPERTIES`);
//!   language-scoped `configurationDefaults` stay in the typed Rust projection.

/// Schema tag of the generated Rust configuration model.
pub const Schema:&str = "Land.ConfigurationModel/1";

/// Repository-relative path of the generated Rust artifact, relative to the
/// Rest configuration root.
pub const Artifact_Path:&str = "Configuration/Generated/ConfigurationModel.rs";

/// Repository-relative path of the single upstream fact the model reads.
pub const Contribution_Path:&str =
	"Element/Rest/Generated/Fact/contributions.json";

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

fn Json_Text(Value:&Value) -> String {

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

	let mut Properties:BTreeMap<String, Property> = BTreeMap::new();

	let mut Manifest_Keys:BTreeSet<String> = BTreeSet::new();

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
				.map(|Items| Items.iter().map(Json_Text).collect())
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

					Default:Row.get("Default").map(Json_Text),

					Scope:Text(Row, "Scope"),

					Description,

					Enum,

					Extension:ID.clone(),

					Source:String::from("manifest"),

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
					.map(Json_Text)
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

		let Default_Ok = Row
			.Default
			.as_deref()
			.map(|Each| Severity_Enum.iter().any(|Allowed| Allowed == Each))
			.unwrap_or(false);

		if !Default_Ok {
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

			"property\t{}\t{}\t{}\t{}\t{}\t{}\t{}\t{}\t{}",

			Row.Key,

			Row.Type,

			Row.Default.as_deref().unwrap_or(""),

			Row.Scope,

			Row.Description.replace('\n', "\\n").replace('\t', "\\t"),

			Row.Enum.join(","),

			Row.Extension,

			Row.Source,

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

/// Render the generated Rust configuration model.
pub fn Render(Model:&Model) -> String {

	let mut Out = String::new();

	let _ = writeln!(
		Out,

		"// Generated by Rest Fact from Element/Rest/Generated/Fact/contributions.json; do not edit."
	);

	let _ = writeln!(Out, "// Schema: {}", Model.Schema);

	let _ = writeln!(
		Out,

		"// Source: Element/Rest/Generated/Fact/contributions.json (Land.VSCodeContributions/1)"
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

		"/// Repository-relative path of the single upstream fact.\npub const SOURCE:&str = {};",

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

		"\n/// One configuration key in the typed model.\n#[derive(Clone, Copy, Debug, PartialEq, Eq)]\npub struct Property {{\n\tpub Key:&'static str,\n\tpub Type:&'static str,\n\tpub Default:Option<&'static str>,\n\tpub Scope:&'static str,\n\tpub Description:&'static str,\n\tpub Enum:&'static [&'static str],\n\tpub Extension:&'static str,\n\tpub Source:&'static str,\n}}\n"
	);

	let _ = writeln!(
		Out,

		"/// Configuration keys sorted by key.\npub const PROPERTIES:&[Property] = &["
	);

	for Row in &Model.Properties {
		let Enum_Text = Row
			.Enum
			.iter()
			.map(|Each| Rust_Str(Each))
			.collect::<Vec<_>>()
			.join(", ");

		let _ = writeln!(
			Out,

			"\tProperty {{ Key:{}, Type:{}, Default:{}, Scope:{}, Description:{}, Enum:&[{}], Extension:{}, Source:{} }},",

			Rust_Str(&Row.Key),

			Rust_Str(&Row.Type),

			Rust_Option(&Row.Default),

			Rust_Str(&Row.Scope),

			Rust_Str(&Row.Description),

			Enum_Text,

			Rust_Str(&Row.Extension),

			Rust_Str(&Row.Source)
		);
	}

	let _ = writeln!(Out, "];\n");

	let _ = writeln!(
		Out,

		"/// One `contributes.configurationDefaults` entry.\n#[derive(Clone, Copy, Debug, PartialEq, Eq)]\npub struct DefaultRow {{\n\tpub Key:&'static str,\n\tpub Value:&'static str,\n\tpub Extension:&'static str,\n}}\n"
	);

	let _ = writeln!(
		Out,

		"/// `configurationDefaults` rows sorted by key then extension.\npub const DEFAULTS:&[DefaultRow] = &["
	);

	for Row in &Model.Defaults {
		let _ = writeln!(
			Out,

			"\tDefaultRow {{ Key:{}, Value:{}, Extension:{} }},",

			Rust_Str(&Row.Key),

			Rust_Str(&Row.Value),

			Rust_Str(&Row.Extension)
		);
	}

	let _ = writeln!(Out, "];");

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

	let Text = Render(&Model);

	std::fs::create_dir_all(Dir).map_err(|Why| {
		format!("configuration model dir {}: {Why}", Dir.display())
	})?;

	let Path = Dir.join("ConfigurationModel.rs");

	let Existing = std::fs::read_to_string(&Path).unwrap_or_default();

	if Hosted::Derivation::Drift::Verify_Text(
		Artifact_Path,

		&Existing,

		&Text,

		"Rest Fact",
	)
	.is_some()

	{
		std::fs::write(&Path, Text).map_err(|Why| {
			format!("configuration model write {}: {Why}", Path.display())
		})?;
	}

	Publish_To(StorePath, &Model)?;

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

	let Fresh = Render(&Model);

	if let Some(Finding) = Hosted::Derivation::Drift::Verify_Text(
		Artifact_Path,

		Committed,

		&Fresh,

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

			let Decoded =
				Store::Derived::Codec::Decode(&Bytes).expect("decode row");

			assert_eq!(&Decoded, Row);
		}

		let Source_Row = Rows
			.iter()
			.find(|Row| Row.Key == "sample.sourceOnly")
			.expect("source-only setting row");

		assert!(Source_Row.Values.iter().any(|Each| {
			Each.Name == "HasDefault"
				&& Each.Value == Store::Derived::Value::Enum::Flag(false)
		}));
	}

	#[test]
	fn Publish_To_Replaces_The_ConfigurationModel_Kind() {
		let Model = Derive(&Sample()).expect("derive configuration model");

		let Path = std::env::temp_dir().join(format!(
			"land-configuration-model-derived-{}.redb",

			std::process::id()
		));

		let _ = std::fs::remove_file(&Path);

		let Published =
			Publish_To(&Path, &Model).expect("publish configuration model");

		assert_eq!(Published, 2);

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
}

#[path = "../../../../Generated/ConfigurationModel.rs"]
pub mod Table;

use std::{
	collections::{BTreeMap, BTreeSet},
	fmt::Write as _,
	path::Path,
};

use serde_json::Value;
