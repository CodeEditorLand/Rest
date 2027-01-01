//! # Fact::Upstream::Contribution::Write: publish the contribution fact as typed store rows
//!
//! ## Contract
//!
//! - `Fn(<Store>, &Value) -> Result<usize, String>`: converts the normalized
//!   `Land.VSCodeContributions/1` object into the typed
//!   `Store::Upstream::Contribution*` rows and replaces those tables in
//!   `Target/Knowledge.redb`; returns the number of rows published. No JSON
//!   fact file is written. Extension rows carry the typed `SectionEntries` rows
//!   for every contributes section.
//! - `MUST` parse every row before writing any table, so a malformed fact
//!   leaves the previous tables untouched.
//! - Refuses a non-object fact, a missing or non-array section or a row that
//!   does not decode into its typed row, naming the section and index.
//!
//! ## Limits
//!
//! - The typed rows are the single stored form; consumers read them through
//!   `Store::Upstream::Contribution::Read`/`Value`.
//! - The selected upstream checkout manifests remain the upstream inputs.

/// Publish the normalized contribution fact as typed rows in the store.
///
/// # Errors
///
/// Returns a message when a section is absent or a row does not decode, or
/// when a typed table cannot be written.
pub fn Fn(
	Store_Path: &Path,

	Value: &serde_json::Value,
) -> Result<usize, String> {
	if !Value.is_object() {
		return Err(String::from("contributions fact is not an object"));
	}

	let Meta = Store::Upstream::ContributionMeta::Type {
		Schema: Value
			.get("Schema")
			.and_then(serde_json::Value::as_str)
			.unwrap_or("")
			.to_string(),

		Scanned: Value
			.get("Scanned")
			.and_then(serde_json::Value::as_u64)
			.unwrap_or(0),

		Skipped: Value
			.get("Skipped")
			.and_then(serde_json::Value::as_u64)
			.unwrap_or(0),

		SkippedDirectories: Strings(Value, "SkippedDirectories"),
	};

	let Extensions: Vec<Store::Upstream::ContributionExtension::Type> =
		Rows(Value, "Extensions")?;

	let Languages: Vec<Store::Upstream::ContributionLanguage::Type> =
		Extensions
			.iter()
			.flat_map(|Each| {
				Each.Languages.iter().map(move |Language| {
					Store::Upstream::ContributionLanguage::Type {
						ExtensionID: Each.ID.clone(),

						Language: Language.ID.clone(),

						Aliases: Language.Aliases.clone().unwrap_or_default(),

						Extensions: Language
							.Extensions
							.clone()
							.unwrap_or_default(),

						Filenames: Language
							.Filenames
							.clone()
							.unwrap_or_default(),

						FilenamePatterns: Language
							.FilenamePatterns
							.clone()
							.unwrap_or_default(),

						Mimetypes: Language
							.Mimetypes
							.clone()
							.unwrap_or_default(),
					}
				})
			})
			.collect();

	let ConfigurationKeys: Vec<
		Store::Upstream::ContributionConfigurationKey::Type,
	> = Rows(Value, "ConfigurationKeys")?;

	let Views: Vec<Store::Upstream::ContributionView::Type> =
		Rows(Value, "Views")?;

	let ViewContainers: Vec<Store::Upstream::ContributionViewContainer::Type> =
		Rows(Value, "ViewContainers")?;

	let ContextKeys: Vec<Store::Upstream::ContributionContextKey::Type> =
		Rows(Value, "ContextKeys")?;

	let APIProposals: Vec<Store::Upstream::ContributionAPIProposal::Type> =
		Rows(Value, "APIProposals")?;

	let WorkbenchModules: Vec<
		Store::Upstream::ContributionWorkbenchModule::Type,
	> = Rows(Value, "WorkbenchModules")?;

	let Count = 1
		+ Extensions.len()
		+ Languages.len()
		+ ConfigurationKeys.len()
		+ Views.len()
		+ ViewContainers.len()
		+ ContextKeys.len()
		+ APIProposals.len()
		+ WorkbenchModules.len();

	Store::Shard::Publish::Fn(
		Store_Path,
		Store::Shard::Enum::StoreShardEnum::Upstream,
		|| {
			Store::Upstream::ContributionMeta::Write(Store_Path, &[Meta])?;

			Store::Upstream::ContributionExtension::Write(
				Store_Path,
				&Extensions,
			)?;

			Store::Upstream::ContributionLanguage::Write(
				Store_Path, &Languages,
			)?;

			Store::Upstream::ContributionConfigurationKey::Write(
				Store_Path,
				&ConfigurationKeys,
			)?;

			Store::Upstream::ContributionView::Write(Store_Path, &Views)?;

			Store::Upstream::ContributionViewContainer::Write(
				Store_Path,
				&ViewContainers,
			)?;

			Store::Upstream::ContributionContextKey::Write(
				Store_Path,
				&ContextKeys,
			)?;

			Store::Upstream::ContributionAPIProposal::Write(
				Store_Path,
				&APIProposals,
			)?;

			Store::Upstream::ContributionWorkbenchModule::Write(
				Store_Path,
				&WorkbenchModules,
			)?;

			Ok(Count)
		},
	)
}

/// Decode one section array into its typed rows.
fn Rows<T: serde::de::DeserializeOwned>(
	Value: &serde_json::Value,

	Key: &str,
) -> Result<Vec<T>, String> {
	Value
		.get(Key)
		.and_then(serde_json::Value::as_array)
		.ok_or_else(|| format!("contributions fact: `{Key}` is not an array"))?
		.iter()
		.enumerate()
		.map(|(Index, Each)| {
			serde_json::from_value(Each.clone()).map_err(|Why| {
				format!("contributions fact {Key}[{Index}]: {Why}")
			})
		})
		.collect()
}

/// Read an optional string-array field, defaulting to empty.
fn Strings(Value: &serde_json::Value, Key: &str) -> Vec<String> {
	Value
		.get(Key)
		.and_then(serde_json::Value::as_array)
		.map(|Items| {
			Items
				.iter()
				.filter_map(|Each| Each.as_str().map(str::to_string))
				.collect()
		})
		.unwrap_or_default()
}

use std::path::Path;
