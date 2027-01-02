//! # Rewrite::Shapes::Drag::Extract: extract the drag and no-drag selectors from every stylesheet under `Root`

/// Extract the drag and no-drag selectors from every stylesheet under `Root`.
pub fn Fn(Root: &Path) -> Selectors {
	let mut Paths: Vec<PathBuf> = Vec::new();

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
		let Text = match Hosted::Scan::File::Text(&Path) {
			Ok(Each) => Each,

			Err(_) => {
				continue;
			},
		};

		// Fast pre-check: most sheets carry no drag declaration at all. The
		// substring also matches the prefixed `-webkit-app-region` spelling.
		if !Text.contains("app-region") {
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

use std::path::{Path, PathBuf};

use Syntactic::TypeScript::Oxc::CSS::{
	properties::{Property, custom::CustomPropertyName},
	rules::{CssRule, CssRuleList, style::StyleRule},
	stylesheet::{ParserOptions, PrinterOptions, StyleSheet},
	traits::ToCss,
};

use crate::Rewrite::Shapes::Drag::{
	Selectors::DragSelectors as Selectors,
	Visit_Rules::Fn as Visit_Rules,
};
