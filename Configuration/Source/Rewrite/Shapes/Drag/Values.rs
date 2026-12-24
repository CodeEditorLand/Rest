//! # Rewrite::Shapes::Drag::Values


/// The placeholder values `Rewrite::Shapes::Program` renders the `Drag` payload with.
pub fn Fn(Selectors:&Selectors) -> [(&'static str, String); 2] {
	[
		(Drag_Token, JSON(&Selectors.Drag)),
		(No_Drag_Token, JSON(&Selectors.NoDrag)),
	]
}

use std::path::Path;
use std::path::PathBuf;

use lightningcss::properties::Property;
use lightningcss::properties::custom::CustomPropertyName;
use lightningcss::rules::CssRule;
use lightningcss::rules::CssRuleList;
use lightningcss::rules::style::StyleRule;
use lightningcss::stylesheet::ParserOptions;
use lightningcss::stylesheet::PrinterOptions;
use lightningcss::stylesheet::StyleSheet;
use lightningcss::traits::ToCss;
use crate::Rewrite::Shapes::Drag::Drag_Token::Const as Drag_Token;
use crate::Rewrite::Shapes::Drag::No_Drag_Token::Const as No_Drag_Token;
use crate::Rewrite::Shapes::Drag::Selectors::Struct as Selectors;
use crate::Rewrite::Shapes::Drag::JSON::Fn as JSON;
