/// One rule.
pub fn Fn(Find:&str, With:&str) -> Replace::Literal::Rule::Struct {

	Replace::Literal::Rule::Struct {
		Find:Find.to_string(),

		With:With.to_string(),
	}
}

use LibraryRest::Replace;

use crate::Support::Source::Const as Source;
