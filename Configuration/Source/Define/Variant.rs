//! # Define::Variant: the variant the build is for

/// The variant the build is for: `ProductFlavor` when set, else `None`.
pub fn Fn() -> Option<String> {

	std::env::var("ProductFlavor").ok().filter(|Each| !Each.is_empty())
}
