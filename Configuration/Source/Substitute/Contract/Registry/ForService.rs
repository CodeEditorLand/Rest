//! # Substitute::Contract::Registry::ForService


/// The contracts about one service token.
///
/// Selection by service identity, not by module path: a token with two
/// contexts (desktop and browser search) returns both, and a caller chooses
/// between them by surface rather than by filename.
pub fn Fn(Token:&str) -> Vec<Type::Substitution::Struct> {
	Registry().into_iter().filter(|Each| Each.Service == Token).collect()
}

use crate::Substitute::Type;
use crate::Substitute::Contract::Registry::Registry::Fn as Registry;
