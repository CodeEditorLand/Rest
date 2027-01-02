//! # Fact::Upstream::FeatureArea::Fn: derives the upstream feature and capability area rows
//!
//! ## Contract
//!
//! - `Fn(<Store>, <Root>) -> Result<Vec<Store::Upstream::FeatureArea::Type>,
//!   String>`: joins the upstream workbench contribution directories, the
//!   contribution fact's built-in extension rows and workbench module graph
//!   (`Store::Upstream::ContributionMeta`, `ContributionExtension`,
//!   `ContributionWorkbenchModule`), the pinned `product.json` feature keys
//!   (`builtInExtensions` pins, `defaultChatAgent`,
//!   `builtInExtensionsEnabledWithAutoUpdates`,
//!   `sessionsWindowAllowedExtensions`) and the `vscode.d.ts` namespace
//!   inventory (`Store::Upstream::VSCodeDTSSurface`) into one row per upstream
//!   feature area with a closed `Kind` (`WorkbenchArea`, `BuiltInExtension`,
//!   `ProductFeature`, `ApiNamespace`).
//! - `Write::Publish(<Store>, <Root>)` derives and publishes those rows; the
//!   side-pass runs after the contribution and `vscodeSchema` passes in the
//!   same batched transaction, so `Read` inside the pass sees their rows.
//! - `MUST` derive every row from the cited owners; no hand area or feature
//!   list is authored here.
//! - `MUST` refuse an absent contribution metadata or dts surface row, a
//!   repeated feature area id, a built-in extension count that disagrees with
//!   `ContributionMeta.Scanned` and a missing or unparsable `product.json` as
//!   `Err` naming the cause; absent input is a loud failure, never an empty
//!   taxonomy.
//! - `Capability` stays empty: Rest never invents a capability label; the
//!   Maintain `FeatureCoverage` derivation fills it from the canonical
//!   `FeatureCore` registry and policy rows.
//!
//! ## Limits
//!
//! - Upstream taxonomy only. Ownership classes, per-profile coverage cells and
//!   the generated coverage matrix are owned by `Maintain.FeatureCoverage`.

/// Owner provenance of every derived feature area row.
pub const Provenance: &str = "Rest.Fact.Upstream.FeatureArea";

/// Upstream workbench contribution directory, relative to the Editor root.
pub const Workbench_Contribution_Root: &str = "src/vs/workbench/contrib";

/// Upstream product configuration file, relative to the Editor root.
pub const Product_File: &str = "product.json";

/// Upstream extension host d.ts file, relative to the Editor root.
pub const Dts_File: &str = "src/vscode-dts/vscode.d.ts";

/// Closed feature area kinds.
pub const Kinds: &[&str] =
	&["WorkbenchArea", "BuiltInExtension", "ProductFeature", "ApiNamespace"];

/// Derive the feature area rows from the contribution facts, product.json and
/// the workbench contribution directory tree.
///
/// # Errors
///
/// Returns a message when an input owner row is absent, a row id repeats, the
/// built-in extension count disagrees with the scanned metadata or product.json
/// cannot be read.
pub fn Fn(
	Store_Path: &Path,

	Root: &Path,
) -> Result<Vec<Store::Upstream::FeatureArea::Type>, String> {
	let Editor = crate::Fact::Upstream::Identity::Resolve_Path(Root);

	let Meta: Vec<Store::Upstream::ContributionMeta::Type> =
		Store::Upstream::ContributionMeta::Read(Store_Path)
			.map_err(|Why| format!("contribution metadata: {Why}"))?;

	let Some(Meta_Row) = Meta.first() else {
		return Err(String::from(
			"contribution metadata is absent from Target/Knowledge.redb; run the Rest Inspect Fact contribution pass first",
		));
	};

	let Extensions: Vec<Store::Upstream::ContributionExtension::Type> =
		Store::Upstream::ContributionExtension::Read(Store_Path)
			.map_err(|Why| format!("contribution extensions: {Why}"))?;

	let Modules: Vec<Store::Upstream::ContributionWorkbenchModule::Type> =
		Store::Upstream::ContributionWorkbenchModule::Read(Store_Path)
			.map_err(|Why| format!("contribution workbench modules: {Why}"))?;

	let Surfaces: Vec<Store::Upstream::VSCodeDTSSurface::Type> =
		Store::Upstream::VSCodeDTSSurface::Read(Store_Path)
			.map_err(|Why| format!("vscode dts surfaces: {Why}"))?;

	if Surfaces.is_empty() {
		return Err(String::from(
			"vscode dts surface rows are absent from Target/Knowledge.redb; run the Rest Inspect Fact vscodeSchema pass first",
		));
	}

	let Product = Product_Value(&Editor)?;

	let mut Rows: Vec<Store::Upstream::FeatureArea::Type> = Vec::new();

	let mut Seen: BBTreeSet<String> = BBTreeSet::new();

	// --- workbench contribution areas ----------------------------------
	let Contribution_Directory = Editor.join(Workbench_Contribution_Root);

	let Entries =
		std::fs::read_dir(&Contribution_Directory).map_err(|Why| {
			format!(
				"workbench contributions {}: {Why}",
				Contribution_Directory.display()
			)
		})?;

	let mut Areas: Vec<String> = Entries
		.flatten()
		.filter(|Each| Each.path().is_dir())
		.filter_map(|Each| Each.file_name().to_str().map(str::to_string))
		.filter(|Name| !Name.starts_with('.'))
		.collect();

	Areas.sort();

	if Areas.is_empty() {
		return Err(format!(
			"workbench contribution directory {} holds no area",
			Contribution_Directory.display()
		));
	}

	for Area in &Areas {
		let Prefix = format!("vs/workbench/contrib/{Area}/");

		let mut Sides: BBTreeSet<String> = BBTreeSet::new();

		let mut Module_Count = 0usize;

		for Module in &Modules {
			if !Module.Module.starts_with(&Prefix) {
				continue;
			}

			Module_Count += 1;

			for Side in &Module.ReachableIn {
				Sides.insert(Side.clone());
			}
		}

		Push(
			&mut Rows,
			&mut Seen,
			Store::Upstream::FeatureArea::Type {
				ID: format!("workbench:{Area}"),

				Kind: String::from("WorkbenchArea"),

				Name: Area.clone(),

				Path: format!("{Workbench_Contribution_Root}/{Area}"),

				Module: format!("vs/workbench/contrib/{Area}"),

				Extension: String::new(),

				ReachableIn: Sides.into_iter().collect(),

				Capability: String::new(),

				Evidence: format!(
					"directory={Workbench_Contribution_Root}/{Area}; modules={Module_Count}"
				),

				Provenance: String::from(Provenance),
			},
		)?;
	}

	// --- built-in extensions (contribution manifest scan) ---------------
	let mut Builtin_Count = 0usize;

	for Extension in &Extensions {
		let Directory = match Extension.Directory.is_empty() {
			true => Extension.ID.clone(),

			false => Extension.Directory.clone(),
		};

		Push(
			&mut Rows,
			&mut Seen,
			Store::Upstream::FeatureArea::Type {
				ID: format!("extension:{Directory}"),

				Kind: String::from("BuiltInExtension"),

				Name: Directory.clone(),

				Path: format!("extensions/{Directory}"),

				Module: String::new(),

				Extension: Extension.ID.clone(),

				ReachableIn: Vec::new(),

				Capability: String::new(),

				Evidence: format!(
					"manifest=extensions/{Directory}/package.json; version={}",
					Extension.Version
				),

				Provenance: String::from(Provenance),
			},
		)?;

		Builtin_Count += 1;
	}

	for Directory in &Meta_Row.SkippedDirectories {
		Push(
			&mut Rows,
			&mut Seen,
			Store::Upstream::FeatureArea::Type {
				ID: format!("extension:{Directory}"),

				Kind: String::from("BuiltInExtension"),

				Name: Directory.clone(),

				Path: format!("extensions/{Directory}"),

				Module: String::new(),

				Extension: String::new(),

				ReachableIn: Vec::new(),

				Capability: String::new(),

				Evidence: format!(
					"manifest=extensions/{Directory}/package.json; missing"
				),

				Provenance: String::from(Provenance),
			},
		)?;

		Builtin_Count += 1;
	}

	if Builtin_Count != Meta_Row.Scanned as usize {
		return Err(format!(
			"feature area built-in extensions ({Builtin_Count}) disagree with the contribution metadata scanned count ({})",
			Meta_Row.Scanned
		));
	}

	// --- product.json feature keys --------------------------------------
	let Pins = Product
		.get("builtInExtensions")
		.and_then(serde_json::Value::as_array)
		.cloned()
		.unwrap_or_default();

	for (Index, Pin) in Pins.iter().enumerate() {
		let Some(Name) = Pin.get("name").and_then(serde_json::Value::as_str)
		else {
			return Err(format!(
				"product.json builtInExtensions[{Index}] has no name"
			));
		};

		Push(
			&mut Rows,
			&mut Seen,
			Store::Upstream::FeatureArea::Type {
				ID: format!("product:pin:{Name}"),

				Kind: String::from("ProductFeature"),

				Name: String::from("builtInExtensions"),

				Path: String::from(Product_File),

				Module: String::from("product"),

				Extension: String::from(Name),

				ReachableIn: Vec::new(),

				Capability: String::new(),

				Evidence: format!("product.json#builtInExtensions[{Index}]"),

				Provenance: String::from(Provenance),
			},
		)?;
	}

	let Chat_Extension = Product
		.get("defaultChatAgent")
		.and_then(|Each| Each.get("extensionId"))
		.and_then(serde_json::Value::as_str)
		.unwrap_or("");

	Push(
		&mut Rows,
		&mut Seen,
		Store::Upstream::FeatureArea::Type {
			ID: String::from("product:chat"),

			Kind: String::from("ProductFeature"),

			Name: String::from("defaultChatAgent"),

			Path: String::from(Product_File),

			Module: String::from("product"),

			Extension: String::from(Chat_Extension),

			ReachableIn: Vec::new(),

			Capability: String::new(),

			Evidence: format!(
				"product.json#defaultChatAgent; extensionId={Chat_Extension}"
			),

			Provenance: String::from(Provenance),
		},
	)?;

	let Auto_Update = Product.get("builtInExtensionsEnabledWithAutoUpdates");

	let Auto_Names = Names_Of(Auto_Update);

	Push(
		&mut Rows,
		&mut Seen,
		Store::Upstream::FeatureArea::Type {
			ID: String::from("product:auto-update"),

			Kind: String::from("ProductFeature"),

			Name: String::from("builtInExtensionsEnabledWithAutoUpdates"),

			Path: String::from(Product_File),

			Module: String::from("product"),

			Extension: Auto_Names.join(","),

			ReachableIn: Vec::new(),

			Capability: String::new(),

			Evidence: format!(
				"product.json#builtInExtensionsEnabledWithAutoUpdates; count={}",
				Auto_Names.len()
			),

			Provenance: String::from(Provenance),
		},
	)?;

	let Sessions = Product.get("sessionsWindowAllowedExtensions");

	let Session_Names = Names_Of(Sessions);

	Push(
		&mut Rows,
		&mut Seen,
		Store::Upstream::FeatureArea::Type {
			ID: String::from("product:sessions"),

			Kind: String::from("ProductFeature"),

			Name: String::from("sessionsWindowAllowedExtensions"),

			Path: String::from(Product_File),

			Module: String::from("product"),

			Extension: Session_Names.join(","),

			ReachableIn: Vec::new(),

			Capability: String::new(),

			Evidence: format!(
				"product.json#sessionsWindowAllowedExtensions; count={}",
				Session_Names.len()
			),

			Provenance: String::from(Provenance),
		},
	)?;

	// --- vscode.d.ts namespace inventory --------------------------------
	let mut Namespaces: Vec<String> = Vec::new();

	let mut Counts: BBTreeMap<String, usize> = BBTreeMap::new();

	for Pair in &Surfaces {
		let Namespace = Pair.Namespace.trim();

		if Namespace.is_empty() {
			continue;
		}

		if !Counts.contains_key(Namespace) {
			Namespaces.push(Namespace.to_string());
		}

		*Counts.entry(Namespace.to_string()).or_insert(0) += 1;
	}

	for Namespace in &Namespaces {
		let Count = Counts.get(Namespace).copied().unwrap_or(0);

		Push(
			&mut Rows,
			&mut Seen,
			Store::Upstream::FeatureArea::Type {
				ID: format!("api:{Namespace}"),

				Kind: String::from("ApiNamespace"),

				Name: Namespace.clone(),

				Path: String::from(Dts_File),

				Module: String::from("vscode"),

				Extension: String::new(),

				ReachableIn: Vec::new(),

				Capability: String::new(),

				Evidence: format!(
					"vscode.d.ts namespace={Namespace}; members={Count}"
				),

				Provenance: String::from(Provenance),
			},
		)?;
	}

	Rows.sort_by(|Left, Right| Left.ID.cmp(&Right.ID));

	Ok(Rows)
}

fn Push(
	Rows: &mut Vec<Store::Upstream::FeatureArea::Type>,

	Seen: &mut BBTreeSet<String>,

	Row: Store::Upstream::FeatureArea::Type,
) -> Result<(), String> {
	if !Seen.insert(Row.ID.clone()) {
		return Err(format!("feature area id `{}` repeats", Row.ID));
	}

	Rows.push(Row);

	Ok(())
}

fn Product_Value(Editor: &Path) -> Result<serde_json::Value, String> {
	let Path = Editor.join(Product_File);

	let Text = Hosted::Scan::File::Text(&Path)
		.map_err(|Why| format!("product.json {}: {Why}", Path.display()))?;

	serde_json::from_str::<serde_json::Value>(&Text)
		.map_err(|Why| format!("product.json {}: {Why}", Path.display()))
}

fn Names_Of(Value: Option<&serde_json::Value>) -> Vec<String> {
	match Value {
		Some(serde_json::Value::String(Name)) => {
			if Name.is_empty() {
				Vec::new()
			} else {
				vec![Name.clone()]
			}
		},

		Some(serde_json::Value::Array(Items)) => {
			Items
				.iter()
				.filter_map(serde_json::Value::as_str)
				.map(str::to_string)
				.collect()
		},

		_ => Vec::new(),
	}
}

use std::path::Path;

use bbtree::unsync::{BBTreeMap, BBTreeSet};
