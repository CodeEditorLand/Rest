//! # Bundle::ResourceTable::Model: the typed resource-table document
//!
//! ## Contract
//!
//! - `Variant`: the resource family one row materializes (`copy`, `document`,
//!   `script`, `style`, `sourcemap`, `font`, `image`, `wasm`, `json`, `worker`,
//!   `nls`, `product`, `asset`, `codicon`, `theme`, `webview` or `constant`).
//! - `Mode`: how the row reaches its consumer (`disk`, `embed`, `includeBytes`,
//!   `includeString` or `constant`).
//! - `Row`: one resource - `Host`, `Source`, `Variant`, `Destination`, `Mode`,
//!   `Kind`, bare `MIME`, `Route`, byte length and optional lowercase SHA-256.
//! - `Table`: the `land.rest.resource-table.v1` document - schema, canonical
//!   metadata `Digest`, sorted `Rows`, `Count` and `TotalBytes`.
//!
//! ## Limits
//!
//! - Metadata only: the table never embeds bytes; `Render` emits the Rust
//!   constants that `include_bytes!`/`include_str!` a materialized tree.

/// The resource-table schema identifier.
pub const SCHEMA:&str = "land.rest.resource-table.v1";

/// The resource family one row materializes.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum Variant {

	/// A generic copied resource.
	#[serde(rename = "copy")]
	Copy,

	/// An HTML document.
	#[serde(rename = "document")]
	Document,

	/// A JavaScript module.
	#[serde(rename = "script")]
	Script,

	/// A stylesheet.
	#[serde(rename = "style")]
	Style,

	/// A source map.
	#[serde(rename = "sourcemap")]
	Sourcemap,

	/// A font file.
	#[serde(rename = "font")]
	Font,

	/// An image.
	#[serde(rename = "image")]
	Image,

	/// A WebAssembly module.
	#[serde(rename = "wasm")]
	WASM,

	/// A JSON document.
	#[serde(rename = "json")]
	JSON,

	/// A worker entry.
	#[serde(rename = "worker")]
	Worker,

	/// An NLS message bundle.
	#[serde(rename = "nls")]
	NLS,

	/// A product manifest.
	#[serde(rename = "product")]
	Product,

	/// A generic binary or text asset.
	#[serde(rename = "asset")]
	Asset,

	/// A codicon stylesheet, font or glyph asset.
	#[serde(rename = "codicon")]
	Codicon,

	/// A shipped theme contribution.
	#[serde(rename = "theme")]
	Theme,

	/// A webview asset.
	#[serde(rename = "webview")]
	Webview,

	/// A generated Rust constant value.
	#[serde(rename = "constant")]
	Constant,
}

impl Variant {

	/// The stable string spelling used by the digest and generated output.
	pub fn As_Str(&self) -> &'static str {
		match self {
			Self::Copy => "copy",

			Self::Document => "document",

			Self::Script => "script",

			Self::Style => "style",

			Self::Sourcemap => "sourcemap",

			Self::Font => "font",

			Self::Image => "image",

			Self::WASM => "wasm",

			Self::JSON => "json",

			Self::Worker => "worker",

			Self::NLS => "nls",

			Self::Product => "product",

			Self::Asset => "asset",

			Self::Codicon => "codicon",

			Self::Theme => "theme",

			Self::Webview => "webview",

			Self::Constant => "constant",
		}
	}

	/// Parse one stable variant spelling.
	pub fn Parse(Value:&str) -> Option<Self> {
		match Value {
			"copy" => Some(Self::Copy),

			"document" => Some(Self::Document),

			"script" => Some(Self::Script),

			"style" => Some(Self::Style),

			"sourcemap" => Some(Self::Sourcemap),

			"font" => Some(Self::Font),

			"image" => Some(Self::Image),

			"wasm" => Some(Self::WASM),

			"json" => Some(Self::JSON),

			"worker" => Some(Self::Worker),

			"nls" => Some(Self::NLS),

			"product" => Some(Self::Product),

			"asset" => Some(Self::Asset),

			"codicon" => Some(Self::Codicon),

			"theme" => Some(Self::Theme),

			"webview" => Some(Self::Webview),

			"constant" => Some(Self::Constant),

			_ => None,
		}
	}
}

/// How a resource row reaches its consumer.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum Mode {

	/// A file copied beside the executable under the host resource root.
	#[serde(rename = "disk")]
	Disk,

	/// A file embedded in the Tauri frontend asset map.
	#[serde(rename = "embed")]
	Embed,

	/// Bytes included in a generated Rust module with `include_bytes!`.
	#[serde(rename = "includeBytes")]
	Include_Bytes,

	/// Text included in a generated Rust module with `include_str!`.
	#[serde(rename = "includeString")]
	Include_String,

	/// A generated Rust string constant carrying `Destination` as its value.
	#[serde(rename = "constant")]
	Constant,
}

impl Mode {

	/// The stable string spelling used by the digest and generated output.
	pub fn As_Str(&self) -> &'static str {
		match self {
			Self::Disk => "disk",

			Self::Embed => "embed",

			Self::Include_Bytes => "includeBytes",

			Self::Include_String => "includeString",

			Self::Constant => "constant",
		}
	}

	/// Parse one stable mode spelling.
	pub fn Parse(Value:&str) -> Option<Self> {
		match Value {
			"disk" => Some(Self::Disk),

			"embed" => Some(Self::Embed),

			"includeBytes" => Some(Self::Include_Bytes),

			"includeString" => Some(Self::Include_String),

			"constant" => Some(Self::Constant),

			_ => None,
		}
	}
}

/// One resource row: source address, generated variant and destination.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Row {

	/// The host adapter the row belongs to (`Tauri`, `Tauri-Embed`,
	/// `Tauri-Server`, `Node`, `Sky`, `Frontend` or `Bundle`).
	pub Host:String,

	/// The source address: repo-relative for a host row, tree-relative for a
	/// graph row.
	pub Source:String,

	/// The resource family.
	pub Variant:Variant,

	/// The destination relative to the host resource root or materialized
	/// tree root, with `/` separators.
	pub Destination:String,

	/// How the row reaches its consumer.
	pub Mode:Mode,

	/// The generic asset kind (`document`, `script`, `style`, `font`, ...).
	pub Kind:String,

	/// The bare media type for the destination path.
	#[serde(rename = "mime")]
	pub MIME:String,

	/// The route the embedded handler serves the destination through.
	pub Route:String,

	/// The file's byte length (0 for an unexpanded host root).
	pub Bytes:u64,

	/// The lowercase SHA-256 hex digest of the file's bytes when known.
	#[serde(
		default,
		rename = "sha256",
		skip_serializing_if = "Option::is_none"
	)]
	pub SHA256:Option<String>,
}

/// One typed resource table.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Table {
	/// The table schema identifier (`land.rest.resource-table.v1`).
	pub Schema:String,

	/// Lowercase SHA-256 over the canonical metadata lines of `Rows`.
	pub Digest:String,

	/// Every resource row, sorted by `(Host, Destination)`.
	pub Rows:Vec<Row>,

	/// The number of rows in the table.
	pub Count:usize,

	/// The sum of `Bytes` over every row.
	pub TotalBytes:u64,
}

use serde::{Deserialize, Serialize};
