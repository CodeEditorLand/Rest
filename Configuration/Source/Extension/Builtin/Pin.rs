//! # Extension::Builtin::Pin: one `builtInExtensions` pin
//!
//! ## Contract
//!
//! - `Struct`: the pinned `name`, `version`, lowercase `sha256` and optional
//!   gallery `metadata` of one `builtInExtensions` entry.
//! - `Fn(&Value) -> Result<Vec<Struct>, String>`: reads the array from a
//!   product document, returning an empty list when the key is absent and an
//!   error naming the offending entry when a pin is malformed.
//! - `MUST` require a safe single path segment for `name` and `version` and a
//!   64-character hexadecimal SHA-256 for `sha256` (mechanism: `Is_Safe` and
//!   `Hosted::Digest::Is_Valid`).
//!
//! ## Limits
//!
//! - Reads the product document's pins only; it does not resolve the gallery
//!   or download anything.
//! - `metadata` is kept as opaque JSON so the upstream `__metadata` shape is
//!   preserved verbatim.

/// One `builtInExtensions` entry.
#[derive(Clone, Debug)]
pub struct Struct {
	/// The product.json `name`, for example `ms-vscode.js-debug`.
	pub Name:String,

	/// The exact published version the product pins.
	pub Version:String,

	/// Lowercase hexadecimal SHA-256 of the VSIX archive.
	pub SHA256:String,

	/// The gallery metadata upstream injects as `package.json.__metadata`.
	pub Metadata:Option<serde_json::Value>,
}

/// Read every valid `builtInExtensions` pin from `Product`.
///
/// # Errors
///
/// Returns an error naming the first malformed entry.
pub fn Fn(Product:&serde_json::Value) -> Result<Vec<Struct>, String> {
	let Some(Items) = Product.get("builtInExtensions") else {
		return Ok(Vec::new());
	};

	let Some(Items) = Items.as_array() else {
		return Err(String::from(
			"product.json builtInExtensions is not an array",
		));
	};

	let mut Pins = Vec::with_capacity(Items.len());

	for (Index, Item) in Items.iter().enumerate() {
		let Name = Item
			.get("name")
			.and_then(|Each| Each.as_str())
			.map(str::trim)
			.filter(|Each| !Each.is_empty())
			.ok_or_else(|| {
				format!("builtInExtensions[{Index}] has no name")
			})?;

		let Version = Item
			.get("version")
			.and_then(|Each| Each.as_str())
			.map(str::trim)
			.filter(|Each| !Each.is_empty())
			.ok_or_else(|| {
				format!("builtInExtensions[{Index}] ({Name}) has no version")
			})?;

		let SHA256 = Item
			.get("sha256")
			.and_then(|Each| Each.as_str())
			.map(str::trim)
			.filter(|Each| !Each.is_empty())
			.ok_or_else(|| {
				format!(
					"builtInExtensions[{Index}] ({Name}) has no sha256"
				)
			})?
			.to_ascii_lowercase();

		if !Is_Safe(Name) {
			return Err(format!(
				"builtInExtensions[{Index}] has an unsafe name '{Name}'"
			));
		}

		if !Is_Safe(Version) {
			return Err(format!(
				"builtInExtensions[{Index}] ({Name}) has an unsafe version \
				 '{Version}'"
			));
		}

		if !Hosted::Digest::Is_Valid::Fn(&SHA256) {
			return Err(format!(
				"builtInExtensions[{Index}] ({Name}) sha256 is not 64 \
				 hexadecimal characters"
			));
		}

		Pins.push(Struct {
			Name:Name.to_string(),

			Version:Version.to_string(),

			SHA256,

			Metadata:Item.get("metadata").cloned(),
		});
	}

	Ok(Pins)
}

/// Whether `Value` is one safe file-name segment: non-empty ASCII letters,
/// digits, `.`, `-` or `_`, and not `.` or `..`.
fn Is_Safe(Value:&str) -> bool {
	!Value.is_empty()
		&& Value != "."
		&& Value != ".."
		&& Value.bytes().all(|Byte| {
			Byte.is_ascii_alphanumeric()
				|| Byte == b'.'
				|| Byte == b'-'
				|| Byte == b'_'
		})
}
