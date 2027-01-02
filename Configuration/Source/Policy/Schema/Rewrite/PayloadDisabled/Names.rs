//! # Policy::Schema::Rewrite::PayloadDisabled::Names: disabled payload names projected from the schema rows

/// Names of the payloads temporarily disabled by policy.
pub fn Fn() -> Vec<&'static str> {
	Containers().into_iter().map(|Each| Each.Body.0).collect()
}

use super::Containers::Fn as Containers;
