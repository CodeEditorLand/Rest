//! # Extension::Webview::Schema: built-in webview bundle and pdf.js asset tables as Schema + Instance<S: Schema>
//!
//! ## Contract
//!
//! - Every built-in webview bundle entry (`WebviewBundleSchema`), grouped
//!   mermaid webview entry (`WebviewGroupedBundleSchema`) and pdf.js asset name
//!   (`WebviewPdfCmapSchema`, `WebviewPdfFontSchema`) is a
//!   `Common::Surface::Schema::Schema` implementation whose `Row` is the
//!   existing `super::Entry` / `super::Grouped_Entry` / string row; no parallel
//!   row type is declared here.
//! - `*_Instances()` wrap the rows as `Instance<S>` with typed `Policy` and
//!   `Provenance`; `*_Rows()` return the validated row projections the webview
//!   builder consumes. The rows mirror the pinned upstream extension
//!   `esbuild*.mts` webview configurations and are typed/validated here instead
//!   of living as raw hand const lists in `Webview.rs`.
//! - `Validate` refuses empty/contained-path violations and malformed aliases
//!   or shims (mechanism: segment checks).
//!
//! ## Limits
//!
//! - In-memory schema projection only; extracting these entries directly from
//!   the selected upstream checkout's `esbuild*.mts` files is the remaining
//!   version-agnostic fact-derivation follow-up (task-50/121 family).

use Common::Surface::Graph::{Kind, NodeKind};
use Common::Surface::Schema::{Instance, Policy, Provenance, Schema as SurfaceSchema};

fn Provenance_Of(Generator:&str) -> Provenance::Struct {
	Provenance::Struct {
		Generator:Generator.to_string(),

		Upstream_Version:String::new(),

		Upstream_Digest:String::new(),

		Certificate:String::new(),
	}
}

fn Policy_Of(Capability:&str) -> Policy::Struct {
	Policy::Struct {
		Reply:String::new(),

		Effect:String::new(),

		Guard:String::from("Policy"),

		Scope:String::from("Global"),

		Capability:Capability.to_string(),

		Tier:String::from("All"),
	}
}

fn Contained(Relative:&str) -> bool {
	!Relative.is_empty()
		&& !Relative.starts_with('/')
		&& !Relative
			.split('/')
			.any(|Segment| Segment.is_empty() || Segment == "..")
}

/// One built-in webview bundle entry.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub(crate) struct WebviewBundleSchema;

impl Kind for WebviewBundleSchema {
	type Row = super::Entry;

	const Kind:NodeKind::Enum = NodeKind::Enum::Policy;
}

impl SurfaceSchema for WebviewBundleSchema {
	type Policy = Policy::Struct;

	type Provenance = Provenance::Struct;

	const Name:&'static str = "RestWebviewBundle";

	fn Columns() -> &'static [&'static str] {
		&["Extension", "Source", "Destination", "Module", "Alias", "Shim"]
	}

	fn Validate(Row:&Self::Row) -> Result<(), String> {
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
				return Err(String::from("webview bundle alias must not be empty"));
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

/// Wrap every built-in webview bundle entry as an `Instance<WebviewBundleSchema>`.
pub(crate) fn WebviewBundle_Instances() -> Vec<Instance<WebviewBundleSchema>> {
	let Rows:[super::Entry; 7] = [
		super::Entry {
			Extension:"notebook-renderers",

			Source:"src/index.ts",

			Destination:"renderer-out/index.js",

			Module:true,

			Alias:None,

			Shim:None,
		},
		super::Entry {
			Extension:"ipynb",

			Source:"notebook-src/cellAttachmentRenderer.ts",

			Destination:"notebook-out/cellAttachmentRenderer.js",

			Module:true,

			Alias:None,

			Shim:None,
		},
		super::Entry {
			Extension:"ipynb",

			Source:"out/notebookSerializerWorker.web.js",

			Destination:"dist/browser/notebookSerializerWorker.js",

			Module:false,

			Alias:None,

			Shim:None,
		},
		super::Entry {
			Extension:"markdown-language-features",

			Source:"notebook/index.ts",

			Destination:"notebook-out/index.js",

			Module:true,

			Alias:None,

			Shim:None,
		},
		super::Entry {
			Extension:"markdown-math",

			Source:"notebook/katex.ts",

			Destination:"notebook-out/katex.js",

			Module:true,

			Alias:Some("katex"),

			Shim:None,
		},
		super::Entry {
			Extension:"markdown-language-features",

			Source:"preview-src/index.ts",

			Destination:"media/index.js",

			Module:true,

			Alias:None,

			Shim:Some(("lodash.throttle", super::THROTTLE_SHIM)),
		},
		super::Entry {
			Extension:"simple-browser",

			Source:"preview-src/index.ts",

			Destination:"media/index.js",

			Module:true,

			Alias:None,

			Shim:None,
		},
	];

	Rows.into_iter()
		.map(|Row| {
			Instance::With_Policy(
				format!("WebviewBundle@{}:{}", Row.Extension, Row.Source),

				Row,

				Policy_Of("Extension"),

				Provenance_Of("Rest.Extension.Webview"),
			)
		})
		.collect()
}

/// The validated built-in webview bundle entries in emission order.
pub(crate) fn WebviewBundle_Rows() -> Vec<super::Entry> {
	WebviewBundle_Instances()
		.into_iter()
		.map(|Each| Each.Row)
		.collect()
}

/// One grouped mermaid-markdown-features webview script entry.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub(crate) struct WebviewGroupedBundleSchema;

impl Kind for WebviewGroupedBundleSchema {
	type Row = super::Grouped_Entry;

	const Kind:NodeKind::Enum = NodeKind::Enum::Policy;
}

impl SurfaceSchema for WebviewGroupedBundleSchema {
	type Policy = Policy::Struct;

	type Provenance = Provenance::Struct;

	const Name:&'static str = "RestWebviewGroupedBundle";

	fn Columns() -> &'static [&'static str] {
		&["Name", "Source"]
	}

	fn Validate(Row:&Self::Row) -> Result<(), String> {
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

/// Wrap every grouped mermaid webview entry as an `Instance<WebviewGroupedBundleSchema>`.
pub(crate) fn WebviewGroupedBundle_Instances(
) -> Vec<Instance<WebviewGroupedBundleSchema>> {
	let Rows:[super::Grouped_Entry; 5] = [
		super::Grouped_Entry {
			Name:"markdown-preview",

			Source:"preview-src/markdown/index.ts",
		},
		super::Grouped_Entry {
			Name:"notebook",

			Source:"preview-src/notebook/index.ts",
		},
		super::Grouped_Entry {
			Name:"markdown-editor",

			Source:"preview-src/markdownEditor/index.ts",
		},
		super::Grouped_Entry {
			Name:"chat",

			Source:"preview-src/chat/index.ts",
		},
		super::Grouped_Entry {
			Name:"diagram-editor",

			Source:"preview-src/chat/index-editor.ts",
		},
	];

	Rows.into_iter()
		.map(|Row| {
			Instance::With_Policy(
				format!("WebviewGroupedBundle@{}", Row.Name),

				Row,

				Policy_Of("Extension"),

				Provenance_Of("Rest.Extension.Webview.Mermaid"),
			)
		})
		.collect()
}

/// The validated grouped mermaid webview entries in emission order.
pub(crate) fn WebviewGroupedBundle_Rows() -> Vec<super::Grouped_Entry> {
	WebviewGroupedBundle_Instances()
		.into_iter()
		.map(|Each| Each.Row)
		.collect()
}

/// One pdf.js CMap copied into the pdf-preview output.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub(crate) struct WebviewPdfCmapSchema;

impl Kind for WebviewPdfCmapSchema {
	type Row = &'static str;

	const Kind:NodeKind::Enum = NodeKind::Enum::Policy;
}

impl SurfaceSchema for WebviewPdfCmapSchema {
	type Policy = Policy::Struct;

	type Provenance = Provenance::Struct;

	const Name:&'static str = "RestWebviewPdfCmap";

	fn Columns() -> &'static [&'static str] {
		&["Name"]
	}

	fn Validate(Row:&Self::Row) -> Result<(), String> {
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

/// Wrap every pdf.js CMap name as an `Instance<WebviewPdfCmapSchema>`.
pub(crate) fn WebviewPdfCmap_Instances() -> Vec<Instance<WebviewPdfCmapSchema>> {
	let Rows:[&'static str; 8] = [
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
			Instance::With_Policy(
				format!("WebviewPdfCmap@{Row}"),

				Row,

				Policy_Of("Extension"),

				Provenance_Of("Rest.Extension.Webview.Pdf"),
			)
		})
		.collect()
}

/// The validated pdf.js CMap names.
pub(crate) fn WebviewPdfCmap_Rows() -> Vec<&'static str> {
	WebviewPdfCmap_Instances()
		.into_iter()
		.map(|Each| Each.Row)
		.collect()
}

/// One pdf.js standard font file copied into the pdf-preview output.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub(crate) struct WebviewPdfFontSchema;

impl Kind for WebviewPdfFontSchema {
	type Row = &'static str;

	const Kind:NodeKind::Enum = NodeKind::Enum::Policy;
}

impl SurfaceSchema for WebviewPdfFontSchema {
	type Policy = Policy::Struct;

	type Provenance = Provenance::Struct;

	const Name:&'static str = "RestWebviewPdfFont";

	fn Columns() -> &'static [&'static str] {
		&["Name"]
	}

	fn Validate(Row:&Self::Row) -> Result<(), String> {
		if Contained(Row) {
			Ok(())
		} else {
			Err(format!(
				"pdf standard font `{Row}` must be a contained relative path"
			))
		}
	}
}

/// Wrap every pdf.js standard font as an `Instance<WebviewPdfFontSchema>`.
pub(crate) fn WebviewPdfFont_Instances() -> Vec<Instance<WebviewPdfFontSchema>> {
	let Rows:[&'static str; 3] =
		["FoxitSymbol.pfb", "FoxitDingbats.pfb", "LICENSE_FOXIT"];

	Rows.into_iter()
		.map(|Row| {
			Instance::With_Policy(
				format!("WebviewPdfFont@{Row}"),

				Row,

				Policy_Of("Extension"),

				Provenance_Of("Rest.Extension.Webview.Pdf"),
			)
		})
		.collect()
}

/// The validated pdf.js standard font names.
pub(crate) fn WebviewPdfFont_Rows() -> Vec<&'static str> {
	WebviewPdfFont_Instances()
		.into_iter()
		.map(|Each| Each.Row)
		.collect()
}

#[cfg(test)]
mod Tests {
	use Common::Surface::Schema::Knowledge;

	#[test]
	fn Webview_Tables_Project_To_Valid_Catalogs() {
		assert_eq!(super::WebviewBundle_Instances().len(), 7);

		assert!(Knowledge::<super::WebviewBundleSchema>::From(super::WebviewBundle_Instances(), "1", "All", "Rest.Extension.Webview", "Default").Validate().is_ok());

		assert_eq!(super::WebviewGroupedBundle_Instances().len(), 5);

		assert!(
			Knowledge::<super::WebviewGroupedBundleSchema>::From(super::WebviewGroupedBundle_Instances(), "1", "All", "Rest.Extension.Webview", "Default")
				.Validate()
				.is_ok()
		);

		assert_eq!(super::WebviewPdfCmap_Instances().len(), 8);

		assert!(Knowledge::<super::WebviewPdfCmapSchema>::From(super::WebviewPdfCmap_Instances(), "1", "All", "Rest.Extension.Webview", "Default").Validate().is_ok());

		assert_eq!(super::WebviewPdfFont_Instances().len(), 3);

		assert!(Knowledge::<super::WebviewPdfFontSchema>::From(super::WebviewPdfFont_Instances(), "1", "All", "Rest.Extension.Webview", "Default").Validate().is_ok());
	}

	#[test]
	fn Invalid_Webview_Rows_Are_Rejected() {
		use Common::Surface::Schema::Schema as _;

		assert!(
			super::WebviewBundleSchema::Validate(&super::super::Entry {
				Extension:"",

				Source:"src/index.ts",

				Destination:"renderer-out/index.js",

				Module:true,

				Alias:None,

				Shim:None,
			})
			.is_err()
		);

		assert!(
			super::WebviewBundleSchema::Validate(&super::super::Entry {
				Extension:"x",

				Source:"../escape.ts",

				Destination:"out/x.js",

				Module:true,

				Alias:None,

				Shim:None,
			})
			.is_err()
		);

		assert!(
			super::WebviewGroupedBundleSchema::Validate(&super::super::Grouped_Entry {
				Name:"bad/name",

				Source:"preview-src/x.ts",
			})
			.is_err()
		);

		assert!(super::WebviewPdfCmapSchema::Validate(&"../x").is_err());

		assert!(super::WebviewPdfFontSchema::Validate(&"").is_err());
	}
}
