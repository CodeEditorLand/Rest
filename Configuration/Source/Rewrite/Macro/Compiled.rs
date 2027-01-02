//! # Rewrite::Macro::Compiled: include one compiled rewrite source from `OUT_DIR/Rewrite/<Module>/<Path>.js`

/// Include one compiled rewrite source from
/// `OUT_DIR/Rewrite/<Module>/<Path>.js`.
macro_rules! Compiled {
	($Module:literal, $Path:literal) => {
		include_str!(concat!(
			env!("OUT_DIR"),
			"/Rewrite/",
			$Module,
			"/",
			$Path,
			".js"
		))
	};
}

pub(crate) use Compiled;
