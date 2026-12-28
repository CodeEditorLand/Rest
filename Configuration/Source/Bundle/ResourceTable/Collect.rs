//! # Bundle::ResourceTable::Collect: build one resource table from the asset graph and host rows
//!
//! ## Contract
//!
//! - `From_Graph(<Graph>, <Host>) -> Table`: consumes the existing
//!   `Bundle::AssetGraph::Model::Graph` (one node per materialized file) and
//!   produces one row per node - `Source` and `Destination` are the graph path,
//!   `Variant` comes from `ResourceTable::Classify::Fn`, `Mode` is `embed`, and
//!   `Kind`/`MIME`/`Route`/`Bytes`/`SHA256` are the graph metadata. The host
//!   names which materialized tree the graph describes (`Tauri-Embed` for the
//!   embedded frontend, `Bundle` for a workbench bundle).
//! - `From_Host(<Host>) -> Table`: consumes the typed `Host_Entry` rows
//!   (`Store::Interface::Host::Declaration::Entry::Defaults`) for one host and
//!   produces one row per placement - `Source` is the repo-relative `From`,
//!   `Destination` is the host-root-relative `To`, `Mode` is `disk` or `embed`,
//!   and the variant/kind/MIME/route are classified from the destination. Host
//!   rows are roots (directories or files), so `Bytes` is 0 and `SHA256` is
//!   absent.
//! - `From_Hosts() -> Table`: every host's rows in one table.
//! - `From_Frontend() -> Table`: the fixed source-root rows the Tauri frontend
//!   materializer copies into `Target/frontend`; the dynamic `Sky/Target`
//!   page-shell entries are expanded by `Frontend_Sources`.
//! - `Include_From_Graph(<Graph>, <Host>, <Prefix>) -> Table`: the generated
//!   Rust-constant projection of the graph - the hot runtime resources
//!   (documents, NLS bundles, product manifests, codicons, fonts, themes and
//!   webview assets) become `includeString` or `includeBytes` rows whose
//!   `Source` is `<Prefix>/<graph path>`, ready for `Render::Rust` to emit
//!   `include_str!`/`include_bytes!` constants.
//! - `Frontend_Sources(<Base>) -> Vec<(PathBuf, String)>`: expands the one
//!   frontend copy policy - every `Sky/Target` entry except `Static`, then
//!   `FRONTEND_ROOTS` when the source exists - into `(source, destination
//!   prefix)` pairs. `Materialize_Static_Application_At` and `Embedded_Assets`
//!   both consume this plan, so a new source cannot be copied without also
//!   being pruned and validated.
//! - `Hosts() -> Vec<String>`: the distinct host ids in sorted order.
//!
//! ## Limits
//!
//! - `From_Graph` trusts the graph's metadata; it does not re-read or hash
//!   files.
//! - `From_Host` classifies the destination path only; a directory row has no
//!   file length and no content digest.
//! - `Frontend_Sources` follows the existing materializer semantics: a missing
//!   `Sky/Target` contributes no page-shell entries and a missing fixed source
//!   is skipped; it never creates a source file.

/// One fixed source root materialized into the embedded frontend.
pub struct Frontend_Root {

	/// Source path relative to `Element/Mountain`.
	pub Source:&'static str,

	/// Destination prefix relative to `Target/frontend`.
	pub Destination:&'static str,
}

/// The fixed source roots of the embedded frontend (the `Sky/Target` page
/// shell is expanded dynamically from the directory).
pub const FRONTEND_ROOTS:&[Frontend_Root] = &[
	Frontend_Root {

		Source:"../Rest/Target/Microsoft/VSCode/out/vs",

		Destination:"Static/Application/vs",
	},

	Frontend_Root {

		Source:"../Rest/Target/Microsoft/VSCode/extensions",

		Destination:"Static/Application/extensions",
	},

	Frontend_Root {

		Source:"../Rest/Target/Microsoft/VSCode/extensions.manifest.json",

		Destination:"Static/Application/extensions.manifest.json",
	},

	Frontend_Root {

		Source:"../Rest/Target/Microsoft/VSCode/node_modules.asar",

		Destination:"Static/Application/node_modules.asar",
	},

	Frontend_Root {

		Source:"../Rest/Target/Microsoft/VSCode/product.json",

		Destination:"Static/Application/product.json",
	},

	Frontend_Root {

		Source:"../Rest/Target/Microsoft/VSCode/node_modules",

		Destination:"Static/node_modules",
	},

	Frontend_Root {

		Source:"../Rest/Target/Microsoft/VSCode/node_modules",

		Destination:"Static/node_modules.asar",
	},

	Frontend_Root {

		Source:"../Rest/Target/Microsoft/VSCode/extensions",

		Destination:"Static/extensions",
	},

	Frontend_Root {

		Source:"../Rest/Target/Microsoft/VSCode/extensions.manifest.json",

		Destination:"Static/extensions.manifest.json",
	},

	Frontend_Root {

		Source:"../Worker/Target/Worker.js",

		Destination:"Worker.js",
	},

	Frontend_Root { Source:"../Worker/Target/Worker", Destination:"Worker" },

	Frontend_Root {

		Source:"../Worker/Target/Telemetry",

		Destination:"Telemetry",
	},
];

/// Build the resource table of one materialized asset graph.
pub fn From_Graph(Graph:&Graph, Host:&str) -> Table {

	let Rows = Graph
		.Nodes
		.iter()
		.map(|Node| {
			let (Variant, Kind, MIME, Route) = super::Classify::Fn(&Node.Path);

			Row {
				Host:Host.to_string(),

				Source:Node.Path.clone(),

				Variant,

				Destination:Node.Path.clone(),

				Mode:Mode::Embed,

				Kind:Kind.to_string(),

				MIME:MIME.to_string(),

				Route:Route.to_string(),

				Bytes:Node.Bytes,

				SHA256:Node.SHA256.clone(),
			}
		})
		.collect();

	Table::Assemble(Rows)
}

/// Build the resource table of one host's `Host_Entry` rows.
pub fn From_Host(Host:&str) -> Table {

	let Rows = Store::Interface::Host::Declaration::Entry::Defaults()
		.into_iter()
		.filter(|Entry| Entry.Host == Host)
		.map(|Entry| Host_Row(Entry))
		.collect();

	Table::Assemble(Rows)
}

/// Build one resource table from every host's `Host_Entry` rows.
pub fn From_Hosts() -> Table {

	let Rows = Store::Interface::Host::Declaration::Entry::Defaults()
		.into_iter()
		.map(Host_Row)
		.collect();

	Table::Assemble(Rows)
}

/// Build the resource table of the fixed frontend source roots.
pub fn From_Frontend() -> Table {

	let Rows = FRONTEND_ROOTS
		.iter()
		.map(|Root| {
			let (Variant, Kind, MIME, Route) =
				super::Classify::Fn(Root.Destination);

			Row {
				Host:String::from("Frontend"),

				Source:Root.Source.to_string(),

				Variant,

				Destination:Root.Destination.to_string(),

				Mode:Mode::Embed,

				Kind:Kind.to_string(),

				MIME:MIME.to_string(),

				Route:Route.to_string(),

				Bytes:0,

				SHA256:None,
			}
		})
		.collect();

	Table::Assemble(Rows)
}

/// Build the generated Rust-constant projection of one asset graph.
pub fn Include_From_Graph(Graph:&Graph, Host:&str, Prefix:&str) -> Table {

	let Prefix = Prefix.trim_end_matches('/');

	let Rows = Graph
		.Nodes
		.iter()
		.filter_map(|Node| {
			let (Variant, Kind, MIME, Route) = super::Classify::Fn(&Node.Path);

			let Mode = match Variant {
				Variant::Document
				| Variant::NLS
				| Variant::Product
				| Variant::Theme => Mode::Include_String,

				Variant::Codicon | Variant::Webview => {
					match Kind {
						"font" | "image" | "wasm" => Mode::Include_Bytes,

						_ => Mode::Include_String,
					}
				},

				Variant::Font => Mode::Include_Bytes,

				_ => return None,
			};

			let Source = if Prefix.is_empty() {
				Node.Path.clone()
			} else {
				format!("{Prefix}/{}", Node.Path)
			};

			Some(Row {
				Host:Host.to_string(),

				Source,

				Variant,

				Destination:Node.Path.clone(),

				Mode,

				Kind:Kind.to_string(),

				MIME:MIME.to_string(),

				Route:Route.to_string(),

				Bytes:Node.Bytes,

				SHA256:Node.SHA256.clone(),
			})
		})
		.collect();

	Table::Assemble(Rows)
}

/// One `Host_Entry` row as a resource row.
fn Host_Row(Entry:Store::Interface::Host::Declaration::Entry::Type) -> Row {

	let (Variant, Kind, MIME, Route) = super::Classify::Fn(&Entry.To);

	let Mode = match Entry.Mode.as_str() {
		"Embed" => Mode::Embed,

		_ => Mode::Disk,
	};

	Row {
		Host:Entry.Host,

		Source:Entry.From,

		Variant,

		Destination:Entry.To,

		Mode,

		Kind:Kind.to_string(),

		MIME:MIME.to_string(),

		Route:Route.to_string(),

		Bytes:0,

		SHA256:None,
	}
}

/// The distinct host ids in sorted order.
pub fn Hosts() -> Vec<String> {

	let mut Hosts:Vec<String> =
		Store::Interface::Host::Declaration::Entry::Defaults()
			.into_iter()
			.map(|Entry| Entry.Host)
			.collect();

	Hosts.sort();

	Hosts.dedup();

	Hosts
}

/// Expand the one frontend copy policy into `(source, destination prefix)`
/// pairs.
pub fn Frontend_Sources(Base:&Path) -> Vec<(PathBuf, String)> {

	let Sky = Base.join("../Sky/Target");

	let mut Out:Vec<(PathBuf, String)> = Vec::new();

	// `Static` is assembled from the Rest tree below; the Astro output's other
	// entries are the page shell.
	if let Ok(Entries) = std::fs::read_dir(&Sky) {
		for Entry in Entries.flatten() {
			let Name = Entry.file_name().to_string_lossy().into_owned();

			if Name == "Static" {
				continue;
			}

			Out.push((Entry.path(), Name));
		}
	}

	for Root in FRONTEND_ROOTS {
		let Source = Base.join(Root.Source);

		if Source.exists() {
			Out.push((Source, Root.Destination.to_string()));
		}
	}

	Out
}

impl Table {

	/// Fold sorted rows into a table with its count, byte total and digest.
	pub(super) fn Assemble(mut Rows:Vec<Row>) -> Self {
		Rows.sort_by(|Left, Right| {
			(Left.Host.as_str(), Left.Destination.as_str())
				.cmp(&(Right.Host.as_str(), Right.Destination.as_str()))
		});

		let Count = Rows.len();

		let TotalBytes = Rows.iter().map(|Row| Row.Bytes).sum();

		let Digest = super::Digest::Fn(&Rows);

		Self {
			Schema:super::Model::SCHEMA.to_string(),

			Digest,

			Rows,

			Count,

			TotalBytes,
		}
	}
}

use std::path::{Path, PathBuf};

use super::Model::{Mode, Row, Table, Variant};

use crate::Bundle::AssetGraph::Model::Graph;
