//! # Policy::Ordinary: the operations Rest realises that are not security interventions

/// The operations Rest realises that are not security interventions.
pub fn Fn() -> Vec<&'static str> {

	vec![
		"Artifact",

		"Configure",

		"Disable",

		"Hoist",

		"Inject",

		"Patch",

		"Replace",

		"Rewrite",

		"Sequential",

		"StaticBlock",

		"Strip",

		"Substitute",
	]
}
