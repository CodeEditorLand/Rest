//! # Rewrite::Shapes::Drag::Extract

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
use crate::Rewrite::Shapes::Drag::Selectors::Struct as Selectors;
use crate::Rewrite::Shapes::Drag::Visit_Rules::Fn as Visit_Rules;


/// Extract the drag and no-drag selectors from every stylesheet under `Root`.
pub fn Fn(Root:&Path) -> Selectors {
	let mut Paths:Vec<PathBuf> = Vec::new();

	for Entry in walkdir::WalkDir::new(Root) {
		let Entry = match Entry {
			Ok(Each) => Each,

			Err(_) => {
				continue;
			},
		};

		if !Entry.file_type().is_file() {
			continue;
		}

		let Path = Entry.path();

		if Path.extension().and_then(|Each| Each.to_str()) == Some("css") {
			Paths.push(Path.to_path_buf());
		}
	}

	Paths.sort();

	let mut Out = Selectors::default();

	for Path in Paths {
		let Text = match std::fs::read_to_string(&Path) {
			Ok(Each) => Each,

			Err(_) => {
				continue;
			},
		};

		// Fast pre-check: most sheets carry no drag declaration at all.
		if !Text.contains("-webkit-app-region") {
			continue;
		}

		Visit_Rules(
			&(match StyleSheet::parse(&Text, ParserOptions::default()) {
				Ok(Each) => Each,

				Err(_) => {
					continue;
				},
			})
			.rules,
			&mut Out,
		);
	}

	Out
}
