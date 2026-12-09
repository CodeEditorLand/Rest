//! # Rewrite: the workbench loader's base URL, selected by its shape
//!
//! ## What this is
//!
//! Finds the `new URL(\`.../out/\`)` construction that the workbench loader
//! uses to resolve its own modules and replaces it with an origin-relative
//! base. `Absent` when the construction is not there; `AlreadyPresent` when the
//! marker is.
//!
//! ## Why it exists
//!
//! The transform this replaces matched the emitted text of a template literal
//! containing a call, so any change to the argument's formatting skipped the
//! rewrite and the loader kept resolving through a scheme the product does not
//! serve. The construction is a `NewExpression` with one template-literal
//! argument whose last chunk ends in `/out/`; that shape is checkable.
//!
//! ## What it refuses
//!
//! - A construction that is absent: `Absent`, so the caller can refuse the
//!   build rather than ship a loader that resolves nowhere.
//! - A second rewrite: the marker is the evidence.
//! - A parse with errors: the diagnostics are returned.
//!
//! Implementation detail: only the first matching `new URL` is replaced. The
//! loader has one, and replacing several would silently rewrite unrelated
//! resolutions of the same shape.

use oxc_allocator::Allocator;
use oxc_ast::ast::{Argument, Expression, NewExpression};
use oxc_ast_visit::{Visit, walk::walk_new_expression};
use oxc_parser::Parser;
use oxc_span::{GetSpan, SourceType};

use crate::Patch;

/// The marker the rewritten module carries.
pub const Marker:&str = "/* __LAND_WORKBENCH_BASE_URL_REWRITTEN__ */";

/// The replacement expression.
pub const Replacement:&str =
	"new URL(location.origin + \"/Static/Application/\")";

/// The module this operation owns.
pub const Module:&str = "vs/code/electron-browser/workbench/workbench.js";

/// What one rewrite did.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Outcome {
	/// The module with the base URL rewritten.
	Rewritten(String),

	/// The marker was already present.
	AlreadyPresent,

	/// The construction was not found.
	Absent,
}

/// Collects the span of the first matching `new URL` argument.
struct Collector<'a> {
	Text:&'a str,

	Found:Option<(usize, usize)>,
}

impl<'a, 'ast> Visit<'ast> for Collector<'a> {
	fn visit_new_expression(&mut self, Node:&NewExpression<'ast>) {
		match self.Found {
			Some(_) => {},

			None => self.Match(Node),
		}

		walk_new_expression(self, Node);
	}
}

impl<'a> Collector<'a> {
	/// Record the span when the node is the loader's base URL.
	fn Match(&mut self, Node:&NewExpression) {
		let Callee = match &Node.callee {
			Expression::Identifier(Each) => Each.name == "URL",

			_ => false,
		};

		match Callee {
			true => {},

			false => {
				return;
			},
		}

		let Argument = match Node.arguments.first() {
			Some(Each) => Each,

			None => {
				return;
			},
		};

		let Out = match Argument {
			Argument::TemplateLiteral(Each) => {
				match Each.quasis.last() {
					Some(Each) => Each.value.raw.as_str().contains("/out/"),

					None => false,
				}
			},

			_ => false,
		};

		match Out {
			true => {},

			false => {
				return;
			},
		}

		let Span = Node.span();

		self.Found = Some((Span.start as usize, Span.end as usize));
	}
}

/// Rewrite the loader's base URL, or report that it is not there.
pub fn Fn(Text:&str, FilePath:&str) -> Result<Outcome, Vec<String>> {
	match Text.contains(Marker) {
		true => {
			return Ok(Outcome::AlreadyPresent);
		},

		false => {},
	}

	let Allocator = Allocator::default();

	let Return =
		Parser::new(&Allocator, Text, SourceType::unambiguous()).parse();

	let Errors:Vec<String> =
		Return.diagnostics.iter().map(|Each| Each.to_string()).collect();

	match Errors.is_empty() {
		true => {},

		false => {
			return Err(Errors);
		},
	}

	let mut Collector = Collector { Text, Found:None };

	Collector.visit_program(&Return.program);

	let (Start, End) = match Collector.Found {
		Some(Each) => Each,

		None => {
			return Ok(Outcome::Absent);
		},
	};

	let Expected = match Text.get(Start..End) {
		Some(Each) => Each.to_string(),

		None => {
			return Err(vec![format!(
				"{}: the construction span is outside the source",
				FilePath
			)]);
		},
	};

	// Only the construction is replaced; the declaration around it keeps its
	// own text, and the statement's `;` is outside the node's span.
	match Patch::Fn(
		Text,
		&[Patch::Edit {
			Start,

			End,

			Expected,

			Replacement:Replacement.to_string(),
		}],
	) {
		Ok(Each) => Ok(Outcome::Rewritten(format!("{}\n{}", Marker, Each))),

		Err(Cause) => Err(vec![format!("{:?}", Cause)]),
	}
}

/// The marker the worker-URL rewrite leaves behind.
pub const WorkerMarker:&str = "/* __LAND_WORKER_URLS_REWRITTEN__ */";

/// Collects every `new URL("<worker entry>", import.meta.url)` construction.
struct Workers<'a> {
	Text:&'a str,

	File:&'a str,

	Found:Vec<(usize, usize, String)>,
}

impl<'a, 'ast> Visit<'ast> for Workers<'a> {
	fn visit_new_expression(&mut self, Node:&NewExpression<'ast>) {
		self.Match(Node);

		walk_new_expression(self, Node);
	}
}

impl<'a> Workers<'a> {
	/// Record one construction when it names a worker entry.
	fn Match(&mut self, Node:&NewExpression) {
		let Callee = match &Node.callee {
			Expression::Identifier(Each) => Each.name == "URL",

			_ => false,
		};

		match Callee {
			true => {},

			false => {
				return;
			},
		};

		let Relative = match Node.arguments.first() {
			Some(Argument::StringLiteral(Each)) => {
				match Each.value.as_str() {
					Some(Each) => Each.to_string(),

					None => {
						return;
					},
				}
			},

			_ => {
				return;
			},
		};

		let Second = match Node.arguments.get(1) {
			Some(Each) => Each,

			None => {
				return;
			},
		};

		let Base = match self
			.Text
			.get(Second.span().start as usize..Second.span().end as usize)
		{
			Some(Each) => Each.trim(),

			None => {
				return;
			},
		};

		match Base == "import.meta.url" {
			true => {},

			false => {
				return;
			},
		};

		let Entry = IsWorkerEntry(&Relative);

		match Entry {
			true => {},

			false => {
				return;
			},
		};

		let Span = Node.span();

		match Resolve(self.File, &Relative) {
			Some(Each) => {
				self.Found.push((
					Span.start as usize,
					Span.end as usize,
					format!(
						"new URL(\"/Static/Application/{}\", location.origin)",
						Each
					),
				))
			},

			None => {},
		}
	}
}

/// Whether a relative URL names a worker entry.
fn IsWorkerEntry(Relative:&str) -> bool {
	let Path = Relative.split('?').next().unwrap_or("");

	Path.ends_with("WorkerMain.ts")
		|| Path.ends_with("WorkerMain.tsx")
		|| Path.ends_with("WorkerMain.js")
		|| Path.ends_with("Iframe.html")
}

/// Resolve a relative worker entry against the module that names it.
fn Resolve(File:&str, Relative:&str) -> Option<String> {
	let Path = Relative.split('?').next().unwrap_or("");

	let Path = match Path.strip_suffix(".ts") {
		Some(Each) => format!("{}.js", Each),

		None => {
			match Path.strip_suffix(".tsx") {
				Some(Each) => format!("{}.js", Each),

				None => Path.to_string(),
			}
		},
	};

	let Directory = File.replace('\\', "/");

	let Directory = match Directory.rfind('/') {
		Some(Each) => Directory[..Each].to_string(),

		None => String::new(),
	};

	let mut Segments:Vec<&str> = Vec::new();

	let Joined = format!("{}/{}", Directory, Path);

	for Each in Joined.split('/') {
		match Each {
			"" | "." => {},

			".." => {
				Segments.pop();
			},

			_ => Segments.push(Each),
		}
	}

	let Joined = Segments.join("/");

	let Trimmed = match Joined.find("Target/Microsoft/VSCode/") {
		Some(Each) => {
			Joined[Each + "Target/Microsoft/VSCode/".len()..].to_string()
		},

		None => Joined,
	};

	match Trimmed.is_empty() {
		true => None,

		false => Some(Trimmed),
	}
}

/// Rewrite every worker-entry URL to an absolute origin-based URL.
pub fn WorkerUrls(Text:&str, FilePath:&str) -> Result<Outcome, Vec<String>> {
	match Text.contains(WorkerMarker) {
		true => {
			return Ok(Outcome::AlreadyPresent);
		},

		false => {},
	}

	let Allocator = Allocator::default();

	let Return =
		Parser::new(&Allocator, Text, SourceType::unambiguous()).parse();

	let Errors:Vec<String> =
		Return.diagnostics.iter().map(|Each| Each.to_string()).collect();

	match Errors.is_empty() {
		true => {},

		false => {
			return Err(Errors);
		},
	}

	let mut Workers = Workers { Text, File:FilePath, Found:Vec::new() };

	Workers.visit_program(&Return.program);

	match Workers.Found.is_empty() {
		true => {
			return Ok(Outcome::Absent);
		},

		false => {},
	}

	let mut Edits:Vec<Patch::Edit> = Vec::new();

	for (Start, End, Replaced) in &Workers.Found {
		let Expected = match Text.get(*Start..*End) {
			Some(Each) => Each.to_string(),

			None => {
				return Err(vec![format!(
					"{}: a construction span is outside the source",
					FilePath
				)]);
			},
		};

		Edits.push(Patch::Edit {
			Start:*Start,

			End:*End,

			Expected,

			Replacement:Replaced.clone(),
		});
	}

	match Patch::Fn(Text, &Edits) {
		Ok(Each) => {
			Ok(Outcome::Rewritten(format!("{}\n{}", WorkerMarker, Each)))
		},

		Err(Cause) => Err(vec![format!("{:?}", Cause)]),
	}
}

/// The chain that turns a scheme URL into an origin URL.
pub const IconChain:&str = concat!(
	".replace(/vscode-file:\\/\\/vscode-app\\/Static\\/Application\\/out\\//g,",
	"(globalThis).location.origin + '/Static/Application/')",
	".replace(/vscode-file:\\/\\/vscode-app\\//g, ",
	"(globalThis).location.origin + '/Extension/')",
	".replace(/file:\\/\\/\\//g, ",
	"(globalThis).location.origin + '/Extension/')",
);

/// The marker the stylesheet module carries.
pub const IconSheetMarker:&str =
	"/* __LAND_ICONS_STYLESHEET_URL_REWRITE_V2__ */";

/// The marker the file-icon-theme module carries.
pub const IconThemeMarker:&str =
	"/* __LAND_FILE_ICON_THEME_URL_REWRITE_V2__ */";

/// Rewrite the URLs a stylesheet emitter bakes into its CSS.
///
/// The chain is appended to the expression that joins the rules, so the URLs
/// are rewritten as the CSS is produced rather than after it is written.
pub fn IconsUrls(Text:&str, FilePath:&str) -> Outcome {
	let Normalised = FilePath.replace('\\', "/");

	let Owned = Normalised.ends_with("iconsStyleSheet.js")
		|| Normalised.ends_with("fileIconThemeData.js");

	match Owned {
		true => {},

		false => return Outcome::Absent,
	}

	let Anchor = match Normalised.ends_with("iconsStyleSheet.js") {
		true => r"rules.join('\n')",

		false => r"cssRules.join('\n')",
	};

	let Stamp = match Normalised.ends_with("iconsStyleSheet.js") {
		true => IconSheetMarker,

		false => IconThemeMarker,
	};

	match crate::Insert::Fn(Text, Anchor, IconChain, Stamp) {
		crate::Insert::Outcome::Inserted(Each) => Outcome::Rewritten(Each),

		crate::Insert::Outcome::AlreadyPresent => Outcome::AlreadyPresent,

		// An ambiguous anchor is refused at the dispatcher: `Absent` is the
		// conservative answer here, and `Realize` turns it into a refusal.
		crate::Insert::Outcome::Absent(_)
		| crate::Insert::Outcome::Ambiguous(_)
		| crate::Insert::Outcome::Stale(_) => Outcome::Absent,
	}
}

/// The marker the output-services module carries.
pub const OutputFolderMarker:&str = "/* __LAND_OUTPUT_FOLDER_CATCH__ */";

/// Swallow the one rejection the output folder creation can raise.
///
/// The folder is created lazily on first channel write, so this rejection has
/// no functional effect; what it does have is an unhandled-rejection report on
/// every window. The anchor is the exact promise shape the build emits, so an
/// upstream change is `Absent` rather than a silent miss.
pub fn OutputFolder(Text:&str) -> Outcome {
	match crate::Insert::Fn(
		Text,
		".then(() => undefined)",
		".catch(() => undefined)",
		OutputFolderMarker,
	) {
		crate::Insert::Outcome::Inserted(Each) => Outcome::Rewritten(Each),

		crate::Insert::Outcome::AlreadyPresent => Outcome::AlreadyPresent,

		// An ambiguous anchor is refused at the dispatcher: `Absent` is the
		// conservative answer here, and `Realize` turns it into a refusal.
		crate::Insert::Outcome::Absent(_)
		| crate::Insert::Outcome::Ambiguous(_)
		| crate::Insert::Outcome::Stale(_) => Outcome::Absent,
	}
}
