//! # Rewrite::Shapes::Drag::No_Drag_Token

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


/// The placeholder `Rewrite::Shapes::Program` renders the no-drag selector list into.
pub const Const:&str = "__LAND_NO_DRAG_SELECTORS__";
