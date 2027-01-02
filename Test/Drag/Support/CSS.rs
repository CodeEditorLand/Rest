//! # Test::Drag::Support::CSS: a synthetic tree with one drag rule, one no-drag rule, a nested drag rule and an unrelated rule

/// A synthetic tree with one drag rule, one no-drag rule, a nested drag rule
/// and an unrelated rule.
pub const Const: &str = concat!(
	".titlebar-drag-region { -webkit-app-region: drag; }\n",
	".menubar-menu-button { -webkit-app-region: no-drag; }\n",
	"@media (min-width: 1px) { .nested-drag { -webkit-app-region: drag; } }\n",
	".plain { color: red; }\n",
);

use LibraryRest::Rewrite::Shapes::Drag;
