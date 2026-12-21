//! # Rewrite::Drag: extract `-webkit-app-region` selectors from the tree's CSS
//!
//! ## Contract
//!
//! - `Selectors`: the two selector lists a build extracts - `Drag` (rules
//!   declaring `-webkit-app-region: drag`) and `NoDrag` (`no-drag`).
//! - `Extract(Root: &Path) -> Selectors`: walks `<Root>` for `.css` files,
//!   parses each with `lightningcss`, and collects the selector text of every
//!   style rule whose declarations carry `-webkit-app-region: drag` or
//!   `no-drag`, including rules nested in at-rules, deduplicated in walk
//!   order.
//! - `Values(&Selectors) -> [(&'static str, String); 2]`: the two placeholder
//!   names `Rewrite::Program` renders the `Drag` payload with
//!   (`__LAND_DRAG_SELECTORS__`, `__LAND_NO_DRAG_SELECTORS__`) and their JSON
//!   arrays.
//! - `MUST NOT` invent selectors: every selector comes from a stylesheet in
//!   the tree.
//! - Refuses nothing as a whole: a stylesheet that does not parse is skipped,
//!   and an empty result is two empty lists.
//!
//! ## Limits
//!
//! - Selector text is lightningcss's serialization, not the source spelling.
//! - Only `-webkit-app-region` is read; the unprefixed `app-region` is not
//!   recognised.
//! - The value must serialize to exactly `drag` or `no-drag`; a `var()` or
//!   other token list is ignored.
//!
//! Because: WKWebView drops `-webkit-app-region` at CSS parse time, so the
//! drag classification can only be captured while the CSS is still text and
//! baked into the runtime payload `Program/Drag/Titlebar.ts`.

use std::path::{Path, PathBuf};

use lightningcss::{
	properties::{custom::CustomPropertyName, Property},
	rules::{style::StyleRule, CssRule, CssRuleList},
	stylesheet::{ParserOptions, PrinterOptions, StyleSheet},
	traits::ToCss,
};

/// The placeholder `Rewrite::Program` renders the drag selector list into.
pub const Drag_Token:&str = "__LAND_DRAG_SELECTORS__";

/// The placeholder `Rewrite::Program` renders the no-drag selector list into.
pub const No_Drag_Token:&str = "__LAND_NO_DRAG_SELECTORS__";

/// The selector lists extracted from the tree's CSS.
#[derive(Debug, Default, Clone, PartialEq, Eq)]
pub struct Selectors {
	/// Selectors whose rule declares `-webkit-app-region: drag`.
	pub Drag:Vec<String>,

	/// Selectors whose rule declares `-webkit-app-region: no-drag`.
	pub NoDrag:Vec<String>,
}

/// Extract the drag and no-drag selectors from every stylesheet under `Root`.
pub fn Extract(Root:&Path) -> Selectors {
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

		let Sheet = match StyleSheet::parse(&Text, ParserOptions::default()) {
			Ok(Each) => Each,

			Err(_) => {
				continue;
			},
		};

		Visit_Rules(&Sheet.rules, &mut Out);
	}

	Out
}

/// The placeholder values `Rewrite::Program` renders the `Drag` payload with.
pub fn Values(Selectors:&Selectors) -> [(&'static str, String); 2] {
	[
		(Drag_Token, Json(&Selectors.Drag)),

		(No_Drag_Token, Json(&Selectors.NoDrag)),
	]
}

/// One selector list as a JSON array of strings.
fn Json(List:&[String]) -> String {
	serde_json::to_string(List).unwrap_or_else(|_| String::from("[]"))
}

/// Visit every rule in a list, descending into at-rule bodies.
fn Visit_Rules(Rules:&CssRuleList<'_>, Out:&mut Selectors) {
	for Rule in &Rules.0 {
		match Rule {
			CssRule::Style(Style) => {
				Collect_Rule(Style, Out);

				Visit_Rules(&Style.rules, Out);
			},

			CssRule::Media(Media) => {
				Visit_Rules(&Media.rules, Out);
			},

			CssRule::Supports(Supports) => {
				Visit_Rules(&Supports.rules, Out);
			},

			CssRule::LayerBlock(Layer) => {
				Visit_Rules(&Layer.rules, Out);
			},

			CssRule::Container(Container) => {
				Visit_Rules(&Container.rules, Out);
			},

			CssRule::Scope(Scope) => {
				Visit_Rules(&Scope.rules, Out);
			},

			CssRule::StartingStyle(Starting) => {
				Visit_Rules(&Starting.rules, Out);
			},

			CssRule::MozDocument(Document) => {
				Visit_Rules(&Document.rules, Out);
			},

			CssRule::Nesting(Nesting) => {
				Collect_Rule(&Nesting.style, Out);

				Visit_Rules(&Nesting.style.rules, Out);
			},

			_ => {},
		}
	}
}

/// Collect one style rule's selectors into the bucket its declaration names.
fn Collect_Rule(Style:&StyleRule<'_>, Out:&mut Selectors) {
	let Value = match Region_Value(Style) {
		Some(Each) => Each,

		None => {
			return;
		},
	};

	for Selector in &Style.selectors.0 {
		let Text = match Selector.to_css_string(PrinterOptions::default()) {
			Ok(Each) => Each,

			Err(_) => {
				continue;
			},
		};

		let Bucket = match Value {
			"drag" => &mut Out.Drag,

			_ => &mut Out.NoDrag,
		};

		if !Bucket.contains(&Text) {
			Bucket.push(Text);
		}
	}
}

/// The `-webkit-app-region` value of a style rule, when it declares one.
fn Region_Value(Style:&StyleRule<'_>) -> Option<&'static str> {
	let Declarations = Style
		.declarations
		.declarations
		.iter()
		.chain(Style.declarations.important_declarations.iter());

	for Declaration in Declarations {
		let Custom = match Declaration {
			Property::Custom(Each) => Each,

			_ => {
				continue;
			},
		};

		let Name = match &Custom.name {
			CustomPropertyName::Unknown(Ident) => Ident.0.as_ref(),

			_ => {
				continue;
			},
		};

		if !Name.eq_ignore_ascii_case("-webkit-app-region") {
			continue;
		}

		let Text = match Property::Custom(Custom.clone())
			.value_to_css_string(PrinterOptions::default())
		{
			Ok(Each) => Each,

			Err(_) => {
				continue;
			},
		};

		match Text.trim().to_ascii_lowercase().as_str() {
			"drag" => {
				return Some("drag");
			},

			"no-drag" => {
				return Some("no-drag");
			},

			_ => {},
		}
	}

	None
}
