//! # Fact::Upstream::Contribution::ConfigurationModel: one typed configuration model from the contribution fact
//!
//! ## Contract
//!
//! - `Derive(&Value) -> Result<Model, String>`: folds the `Configurations`,
//!   `ConfigurationDefaults` and `ConfigurationKeys` rows of the
//!   `Land.VSCodeContributions/1` fact into one key-sorted model carrying each
//!   key's type, default (canonical JSON text), scope, description, enum
//!   (canonical JSON texts), declaring extension, resolved upstream symbol and
//!   provenance. Source rows whose resolved symbol is classified unsupported by
//!   `Fact::Upstream::Compatibility` are skipped rather than failing.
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
//!   const builders, plus `Find`/`Find_By_Symbol`/`Resolve_Setting` helpers
//!   keyed by the derived key or upstream symbol. The artifact is composed as
//!   `quote!` tokens over `Hosted::Code::{Literal,Pool}` pools and columns and
//!   rendered through `Hosted::Code::Try_Pretty`; the provenance line comes
//!   from `Hosted::Provenance::Line`, never manual string emission.
//! - `Rows(&Model) -> Vec<Store::Derived::Row::DerivedRowType>`: projects every
//!   configuration key into one typed `Kind::ConfigurationModel` row (key =
//!   setting; columns `Type`, `Default`, `HasDefault`, `Scope` (text list),
//!   `Description`, `Owner`, `Enum`, `Source`, `Symbol`, `Module`, `Line`;
//!   provenance `Rest.Fact.Upstream.Contribution.ConfigurationModel`, source
//!   digest = `Model.Digest`).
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
//!   module, line and the resolved upstream symbol expression; defaults, scopes
//!   and enums for source-only keys stay `None`/empty and are reported as
//!   `SchemaIncomplete` warnings until the source scan captures their object
//!   literals.
//! - `configurationDefaults` rows are language-scoped defaults (`[css]`,
//!   `[scss]`, ...) projected verbatim; Mountain owns the runtime merge.
//! - The `ConfigurationModel` rows cover the configuration keys (`PROPERTIES`);
//!   language-scoped `configurationDefaults` stay in the typed Rust projection.

/// Schema tag of the generated Rust configuration model.
pub const Schema: &str = "Land.ConfigurationModel/1";

/// Repository-relative path of the generated Rust artifact.
pub const Artifact_Path: &str =
	"Element/Mountain/Configuration/Generated/ConfigurationModel.rs";

/// Repository-relative path of the shared knowledge store whose typed
/// `Store::Upstream::Contribution*` rows the model reads.
pub const Contribution_Path: &str = Common::Profile::Layout::Build::StoreFile::Const;

/// Provenance stamped into every `Kind::ConfigurationModel` derived row.
pub const Derived_Provenance: &str =
	"Rest.Fact.Upstream.Contribution.ConfigurationModel";

/// One configuration key in the typed model.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Property {
	pub Key: String,

	pub Type: String,

	/// Canonical JSON text of the manifest `default`; `None` when absent.
	pub Default: Option<String>,

	pub Scope: String,

	pub Description: String,

	/// Canonical JSON texts of the manifest `enum` values.
	pub Enum: Vec<String>,

	/// Declaring extension id, or `"source"` for source-declared keys.
	pub Extension: String,

	/// `"manifest"` or `"source"`.
	pub Source: String,

	/// The resolved upstream constant expression when the key was computed
	/// from one; empty for a literal key or manifest row.
	pub Symbol: String,

	pub Module: String,

	pub Line: u64,
}

/// One `contributes.configurationDefaults` entry.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct DefaultRow {
	pub Key: String,

	/// Canonical JSON text of the default value.
	pub Value: String,

	pub Extension: String,
}

/// One drift or exhaustiveness finding.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Finding {
	pub Severity: String,

	pub Code: String,

	pub Message: String,

	pub Subject: Option<String>,
}

/// The typed configuration model.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Model {
	pub Schema: String,

	pub Digest: String,

	pub Properties: Vec<Property>,

	pub Defaults: Vec<DefaultRow>,

	/// Number of distinct manifest-declared property keys read from the fact.
	pub ManifestProperties: usize,

	/// Number of `configurationDefaults` rows read from the fact.
	pub ManifestDefaults: usize,

	/// Number of source-declared configuration keys read from the fact.
	pub SourceKeys: usize,

	pub Findings: Vec<Finding>,
}

fn Text(Value: &Value, Key: &str) -> String {
	Value.get(Key).and_then(Value::as_str).unwrap_or("").to_string()
}

fn JSON_Text(Value: &Value) -> String {
	serde_json::to_string(Value).unwrap_or_else(|_| String::from("null"))
}

fn Push(
	Findings: &mut Vec<Finding>,

	Severity: &str,

	Code: &str,

	Message: String,

	Subject: Option<String>,
) {
	Findings.push(Finding {
		Severity: Severity.to_string(),

		Code: Code.to_string(),

		Message,

		Subject,
	});
}

/// Fold the contribution fact into the typed configuration model.
pub fn Derive(Contributions: &Value) -> Result<Model, String> {
	let Fact_Schema = Text(Contributions, "Schema");

	if Fact_Schema != "Land.VSCodeContributions/1" {
		return Err(format!(
			"configuration model fact has schema `{Fact_Schema}`, expected `Land.VSCodeContributions/1`; run `Rest Fact`"
		));
	}

	let mut Properties: BBTreeMap<String, Property> = BBTreeMap::new();

	let mut Manifest_Keys: BBTreeSet<String> = BBTreeSet::new();

	let mut Defaults: Vec<DefaultRow> = Vec::new();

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

			let Enum: Vec<String> = Row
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

					Type: Text(Row, "Type"),

					Default: Row.get("Default").map(JSON_Text),

					Scope: Text(Row, "Scope"),

					Description,

					Enum,

					Extension: ID.clone(),

					Source: String::from("manifest"),

					Symbol: String::new(),

					Module: String::new(),

					Line: 0,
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

				Value: Row
					.get("Value")
					.map(JSON_Text)
					.unwrap_or_else(|| String::from("null")),

				Extension: ID.clone(),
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
			) {
			continue;
		}

		if Properties.contains_key(&Key) {
			continue;
		}

		Properties.insert(
			Key.clone(),
			Property {
				Key,

				Type: Text(Row, "Type"),

				Default: None,

				Scope: String::new(),

				Description: String::new(),

				Enum: Vec::new(),

				Extension: String::from("source"),

				Source: String::from("source"),

				Symbol,

				Module: Text(Row, "Module"),

				Line: Row.get("Line").and_then(Value::as_u64).unwrap_or(0),
			},
		);
	}

	Defaults.sort_by(|A, B| {
		A.Key.cmp(&B.Key).then_with(|| A.Extension.cmp(&B.Extension))
	});

	let mut Model = Model {
		Schema: String::from(Schema),

		Digest: String::new(),

		Properties: Properties.into_values().collect(),

		Defaults,

		ManifestProperties: Manifest_Keys.len(),

		ManifestDefaults,

		SourceKeys,

		Findings: Vec::new(),
	};

	Model.Findings = Findings(&Model);

	Model.Digest = Hosted::Digest::Bytes::Fn(Canonical(&Model).as_bytes());

	Ok(Model)
}

/// Compute the drift and exhaustiveness findings of a model.
pub fn Findings(Model: &Model) -> Vec<Finding> {
	let mut Out: Vec<Finding> = Vec::new();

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

	let Severity_Enum: Vec<String> = ["ignore", "warning", "error"]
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

	let CSS_Defaults: Vec<&DefaultRow> = Model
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
pub fn Canonical(Model: &Model) -> String {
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
			Hosted::Escape::Record::Fn(&Row.Description),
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

/// Quote one Rust string literal through the canonical literal owner.
fn Rust_Literal(Value: &str) -> syn::LitStr {
	syn::parse_str::<syn::LitStr>(&Hosted::Code::Literal::Fn(Value))
		.expect("Hosted::Code::Literal produces one Rust string literal")
}

/// Parse one unsigned count into a Rust literal token.
fn Unsigned_Literal(Value: usize) -> syn::LitInt {
	syn::parse_str::<syn::LitInt>(&Value.to_string())
		.expect("unsigned count parses as one Rust literal")
}

/// Intern one small-pool string and return its `u8` index.
fn Byte_Index(Pool: &mut Hosted::Code::Pool::Pool, Value: &str) -> u8 {
	let Index = Pool.Intern(Value);

	u8::try_from(Index)
		.expect("configuration model small pool exceeds u8::MAX entries")
}

/// Render the provenance and contract header comment lines.
fn Header(Model: &Model) -> String {
	let Producer = format!(
		"Rest Fact from {} (Store::Upstream::Contribution* rows)",
		Contribution_Path
	);

	[
		String::from("//! # Generated::ConfigurationModel: the typed configuration model from the contribution fact"),

		String::from("//!"),

		String::from("//! ## Contract"),

		String::from("//!"),

		String::from("//! - `PROPERTIES`: one row per configuration key declared by a built-in extension manifest or by TypeScript source, sorted by key."),

		String::from("//! - `DEFAULTS`: one row per `contributes.configurationDefaults` entry, sorted by key then extension."),

		String::from("//! - `DIGEST`: SHA-256 of the canonical model text (`Canonical` in the generator)."),

		String::from("//! - `MUST NOT` be edited by hand."),

		String::from("//!"),

		String::from("//! ## Limits"),

		String::from("//!"),

		String::from("//! - Only as current as the last `Rest Inspect Fact` run; `Check` refuses stale committed bytes."),

		String::from("//! - Source-only keys (`Source` = `source`) carry `Default` `None` and empty `Scope` and `Enum`."),

		String::from("//! - `PROPERTIES` covers configuration keys only; language-scoped `configurationDefaults` are projected into `DEFAULTS` and merged by Mountain."),

		Hosted::Provenance::Line::Fn(&Producer),

		format!("// Schema: {}", Model.Schema),

		format!(
			"// Source: {} (Store::Upstream::Contribution* rows; Land.VSCodeContributions/1)",

			Contribution_Path
		),

		String::from("// Regenerate: cargo run -q -p Rest -- Inspect Fact"),

		String::new(),
	]
	.join("\n")
}

/// Render the generated Rust configuration model.
pub fn Render(Model: &Model) -> String {
	let Property_Count = Unsigned_Literal(Model.Properties.len());

	let Default_Count = Unsigned_Literal(Model.Defaults.len());

	let mut Description_Pool = Hosted::Code::Pool::Pool::Empty();

	let mut Description_Column: Vec<u16> = Vec::new();

	let mut Default_Pool = Hosted::Code::Pool::Pool::New();

	let mut Default_Column: Vec<u16> = Vec::new();

	let mut Enum_Pool = Hosted::Code::Pool::Pool::Empty();

	let mut Enum_Item_Column: Vec<u16> = Vec::new();

	let mut Enum_Start: Vec<u16> = Vec::new();

	let mut Type_Pool = Hosted::Code::Pool::Pool::Empty();

	let mut Type_Column: Vec<u8> = Vec::new();

	let mut Scope_Pool = Hosted::Code::Pool::Pool::Empty();

	let mut Scope_Column: Vec<u8> = Vec::new();

	let mut Extension_Pool = Hosted::Code::Pool::Pool::Empty();

	let mut Extension_Column: Vec<u8> = Vec::new();

	let mut Source_Pool = Hosted::Code::Pool::Pool::Empty();

	let mut Source_Column: Vec<u8> = Vec::new();

	let mut Symbol_Pool = Hosted::Code::Pool::Pool::Empty();

	let mut Symbol_Column: Vec<u16> = Vec::new();

	for Row in &Model.Properties {
		Description_Column.push(Description_Pool.Intern(&Row.Description));

		Default_Column.push(match &Row.Default {
			Some(Value) => Default_Pool.Intern(Value),

			None => 0,
		});

		Enum_Start.push(Enum_Item_Column.len() as u16);

		for Value in &Row.Enum {
			Enum_Item_Column.push(Enum_Pool.Intern(Value));
		}

		Type_Column.push(Byte_Index(&mut Type_Pool, &Row.Type));

		Scope_Column.push(Byte_Index(&mut Scope_Pool, &Row.Scope));

		Extension_Column.push(Byte_Index(&mut Extension_Pool, &Row.Extension));

		Source_Column.push(Byte_Index(&mut Source_Pool, &Row.Source));

		Symbol_Column.push(Symbol_Pool.Intern(&Row.Symbol));
	}

	Enum_Start.push(Enum_Item_Column.len() as u16);

	let mut Default_Key_Pool = Hosted::Code::Pool::Pool::Empty();

	let mut Default_Key_Column: Vec<u16> = Vec::new();

	let mut Default_Value_Pool = Hosted::Code::Pool::Pool::Empty();

	let mut Default_Value_Column: Vec<u16> = Vec::new();

	let mut Default_Extension_Pool = Hosted::Code::Pool::Pool::Empty();

	let mut Default_Extension_Column: Vec<u16> = Vec::new();

	for Row in &Model.Defaults {
		Default_Key_Column.push(Default_Key_Pool.Intern(&Row.Key));

		Default_Value_Column.push(Default_Value_Pool.Intern(&Row.Value));

		Default_Extension_Column
			.push(Default_Extension_Pool.Intern(&Row.Extension));
	}

	let Enum_Item_Count = Unsigned_Literal(Enum_Item_Column.len());

	let Schema_Literal = Rust_Literal(&Model.Schema);

	let Digest_Literal = Rust_Literal(&Model.Digest);

	let Source_Literal = Rust_Literal(Contribution_Path);

	let Keys: Vec<syn::LitStr> =
		Model.Properties.iter().map(|Row| Rust_Literal(&Row.Key)).collect();

	let Property_Description_Strings =
		Description_Pool.Render_Strings("PROPERTY_DESCRIPTION_STRINGS");

	let Property_Description = Hosted::Code::Pool::Pool::Render_Column_u16(
		"PROPERTY_DESCRIPTION",
		&Description_Column,
	);

	let Property_Default_Strings =
		Default_Pool.Render_Strings("PROPERTY_DEFAULT_STRINGS");

	let Property_Default = Hosted::Code::Pool::Pool::Render_Column_u16(
		"PROPERTY_DEFAULT",
		&Default_Column,
	);

	let Property_Enum_Strings =
		Enum_Pool.Render_Strings("PROPERTY_ENUM_STRINGS");

	let Property_Enum_Item = Hosted::Code::Pool::Pool::Render_Column_u16(
		"PROPERTY_ENUM_ITEM",
		&Enum_Item_Column,
	);

	let Property_Enum_Start = Hosted::Code::Pool::Pool::Render_Column_u16(
		"PROPERTY_ENUM_START",
		&Enum_Start,
	);

	let Property_Type_Strings =
		Type_Pool.Render_Strings("PROPERTY_TYPE_STRINGS");

	let Property_Type = Hosted::Code::Pool::Pool::Render_Column_u8(
		"PROPERTY_TYPE",
		&Type_Column,
	);

	let Property_Scope_Strings =
		Scope_Pool.Render_Strings("PROPERTY_SCOPE_STRINGS");

	let Property_Scope = Hosted::Code::Pool::Pool::Render_Column_u8(
		"PROPERTY_SCOPE",
		&Scope_Column,
	);

	let Property_Extension_Strings =
		Extension_Pool.Render_Strings("PROPERTY_EXTENSION_STRINGS");

	let Property_Extension = Hosted::Code::Pool::Pool::Render_Column_u8(
		"PROPERTY_EXTENSION",
		&Extension_Column,
	);

	let Property_Source_Strings =
		Source_Pool.Render_Strings("PROPERTY_SOURCE_STRINGS");

	let Property_Source = Hosted::Code::Pool::Pool::Render_Column_u8(
		"PROPERTY_SOURCE",
		&Source_Column,
	);

	let Property_Symbol_Strings =
		Symbol_Pool.Render_Strings("PROPERTY_SYMBOL_STRINGS");

	let Property_Symbol = Hosted::Code::Pool::Pool::Render_Column_u16(
		"PROPERTY_SYMBOL",
		&Symbol_Column,
	);

	let Default_Key_Strings =
		Default_Key_Pool.Render_Strings("DEFAULT_KEY_STRINGS");

	let Default_Key = Hosted::Code::Pool::Pool::Render_Column_u16(
		"DEFAULT_KEY",
		&Default_Key_Column,
	);

	let Default_Value_Strings =
		Default_Value_Pool.Render_Strings("DEFAULT_VALUE_STRINGS");

	let Default_Value = Hosted::Code::Pool::Pool::Render_Column_u16(
		"DEFAULT_VALUE",
		&Default_Value_Column,
	);

	let Default_Extension_Strings =
		Default_Extension_Pool.Render_Strings("DEFAULT_EXTENSION_STRINGS");

	let Default_Extension = Hosted::Code::Pool::Pool::Render_Column_u16(
		"DEFAULT_EXTENSION",
		&Default_Extension_Column,
	);

	let Tokens = quote! {
		/// Schema tag of the generated configuration model.
		pub const SCHEMA:&str = #Schema_Literal;

		/// SHA-256 of the canonical typed configuration model.
		pub const DIGEST:&str = #Digest_Literal;

		/// Repository-relative path of the shared knowledge store holding the contribution rows.
		pub const SOURCE:&str = #Source_Literal;

		/// Number of configuration keys in `PROPERTIES`.
		pub const PROPERTY_COUNT:usize = #Property_Count;

		/// Number of `configurationDefaults` rows in `DEFAULTS`.
		pub const DEFAULT_COUNT:usize = #Default_Count;

		/// One configuration key in the typed model.
		#[derive(Clone, Copy, Debug, PartialEq, Eq)]
		pub struct Property {
			pub Key:&'static str,

			pub Type:&'static str,

			pub Default:Option<&'static str>,

			pub Scope:&'static str,

			pub Description:&'static str,

			pub Enum:&'static [&'static str],

			pub Extension:&'static str,

			pub Source:&'static str,

			pub Symbol:&'static str,
		}

		/// Packed configuration column PROPERTY_KEYS.
		const PROPERTY_KEYS:&[&'static str] = &[ #(#Keys),* ];

		#Property_Description_Strings
		#Property_Description
		#Property_Default_Strings
		#Property_Default
		#Property_Enum_Strings
		#Property_Enum_Item
		#Property_Enum_Start
		#Property_Type_Strings
		#Property_Type
		#Property_Scope_Strings
		#Property_Scope
		#Property_Extension_Strings
		#Property_Extension
		#Property_Source_Strings
		#Property_Source
		#Property_Symbol_Strings
		#Property_Symbol

		const fn Text(Pool:&[&'static str], Column:&[u16], Index:usize) -> &'static str {
			Pool[Column[Index] as usize]
		}

		const fn Option_Text(Pool:&[&'static str], Column:&[u16], Index:usize) -> Option<&'static str> {
			if Column[Index] == 0 {
				None
			} else {
				Some(Pool[Column[Index] as usize])
			}
		}

		const fn Build_Enum_Items() -> [&'static str; #Enum_Item_Count] {
			let mut Out:[&'static str; #Enum_Item_Count] = [""; #Enum_Item_Count];

			let mut Index = 0usize;

			while Index < #Enum_Item_Count {
				Out[Index] = PROPERTY_ENUM_STRINGS[PROPERTY_ENUM_ITEM[Index] as usize];

				Index += 1;
			}

			Out
		}

		/// Packed configuration column PROPERTY_ENUM_ITEMS.
		const PROPERTY_ENUM_ITEMS:&[&'static str] = &Build_Enum_Items();

		const fn Enum_Slice(Index:usize) -> &'static [&'static str] {
			let Start = PROPERTY_ENUM_START[Index] as usize;

			let End = PROPERTY_ENUM_START[Index + 1] as usize;

			PROPERTY_ENUM_ITEMS.split_at(Start).1.split_at(End - Start).0
		}

		const fn Build_Properties() -> [Property; #Property_Count] {
			let mut Rows:[Property; #Property_Count] = [Property {
				Key:"",

				Type:"",

				Default:None,

				Scope:"",

				Description:"",

				Enum:&[],

				Extension:"",

				Source:"",

				Symbol:"",
			}; #Property_Count];

			let mut Index = 0usize;

			while Index < #Property_Count {
				Rows[Index] = Property {
					Key:PROPERTY_KEYS[Index],

					Type:PROPERTY_TYPE_STRINGS[PROPERTY_TYPE[Index] as usize],

					Default:Option_Text(PROPERTY_DEFAULT_STRINGS, PROPERTY_DEFAULT, Index),

					Scope:PROPERTY_SCOPE_STRINGS[PROPERTY_SCOPE[Index] as usize],

					Description:Text(PROPERTY_DESCRIPTION_STRINGS, PROPERTY_DESCRIPTION, Index),

					Enum:Enum_Slice(Index),

					Extension:PROPERTY_EXTENSION_STRINGS[PROPERTY_EXTENSION[Index] as usize],

					Source:PROPERTY_SOURCE_STRINGS[PROPERTY_SOURCE[Index] as usize],

					Symbol:Text(PROPERTY_SYMBOL_STRINGS, PROPERTY_SYMBOL, Index),
				};

				Index += 1;
			}

			Rows
		}

		/// Configuration keys sorted by key.
		pub const PROPERTIES:&[Property] = &Build_Properties();

		/// Finds one configuration property row by exact key.
		pub fn Find(Key:&str) -> Option<&'static Property> {
			PROPERTIES.binary_search_by(|Row| Row.Key.cmp(Key)).ok().map(|Index| &PROPERTIES[Index])
		}

		/// Finds one configuration property row by resolved upstream symbol.
		pub fn Find_By_Symbol(Symbol:&str) -> Option<&'static Property> {
			if Symbol.is_empty() {
				return None;
			}

			let mut Found:Option<&'static Property> = None;

			let mut Index = 0usize;

			while Index < PROPERTIES.len() {
				let Row = &PROPERTIES[Index];

				if Row.Symbol == Symbol {
					match Found {
						Some(Existing) if Existing.Key != Row.Key => return None,

						_ => Found = Some(Row),
					}
				}

				Index += 1;
			}

			Found
		}

		/// Typed projection of `Fact::Upstream::Compatibility::Decision` for an upstream setting symbol.
		#[derive(Clone, Copy, Debug, PartialEq, Eq)]
		pub enum Setting_Decision {
			/// The selected upstream version declares the setting; value is the derived key.
			Supported(&'static str),

			/// The selected upstream version lacks or renames the symbol; callers skip injection.
			Unsupported(&'static str),
		}

		/// Resolves an upstream configuration-setting symbol against this generated model.
		pub fn Resolve_Setting(Symbol:&str) -> Setting_Decision {
			match Find_By_Symbol(Symbol) {
				Some(Row) => Setting_Decision::Supported(Row.Key),

				None => Setting_Decision::Unsupported("configuration setting symbol is absent or renamed in this upstream version"),
			}
		}

		/// One `contributes.configurationDefaults` entry.
		#[derive(Clone, Copy, Debug, PartialEq, Eq)]
		pub struct DefaultRow {
			pub Key:&'static str,

			pub Value:&'static str,

			pub Extension:&'static str,
		}

		#Default_Key_Strings
		#Default_Key
		#Default_Value_Strings
		#Default_Value
		#Default_Extension_Strings
		#Default_Extension

		const fn Build_Defaults() -> [DefaultRow; #Default_Count] {
			let mut Rows:[DefaultRow; #Default_Count] = [DefaultRow {
				Key:"",

				Value:"",

				Extension:"",
			}; #Default_Count];

			let mut Index = 0usize;

			while Index < #Default_Count {
				Rows[Index] = DefaultRow {
					Key:Text(DEFAULT_KEY_STRINGS, DEFAULT_KEY, Index),

					Value:Text(DEFAULT_VALUE_STRINGS, DEFAULT_VALUE, Index),

					Extension:Text(DEFAULT_EXTENSION_STRINGS, DEFAULT_EXTENSION, Index),
				};

				Index += 1;
			}

			Rows
		}

		/// `configurationDefaults` rows sorted by key then extension.
		pub const DEFAULTS:&[DefaultRow] = &Build_Defaults();
	};

	let Body = Hosted::Code::Try_Pretty::Fn(Tokens)
		.expect("configuration model renders one Rust file");

	format!("{}\n{}", Header(Model), Body)
}

/// One typed column for a derived ConfigurationModel row.
fn Column(
	Name: &str,

	Value: Store::Derived::Value::DerivedValueEnum,
) -> Store::Derived::Column::DerivedColumn {
	Store::Derived::Column::DerivedColumn { Name: Name.to_string(), Value }
}

/// Split a manifest scope string into the typed scope list.
fn Scope_List(Scope: &str) -> Vec<String> {
	Scope
		.split(',')
		.map(str::trim)
		.filter(|Each| !Each.is_empty())
		.map(str::to_string)
		.collect()
}

/// Build the typed `Derived::ConfigurationModel` rows for the redb store.
pub fn Rows(Model: &Model) -> Vec<Store::Derived::Row::DerivedRowType> {
	Model
		.Properties
		.iter()
		.map(|Property| {
			let Values = vec![
				Column(
					"Type",
					Store::Derived::Value::DerivedValueEnum::Text(
						Property.Type.clone(),
					),
				),
				Column(
					"Default",
					Store::Derived::Value::DerivedValueEnum::Text(
						Property.Default.clone().unwrap_or_default(),
					),
				),
				Column(
					"HasDefault",
					Store::Derived::Value::DerivedValueEnum::Flag(
						Property.Default.is_some(),
					),
				),
				Column(
					"Scope",
					Store::Derived::Value::DerivedValueEnum::TextList(
						Scope_List(&Property.Scope),
					),
				),
				Column(
					"Description",
					Store::Derived::Value::DerivedValueEnum::Text(
						Property.Description.clone(),
					),
				),
				Column(
					"Owner",
					Store::Derived::Value::DerivedValueEnum::Text(
						Property.Extension.clone(),
					),
				),
				Column(
					"Enum",
					Store::Derived::Value::DerivedValueEnum::TextList(
						Property.Enum.clone(),
					),
				),
				Column(
					"Source",
					Store::Derived::Value::DerivedValueEnum::Text(
						Property.Source.clone(),
					),
				),
				Column(
					"Symbol",
					Store::Derived::Value::DerivedValueEnum::Text(
						Property.Symbol.clone(),
					),
				),
				Column(
					"Module",
					Store::Derived::Value::DerivedValueEnum::Text(
						Property.Module.clone(),
					),
				),
				Column(
					"Line",
					Store::Derived::Value::DerivedValueEnum::Unsigned(
						Property.Line,
					),
				),
			];

			Store::Derived::Row::DerivedRowType {
				Kind: Store::Derived::Kind::DerivedKindEnum::ConfigurationModel,

				Key: Property.Key.clone(),

				Values,

				Provenance: Derived_Provenance.to_string(),

				Source_Digest: Model.Digest.clone(),
			}
		})
		.collect()
}

/// Publish typed ConfigurationModel rows to an explicit store path.
pub fn Publish_To(StorePath: &Path, Model: &Model) -> Result<usize, String> {
	let Rows = Rows(Model);

	Store::Derived::Publish::Fn(StorePath, &Rows)
}

/// Write `ConfigurationModel.rs` into `Dir` when its bytes changed and publish
/// the typed rows into `StorePath` (`Target/Knowledge.redb`).
pub fn Write(
	Dir: &Path,

	StorePath: &Path,

	Contributions: &Value,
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

	Hosted::File::Writes::WriteChanged::Fn(&Path, &Text).map_err(|Why| {
		format!("configuration model write {}: {Why}", Path.display())
	})?;

	let _ = Hosted::Scan::Cache::Invalidate_Any(&Path);

	Store::Derived::Publish::Fn(StorePath, &Rows)?;

	Ok(1)
}

/// Refuse any error finding and any stale committed artifact.
pub fn Check(Contributions: &Value, Committed: &str) -> Result<(), String> {
	let Model = Derive(Contributions)?;

	if let Some(Error) =
		Model.Findings.iter().find(|Each| Each.Severity == "Error")
	{
		return Err(format!(
			"configuration model finding {}: {}",
			Error.Code, Error.Message
		));
	}

	if let Some(Finding) = Hosted::Derivation::Drift::Artifact::Verify_Text::Fn(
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
			Row.Kind
				== Store::Derived::Kind::DerivedKindEnum::ConfigurationModel
		}));

		let Manifest = Rows
			.iter()
			.find(|Row| Row.Key == "editor.sample")
			.expect("manifest setting row");

		Manifest.Validate().expect("valid manifest row");

		assert!(Manifest.Source_Digest == Model.Digest);

		let Column = |Name: &str| {
			Manifest
				.Values
				.iter()
				.find(|Each| Each.Name == Name)
				.map(|Each| Each.Value.clone())
		};

		assert_eq!(
			Column("Type"),
			Some(Store::Derived::Value::DerivedValueEnum::Text(
				"string".into()
			))
		);

		assert_eq!(
			Column("Default"),
			Some(Store::Derived::Value::DerivedValueEnum::Text("hello".into()))
		);

		assert_eq!(
			Column("Scope"),
			Some(Store::Derived::Value::DerivedValueEnum::TextList(vec![
				"resource".into()
			]))
		);

		assert_eq!(
			Column("Owner"),
			Some(Store::Derived::Value::DerivedValueEnum::Text(
				"publisher.sample".into()
			))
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
							== Store::Derived::Value::DerivedValueEnum::Flag(
								false,
							)
				})
		);

		let Source = Rows
			.iter()
			.find(|Row| Row.Key == "sample.sourceOnly")
			.expect("source-only setting row");

		assert!(Source.Values.iter().any(|Each| {
			Each.Name == "Symbol"
				&& Each.Value
					== Store::Derived::Value::DerivedValueEnum::Text(
						"SampleSettingId".into(),
					)
		}));

		let Model = Derive(&Sample()).expect("derive configuration model");

		assert!(Model.Properties.iter().any(|Each| {
			Each.Key == "sample.sourceOnly" && Each.Symbol == "SampleSettingId"
		}));

		let Rendered = Render(&Model);

		assert!(Rendered.contains("pub Symbol: &'static str"));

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
			Store::Derived::Kind::DerivedKindEnum::ConfigurationModel,
		)
		.expect("read configuration model rows");

		assert_eq!(Read.len(), 2);

		assert!(Read.iter().any(|Row| Row.Key == "editor.sample"));

		let _ = std::fs::remove_file(&Path);
	}

	#[test]
	fn Parallel_Render_And_Rows_Match_Sequential() {
		let Model = Derive(&Sample()).expect("derive configuration model");

		let Sequential = (Render(&Model), Rows(&Model));

		let Concurrent: Vec<(
			String,
			Vec<Store::Derived::Row::DerivedRowType>,
		)> = std::thread::scope(|Scope| {
			let Handles: Vec<_> = (0..4)
				.map(|_| {
					Scope.spawn(|| {
						rayon::join(|| Render(&Model), || Rows(&Model))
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
use quote::quote;
use serde_json::Value;
