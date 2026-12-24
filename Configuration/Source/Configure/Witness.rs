//! # Configure::Witness: the one historic selection
//!
//! ## Contract
//!
//! - `Fn() -> Vec<Selection>`: the one historic selection for `editContext`,
//!   kept as a differential witness.
//!
//! ## Limits
//!
//! - It is a fixed witness, not a resolver.

use super::EditContext;
use super::Selection::Struct as Selection;
use super::Subject::Enum as Subject;

/// The one historic selection, kept as a differential witness.
pub fn Fn() -> Vec<Selection> {
	vec![Selection {
		Subject:Subject::Boolean,

		Property:EditContext::Property::Const.to_string(),

		Module:"vs/editor/common/config/editorOptions.js".to_string(),
	}]
}
