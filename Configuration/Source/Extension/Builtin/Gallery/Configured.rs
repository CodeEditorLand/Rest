//! # Extension::Builtin::Gallery::Configured: resolve the gallery service URL
//!
//! ## Contract
//!
//! - `Fn(&Path) -> Option<String>`: returns `LandBuiltinExtensionGallery` when
//!   non-empty, else `extensionsGallery.serviceUrl` from
//!   `<Target>/product.json` when present, else the same field from
//!   `../Sky/Public/product.json`.
//!
//! ## Limits
//!
//! - The runtime product path is relative to the `Element/Rest` working
//!   directory, the same path Rest's build script and tests read.
//! - Missing or unreadable product documents answer `None`; no default gallery
//!   is invented.

/// Resolve the configured gallery service URL.
pub fn Fn(Target: &Path) -> Option<String> {
	if let Some(Override) =
		Hosted::Environment::Read::String("LandBuiltinExtensionGallery")
			.map(|Each| Each.trim().to_string())
			.filter(|Each| !Each.is_empty())
	{
		return Some(Override);
	}

	if let Some(Service) = Service_Of(&Target.join("product.json")) {
		return Some(Service);
	}

	Service_Of(Path::new("../Sky/Public/product.json"))
}

/// Read `extensionsGallery.serviceUrl` from one product document.
fn Service_Of(Product: &Path) -> Option<String> {
	{
		let Eliminated: serde_json::Value = serde_json::from_reader(
			std::io::BufReader::new(std::fs::File::open(Product).ok()?),
		)
		.ok()?;

		Eliminated
	}
	.get("extensionsGallery")?
	.get("serviceUrl")?
	.as_str()
	.map(str::trim)
	.filter(|Each| !Each.is_empty())
	.map(str::to_string)
}

use std::path::Path;
