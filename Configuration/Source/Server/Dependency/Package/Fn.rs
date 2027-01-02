//! # Server::Dependency::Package::Fn: the package a specifier names, or `None` for a relative or absolute path

/// The package a specifier names, or `None` for a relative or absolute path.
pub(crate) fn Fn(Specifier:&str) -> Option<String> {
	if Specifier.starts_with('.') || Specifier.starts_with('/') {
		return None;
	}

	let Parts:Vec<&str> = Specifier.split('/').collect();

	match Parts.first() {
		Some(Each) if Each.starts_with('@') => {
			match Parts.get(1) {
				Some(Second) => Some(format!("{}/{}", Each, Second)),

				None => None,
			}
		},

		Some(Each) if !Each.is_empty() => Some(Each.to_string()),

		_ => None,
	}
}
