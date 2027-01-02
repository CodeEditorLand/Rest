//! # Substitute::Contract::Registry::ForService: the contracts about one service token

/// The contracts about one service token.
///
/// Selection by service identity, not by module path: a token with two
/// contexts (desktop and browser search) returns both, and a caller chooses
/// between them by surface rather than by filename.
pub fn Fn(Token: &str) -> Vec<Type::Substitution::TypeSubstitution> {
	Registry().into_iter().filter(|Each| Each.Service == Token).collect()
}

use crate::Substitute::{Contract::Registry::Registry::Fn as Registry, Type};
