//! # Rewrite::Macro::Script: include one compiled source script from `OUT_DIR/<Path>.js`

/// Include one compiled source script from `OUT_DIR/<Path>.js`.
macro_rules! Script {
	($Path:literal) => {
		include_str!(concat!(env!("OUT_DIR"), "/", $Path, ".js"))
	};
}

pub(crate) use Script;
