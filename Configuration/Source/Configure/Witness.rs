//! # Configure::Witness: the one historic selection
//!
//! ## Contract
//!
//! - `Fn() -> Vec<Selection>`: the declared default selection for
//!   `editContext`. `Server::Product::Resolve` uses it when the store is
//!   missing, unreadable or carries no valid `Configure` Freeze row; a valid
//!   `Configure` row supersedes it.
//!
//! ## Limits
//!
//! - It is a fixed selection, not a resolver: it does not read the store.

/// The one historic selection, kept as a differential witness.
pub fn Fn() -> Vec<Selection> {
	vec![Selection {
		Subject: Subject::Boolean,

		Property: EditContext::Property::Const.to_string(),

		Module: "vs/editor/common/config/editorOptions.js".to_string(),
	}]
}

use super::{
	EditContext,
	Selection::ConfigureSelection as Selection,
	Subject::ConfigureSubject as Subject,
};
