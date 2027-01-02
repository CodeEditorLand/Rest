//! # Test::Drag::ValuesRenderBothListsAsJSON: `Values` renders both lists as JSON under the two placeholder names

/// `Values` renders both lists as JSON under the two placeholder names.
#[test]
pub fn Fn() {
	let Selectors = Drag::Selectors::DragSelectors {
		Drag: vec![".a".to_string()],

		NoDrag: vec![".b".to_string()],
	};

	let Values = Drag::Values::Fn(&Selectors);

	assert_eq!(Values[0].0, Drag::Drag_Token::Const);

	assert_eq!(Values[0].1, "[\".a\"]");

	assert_eq!(Values[1].0, Drag::No_Drag_Token::Const);

	assert_eq!(Values[1].1, "[\".b\"]");
}

use LibraryRest::Rewrite::Shapes::Drag;

use crate::Support::CSS::Const as CSS;
