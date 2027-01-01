//! # Extension::Webview::Schema: built-in webview bundle and pdf.js asset tables as Container rows
//!
//! ## Contract
//!
//! - Every built-in webview bundle entry (`WebviewBundleKind`), grouped mermaid
//!   webview entry (`WebviewGroupedBundleKind`) and pdf.js asset name
//!   (`WebviewPDFCmapKind`, `WebviewPDFFontKind`) is a `Common::Notice::Kind`
//!   subject whose `Body` is the existing `super::Entry` /
//!   `super::Grouped_Entry` / string row; no parallel row type is declared
//!   here.
//! - `*_Containers()` wrap the rows as typed
//!   `Common::Notice::Container<Subject>` rows with typed `RuleFields` and
//!   `OriginFields`; `*_Rows()` return the validated row projections the
//!   webview builder consumes. The rows mirror the pinned upstream extension
//!   `esbuild*.mts` webview configurations and are typed/validated here instead
//!   of living as raw hand const lists in `Webview.rs`.
//! - `Validate` refuses empty/contained-path violations and malformed aliases
//!   or shims (mechanism: segment checks).
//!
//! ## Limits
//!
//! - In-memory typed projection only; extracting these entries directly from
//!   the selected upstream checkout's `esbuild*.mts` files is the remaining
//!   version-agnostic fact-derivation follow-up (task-50/121 family).

fn Contained(Relative: &str) -> bool {
	!Relative.is_empty()
		&& !Relative.starts_with('/')
		&& !Relative
			.split('/')
			.any(|Segment| Segment.is_empty() || Segment == "..")
}

/// One built-in webview bundle entry.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub(crate) struct WebviewBundleKind;

impl Kind for WebviewBundleKind {
	type Body = super::Entry;

	type Status = NoticeStatus::Enum;

	type Authority = String;

	type Rule = RuleFields;

	type Origin = OriginFields;

	type Measure = ContainerMeasure;

	type Context = ContextFields;

	type Link = LinkFields;

	type Ability = AbilityFields;

	type View = ViewFields;

	type Store = StoreFields;

	type Layout = LayoutFields;

	type Wire = WireFields;

	type Shape = ShapeFields;

	type Channel = Channel;

	type Facets = NoFacets;

	const Name: &'static str = "RestWebviewBundle";

	fn Columns() -> &'static [&'static str] {
		&["Extension", "Source", "Destination", "Module", "Alias", "Shim"]
	}

	fn Validate(Row: &Self::Body) -> Result<(), String> {
		if Row.Extension.trim().is_empty()
			|| !Contained(Row.Source)
			|| !Contained(Row.Destination)
		{
			return Err(String::from(
				"webview bundle entry needs an extension and contained source/destination paths",
			));
		}

		if let Some(Alias) = Row.Alias {
			if Alias.trim().is_empty() {
				return Err(String::from(
					"webview bundle alias must not be empty",
				));
			}
		}

		if let Some((Specifier, Source)) = Row.Shim {
			if Specifier.trim().is_empty() || Source.trim().is_empty() {
				return Err(String::from(
					"webview bundle shim needs a module specifier and source",
				));
			}
		}

		Ok(())
	}
}

/// Wrap every built-in webview bundle entry as an
/// `Container<WebviewBundleKind>`.
pub(crate) fn WebviewBundle_Containers() -> Vec<Container<WebviewBundleKind>> {
	let Rows: [super::Entry; 7] = [
		super::Entry {
			Extension: "notebook-renderers",

			Source: "src/index.ts",

			Destination: "renderer-out/index.js",

			Module: true,

			Alias: None,

			Shim: None,
		},
		super::Entry {
			Extension: "ipynb",

			Source: "notebook-src/cellAttachmentRenderer.ts",

			Destination: "notebook-out/cellAttachmentRenderer.js",

			Module: true,

			Alias: None,

			Shim: None,
		},
		super::Entry {
			Extension: "ipynb",

			Source: "out/notebookSerializerWorker.web.js",

			Destination: "dist/browser/notebookSerializerWorker.js",

			Module: false,

			Alias: None,

			Shim: None,
		},
		super::Entry {
			Extension: "markdown-language-features",

			Source: "notebook/index.ts",

			Destination: "notebook-out/index.js",

			Module: true,

			Alias: None,

			Shim: None,
		},
		super::Entry {
			Extension: "markdown-math",

			Source: "notebook/katex.ts",

			Destination: "notebook-out/katex.js",

			Module: true,

			Alias: Some("katex"),

			Shim: None,
		},
		super::Entry {
			Extension: "markdown-language-features",

			Source: "preview-src/index.ts",

			Destination: "media/index.js",

			Module: true,

			Alias: None,

			Shim: Some(("lodash.throttle", super::THROTTLE_SHIM)),
		},
		super::Entry {
			Extension: "simple-browser",

			Source: "preview-src/index.ts",

			Destination: "media/index.js",

			Module: true,

			Alias: None,

			Shim: None,
		},
	];

	Rows.into_iter()
		.map(|Row| {
			Common::NoticeSupport::Wrap_Preset::<
				WebviewBundleKind,
				WebviewBundlePreset,
			>(
				format!("WebviewBundle@{}:{}", Row.Extension, Row.Source), Row
			)
		})
		.collect()
}

/// The validated built-in webview bundle entries in emission order.
pub(crate) fn WebviewBundle_Rows() -> Vec<super::Entry> {
	WebviewBundle_Containers().into_iter().map(|Each| Each.Body).collect()
}

/// One grouped mermaid-markdown-features webview script entry.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub(crate) struct WebviewGroupedBundleKind;

impl Kind for WebviewGroupedBundleKind {
	type Body = super::Grouped_Entry;

	type Status = NoticeStatus::Enum;

	type Authority = String;

	type Rule = RuleFields;

	type Origin = OriginFields;

	type Measure = ContainerMeasure;

	type Context = ContextFields;

	type Link = LinkFields;

	type Ability = AbilityFields;

	type View = ViewFields;

	type Store = StoreFields;

	type Layout = LayoutFields;

	type Wire = WireFields;

	type Shape = ShapeFields;

	type Channel = Channel;

	type Facets = NoFacets;

	const Name: &'static str = "RestWebviewGroupedBundle";

	fn Columns() -> &'static [&'static str] { &["Name", "Source"] }

	fn Validate(Row: &Self::Body) -> Result<(), String> {
		if Row.Name.trim().is_empty()
			|| Row.Name.contains('/')
			|| Row.Name.contains('\\')
			|| Row.Name.contains("..")
		{
			return Err(format!(
				"grouped webview entry name `{}` must be a flat contained name",
				Row.Name
			));
		}

		if !Row.Source.starts_with("preview-src/") || !Contained(Row.Source) {
			return Err(format!(
				"grouped webview source `{}` must be a contained preview-src path",
				Row.Source
			));
		}

		Ok(())
	}
}

/// Wrap every grouped mermaid webview entry as an
/// `Container<WebviewGroupedBundleKind>`.
pub(crate) fn WebviewGroupedBundle_Containers()
-> Vec<Container<WebviewGroupedBundleKind>> {
	let Rows: [super::Grouped_Entry; 5] = [
		super::Grouped_Entry {
			Name: "markdown-preview",

			Source: "preview-src/markdown/index.ts",
		},
		super::Grouped_Entry {
			Name: "notebook",

			Source: "preview-src/notebook/index.ts",
		},
		super::Grouped_Entry {
			Name: "markdown-editor",

			Source: "preview-src/markdownEditor/index.ts",
		},
		super::Grouped_Entry {
			Name: "chat",

			Source: "preview-src/chat/index.ts",
		},
		super::Grouped_Entry {
			Name: "diagram-editor",

			Source: "preview-src/chat/index-editor.ts",
		},
	];

	Rows.into_iter()
		.map(|Row| {
			Common::NoticeSupport::Wrap_Preset::<
				WebviewGroupedBundleKind,
				WebviewGroupedBundlePreset,
			>(format!("WebviewGroupedBundle@{}", Row.Name), Row)
		})
		.collect()
}

/// The validated grouped mermaid webview entries in emission order.
pub(crate) fn WebviewGroupedBundle_Rows() -> Vec<super::Grouped_Entry> {
	WebviewGroupedBundle_Containers()
		.into_iter()
		.map(|Each| Each.Body)
		.collect()
}

/// One pdf.js CMap copied into the pdf-preview output.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub(crate) struct WebviewPDFCmapKind;

impl Kind for WebviewPDFCmapKind {
	type Body = &'static str;

	type Status = NoticeStatus::Enum;

	type Authority = String;

	type Rule = RuleFields;

	type Origin = OriginFields;

	type Measure = ContainerMeasure;

	type Context = ContextFields;

	type Link = LinkFields;

	type Ability = AbilityFields;

	type View = ViewFields;

	type Store = StoreFields;

	type Layout = LayoutFields;

	type Wire = WireFields;

	type Shape = ShapeFields;

	type Channel = Channel;

	type Facets = NoFacets;

	const Name: &'static str = "RestWebviewPdfCmap";

	fn Columns() -> &'static [&'static str] { &["Name"] }

	fn Validate(Row: &Self::Body) -> Result<(), String> {
		if Row.trim().is_empty()
			|| Row.contains('/')
			|| Row.contains('\\')
			|| Row.contains("..")
		{
			Err(format!("pdf CMap name `{Row}` must be a flat contained name"))
		} else {
			Ok(())
		}
	}
}

/// Wrap every pdf.js CMap name as an `Container<WebviewPDFCmapKind>`.
pub(crate) fn WebviewPdfCmap_Containers() -> Vec<Container<WebviewPDFCmapKind>>
{
	let Rows: [&'static str; 8] = [
		"UniJIS-UCS2-H",
		"Adobe-Japan1-UCS2",
		"UniGB-UCS2-H",
		"Adobe-GB1-UCS2",
		"UniCNS-UCS2-H",
		"Adobe-CNS1-UCS2",
		"UniKS-UCS2-H",
		"Adobe-Korea1-UCS2",
	];

	Rows.into_iter()
		.map(|Row| {
			Common::NoticeSupport::Wrap_Preset::<
				WebviewPDFCmapKind,
				WebviewPdfCmapPreset,
			>(format!("WebviewPdfCmap@{Row}"), Row)
		})
		.collect()
}

/// The validated pdf.js CMap names.
pub(crate) fn WebviewPdfCmap_Rows() -> Vec<&'static str> {
	WebviewPdfCmap_Containers().into_iter().map(|Each| Each.Body).collect()
}

/// One pdf.js standard font file copied into the pdf-preview output.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub(crate) struct WebviewPDFFontKind;

impl Kind for WebviewPDFFontKind {
	type Body = &'static str;

	type Status = NoticeStatus::Enum;

	type Authority = String;

	type Rule = RuleFields;

	type Origin = OriginFields;

	type Measure = ContainerMeasure;

	type Context = ContextFields;

	type Link = LinkFields;

	type Ability = AbilityFields;

	type View = ViewFields;

	type Store = StoreFields;

	type Layout = LayoutFields;

	type Wire = WireFields;

	type Shape = ShapeFields;

	type Channel = Channel;

	type Facets = NoFacets;

	const Name: &'static str = "RestWebviewPdfFont";

	fn Columns() -> &'static [&'static str] { &["Name"] }

	fn Validate(Row: &Self::Body) -> Result<(), String> {
		if Contained(Row) {
			Ok(())
		} else {
			Err(format!(
				"pdf standard font `{Row}` must be a contained relative path"
			))
		}
	}
}

/// Wrap every pdf.js standard font as an `Container<WebviewPDFFontKind>`.
pub(crate) fn WebviewPdfFont_Containers() -> Vec<Container<WebviewPDFFontKind>>
{
	let Rows: [&'static str; 3] =
		["FoxitSymbol.pfb", "FoxitDingbats.pfb", "LICENSE_FOXIT"];

	Rows.into_iter()
		.map(|Row| {
			Common::NoticeSupport::Wrap_Preset::<
				WebviewPDFFontKind,
				WebviewPdfFontPreset,
			>(format!("WebviewPdfFont@{Row}"), Row)
		})
		.collect()
}

/// The validated pdf.js standard font names.
pub(crate) fn WebviewPdfFont_Rows() -> Vec<&'static str> {
	WebviewPdfFont_Containers().into_iter().map(|Each| Each.Body).collect()
}

crate::Define_Rest_Preset!(
	WebviewBundlePreset,
	"Extension",
	"All",
	"Rest.Extension.Webview"
);

crate::Define_Rest_Preset!(
	WebviewGroupedBundlePreset,
	"Extension",
	"All",
	"Rest.Extension.Webview.Mermaid"
);

crate::Define_Rest_Preset!(
	WebviewPdfCmapPreset,
	"Extension",
	"All",
	"Rest.Extension.Webview.Pdf"
);

crate::Define_Rest_Preset!(
	WebviewPdfFontPreset,
	"Extension",
	"All",
	"Rest.Extension.Webview.Pdf"
);

#[cfg(test)]
mod Tests {
	use Common::Notice::{ContainerRow as _, Kind as _};

	fn Assert_Valid<Subject: Common::Notice::ContainerRow>(
		Rows: Vec<Common::Notice::Container<Subject>>,
	) {
		assert!(!Subject::Row_Is_Empty(&Rows), "{}", Subject::Name);

		assert!(Subject::Row_Count(&Rows).As_U64() > 0, "{}", Subject::Name);

		for Row in Rows {
			assert!(Subject::Validate(&Row.Body).is_ok(), "{}", Row.NoticeID);
		}
	}

	#[test]
	fn Webview_Tables_Project_To_Valid_Containers() {
		Assert_Valid(super::WebviewBundle_Containers());

		Assert_Valid(super::WebviewGroupedBundle_Containers());

		Assert_Valid(super::WebviewPdfCmap_Containers());

		Assert_Valid(super::WebviewPdfFont_Containers());

		assert!(
			super::WebviewBundle_Rows()
				.iter()
				.all(|Row| !Row.Extension.is_empty())
		);
	}

	#[test]
	fn Invalid_Webview_Rows_Are_Rejected() {
		assert!(
			super::WebviewBundleKind::Validate(&super::super::Entry {
				Extension: "",
				Source: "src/index.ts",
				Destination: "renderer-out/index.js",
				Module: true,
				Alias: None,
				Shim: None,
			})
			.is_err()
		);

		assert!(
			super::WebviewBundleKind::Validate(&super::super::Entry {
				Extension: "x",
				Source: "../escape.ts",
				Destination: "out/x.js",
				Module: true,
				Alias: None,
				Shim: None,
			})
			.is_err()
		);

		assert!(
			super::WebviewGroupedBundleKind::Validate(
				&super::super::Grouped_Entry {
					Name: "bad/name",
					Source: "preview-src/x.ts",
				}
			)
			.is_err()
		);

		assert!(super::WebviewPDFCmapKind::Validate(&"../x").is_err());

		assert!(super::WebviewPDFFontKind::Validate(&"").is_err());
	}

	crate::Define_Rest_Law_Test!(
		Law_Webview_Bundle,
		super::WebviewBundle_Containers,
		super::WebviewBundleKind
	);

	crate::Define_Rest_Law_Test!(
		Law_Webview_GroupedBundle,
		super::WebviewGroupedBundle_Containers,
		super::WebviewGroupedBundleKind
	);

	crate::Define_Rest_Law_Test!(
		Law_Webview_PdfCmap,
		super::WebviewPdfCmap_Containers,
		super::WebviewPDFCmapKind
	);

	crate::Define_Rest_Law_Test!(
		Law_Webview_PdfFont,
		super::WebviewPdfFont_Containers,
		super::WebviewPDFFontKind
	);
}

use Common::Notice::{
	AbilityFields,
	Channel,
	Container,
	ContainerMeasure,
	ContextFields,
	Kind,
	LayoutFields,
	LinkFields,
	NoFacets,
	NoticeStatus,
	OriginFields,
	RuleFields,
	ShapeFields,
	StoreFields,
	ViewFields,
	WireFields,
};
