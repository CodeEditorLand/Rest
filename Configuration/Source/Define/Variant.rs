//! # Define::Variant: the variant the build is for

/// The variant the build is for: `ProductFlavor` when set, else `None`.
pub fn Fn() -> Option<String> {
	Hosted::Environment::Typed::ReadProductFlavor()
		.filter(|Each| !Each.is_empty())
}
