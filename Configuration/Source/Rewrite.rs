//! # Rewrite: the text rewrites that keep upstream modules resolving under Land
//!
//! ## Contract
//!
//! - `Witness() -> Placement`: the placement this product currently realises.
//! - `Outcome`: `Rewritten(Text)`, `AlreadyPresent`, or `Absent`.
//! - `Placement`: the application and extension paths, scheme and file-scheme
//!   facts the rewrites read.
//! - `MUST NOT` repeat deployment facts per rewrite: `Placement` is one value
//!   and `Witness` is the one product that realises it (mechanism: shared
//!   `Placement` value).
//! - Refuses a construction that is absent as `Absent`, so the caller can
//!   refuse the build rather than ship a module that resolves nowhere.
//! - Refuses a second rewrite: each family's marker is the evidence.
//!
//! ## Limits
//!
//! - Applies no rewrite itself; `Loader`, `Worker`, `Icon` and `OutputFolder`
//!   own the four rewrites and `Program` owns the emitted shapes and program
//!   tables.
//!
//! Cohesive mechanism: `Outcome`, `Placement` and `Witness` are shared by the
//! four rewrite modules declared here; `Program` owns the emitted shapes.
//!
//! Because: upstream resolves its resources through a scheme and loader base
//! URL that Land serves from an origin under `/Static/Application/`.

pub mod Drag;

pub mod Asset;

pub mod Builtin;

pub mod Search;

pub mod Telemetry;

pub mod ExtHostShim;

pub mod Program;

pub mod Payload;

pub mod Product;

pub mod Terminal;

pub mod Webview;

pub mod Icon;

pub mod Loader;

pub mod OutputFolder;

pub mod Worker;

/// Include one compiled rewrite source from
/// `OUT_DIR/Rewrite/<Module>/<Path>.js`.
macro_rules! Compiled {
	($Module:literal, $Path:literal) => {
		include_str!(concat!(
			env!("OUT_DIR"),
			"/Rewrite/",
			$Module,
			"/",
			$Path,
			".js"
		))
	};
}

pub(crate) use Compiled;

/// Read one compiled rewrite program from the live payload directory when a
/// watch session set `RestPayloadDir`, else the compile-time embedded copy.
///
/// The watch writes a changed `.ts` under `Rewrite/` to
/// `<RestPayloadDir>/Program/<Module>/<Path>.js` (`Program/` stripped, so
/// `Program` module sources land at `<RestPayloadDir>/Program/<Path>.js`).
pub fn Live_Compiled(Module:&str, Path:&str, Embedded:&'static str) -> String {
	if let Some(Dir) = Payload::Live_Dir() {
		let Relative = match Module {
			"Program" => format!("{Path}.js"),

			_ => format!("{Module}/{Path}.js"),
		};

		let At = Dir.join("Program").join(Relative);

		if let Ok(Text) = std::fs::read_to_string(At) {
			return Text;
		}
	}

	Embedded.to_string()
}

/// Include one compiled source script from `OUT_DIR/<Path>.js`.
macro_rules! Script {
	($Path:literal) => {
		include_str!(concat!(env!("OUT_DIR"), "/", $Path, ".js"))
	};
}

pub(crate) use Script;

/// What one rewrite did.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Outcome {
	/// The module with the rewrite applied.
	Rewritten(String),

	/// The marker was already present.
	AlreadyPresent,

	/// The rewrite did not apply: construction absent, anchor ambiguous or
	/// stale, or module not owned.
	Absent,
}

/// Where the realized product puts its resources, and under which schemes.
///
/// These are deployment facts, not compiler facts; one value keeps a layout
/// change from being applied in only one rewrite.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Placement {
	/// Where application resources are served from.
	pub Application:&'static str,

	/// Where extension resources are served from.
	pub Extension:&'static str,

	/// The scheme upstream uses for its own resources.
	pub Scheme:&'static str,

	/// The host file-URI representation.
	pub FileScheme:&'static str,
}

/// The placement this product currently realises.
pub fn Witness() -> Placement {
	Placement {
		Application:"/Static/Application/",

		Extension:"/Extension/",

		FileScheme:"file:///",

		Scheme:"vscode-file://vscode-app/",
	}
}
