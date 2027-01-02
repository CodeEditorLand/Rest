//! # Realize::Fn: realise one module through every operation that applies to it

/// Realise one module through every operation that applies to it.
pub fn Fn(Module: &str, Text: &str, Context: &Context) -> Outcome {
	let Normalised = Spatial::Path::Slash::Fn(Module);

	match Replacing(&Normalised, Text, Context) {
		Some(Each) => {
			return Each;
		},

		None => {},
	}

	Compose(&Normalised, Text, Context)
}

use super::{
	Compose::Fn as Compose,
	Context::RealizeContextRow as Context,
	Outcome::RealizeOutcomeEnum as Outcome,
	Replacing::Fn as Replacing,
};
