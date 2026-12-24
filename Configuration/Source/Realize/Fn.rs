//! # Realize::Fn: realise one module through every operation that applies to it

/// Realise one module through every operation that applies to it.
pub fn Fn(Module:&str, Text:&str, Context:&Context) -> Outcome {
	let Normalised = Module.replace('\\', "/");

	match Replacing(&Normalised, Text, Context) {
		Some(Each) => {
			return Each;
		},

		None => {},
	}

	Compose(&Normalised, Text, Context)
}

use super::Compose::Fn as Compose;
use super::Context::Struct as Context;
use super::Outcome::Enum as Outcome;
use super::Replacing::Fn as Replacing;
