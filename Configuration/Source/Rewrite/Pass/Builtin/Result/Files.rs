//! # Rewrite::Pass::Builtin::Result::Files: rewrite the builtin extensions scanners under `Root` to read the manifest

/// Rewrite the builtin extensions scanners under `Root` to read the manifest.
///
/// Both modules are parsed with OXC. The browser scanner's
/// `scanBuiltinExtensions` method is located as a `MethodDefinition` and its
/// span replaced with the compiled `Builtin/Scanner` method. The electron
/// scanner's URI import, `ExtensionsScannerService` binding/export and legacy
/// wrapper statements are located from the AST; the compiled imports are
/// inserted after the URI import and the wrapper is appended at the tail.
pub fn Fn(Root: &Path, Skip: bool) -> Report {
	if Skip {
		return Report::default();
	}

	let mut Report = Report::default();

	let Path = Root.join(
		"vs/workbench/services/extensionManagement/browser/builtinExtensionsScannerService.js",
	);

	if let Ok(Text) = Hosted::Scan::File::Text(&Path) {
		match Browser_Scanner(&Text) {
			Some(Next) => {
				match Hosted::File::Writes::WriteChanged::Fn(&Path, &Next) {
					Ok(true) => {
						let _ = Hosted::Scan::Cache::Invalidate_Any(&Path);

						Report.Written.push(Path)
					},

					Ok(false) => Report.Unchanged += 1,

					Err(Cause) => {
						Report
							.Refused
							.push(format!("{}: {Cause}", Path.display()))
					},
				}
			},

			None => {
				println!(
					"warn\tbuiltin: {} does not parse or does not carry an \
					 async scanBuiltinExtensions() method; the manifest \
					 scanner was not rewritten",
					Path.display()
				);

				Report.Unchanged += 1;
			},
		}
	}

	let Electron = Root.join(
		"vs/workbench/services/extensions/electron-browser/extensionsScannerService.js",
	);

	if let Ok(Text) = Hosted::Scan::File::Text(&Electron) {
		let (ElectronImports, ElectronWrapper) = Electron_Parts();

		match Electron_Scanner(&Text, &ElectronImports, &ElectronWrapper) {
			Some(Next) => {
				match Hosted::File::Writes::WriteChanged::Fn(&Electron, &Next) {
					Ok(true) => {
						let _ = Hosted::Scan::Cache::Invalidate_Any(&Electron);

						Report.Written.push(Electron)
					},

					Ok(false) => Report.Unchanged += 1,

					Err(Cause) => {
						Report
							.Refused
							.push(format!("{}: {Cause}", Electron.display()))
					},
				}
			},

			None => {
				println!(
					"warn\tbuiltin: {} does not parse or does not carry the \
					 Electron scanner URI import and ExtensionsScannerService \
					 export anchors; the manifest scanner was not rewritten",
					Electron.display()
				);

				Report.Unchanged += 1;
			},
		}
	}

	Report
}

/// Replace the browser scanner's `scanBuiltinExtensions` method from the AST.
fn Browser_Scanner(Text: &str) -> Option<String> {
	let Allocator = Allocator::default();

	let Parsed = Syntactic::TypeScript::Parse::File::Fn(
		&Allocator,
		Text,
		"builtinExtensionsScannerService.js",
	);

	if Parsed.diagnostics.has_errors() {
		return None;
	}

	let (Start, End) = crate::Rewrite::Ast::Method_Span::Fn(
		&Parsed.program,
		"scanBuiltinExtensions",
	)?;

	let Body = Replacement()?;

	let Expected = Text.get(Start..End)?.to_string();

	Patch::Fn::Fn(
		Text,
		&[Patch::Edit::PatchEdit { End, Expected, Replacement: Body, Start }],
	)
	.ok()
}

/// Rewrite the electron scanner module, repairing a legacy wrapper if present.
fn Electron_Scanner(
	Text: &str,

	ElectronImports: &str,

	ElectronWrapper: &str,
) -> Option<String> {
	let Allocator = Allocator::default();

	let Parsed = Syntactic::TypeScript::Parse::File::Fn(
		&Allocator,
		Text,
		"extensionsScannerService.js",
	);

	if Parsed.diagnostics.has_errors() {
		return None;
	}

	let Program = &Parsed.program;

	// The marker is a comment in the AST, not a byte search.
	let mut Marker: Option<(usize, usize)> = None;

	for Each in &Program.comments {
		let Span = Each.span;

		let Raw = Text.get(Span.start as usize..Span.end as usize)?;

		if Raw.contains("LAND_BUILTIN_EXTENSIONS_MANIFEST_ELECTRON") {
			Marker = Some((Span.start as usize, Span.end as usize));

			break;
		}
	}

	// The exact import declaration texts the compiled program contributes,
	// parsed once so a legacy repair removes only those declarations.
	let Import_Allocator = Allocator::default();

	let Import_Parsed = Syntactic::TypeScript::Parse::Fn::Fn(
		&Import_Allocator,
		ElectronImports,
		SourceType::mjs(),
	);

	let mut Injected_Imports: Vec<String> = Vec::new();

	if !Import_Parsed.diagnostics.has_errors() {
		for Each in &Import_Parsed.program.body {
			if let Statement::ImportDeclaration(Decl) = Each {
				if let Some(Slice) = ElectronImports
					.get(Decl.span.start as usize..Decl.span.end as usize)
				{
					Injected_Imports.push(Slice.to_string());
				}
			}
		}
	}

	let mut Class_Start: Option<usize> = None;

	let mut URI_Import_End: Option<usize> = None;

	let mut Export_Found = false;

	let mut Wrapper_End: Option<usize> = None;

	let mut Existing_Imports: Vec<(usize, usize)> = Vec::new();

	for Each in &Program.body {
		match Each {
			Statement::ImportDeclaration(Decl) => {
				let Source = Decl.source.value.as_str().unwrap_or("");

				if Source.ends_with("base/common/uri.js") {
					let Has_URI = Decl
						.specifiers
						.as_ref()
						.map(|List| {
							List.iter().any(|Spec| {
								match Spec {
								ImportDeclarationSpecifier::ImportSpecifier(
									Spec,
								) => Module_Name(&Spec.imported)

									== Some("URI"),

								_ => false,
							}
							})
						})
						.unwrap_or(false);

					if Has_URI && URI_Import_End.is_none() {
						URI_Import_End = Some(Decl.span.end as usize);
					}
				}

				if let Some(Slice) =
					Text.get(Decl.span.start as usize..Decl.span.end as usize)
				{
					if Injected_Imports.iter().any(|Each| Each == Slice) {
						Existing_Imports.push((
							Decl.span.start as usize,
							Decl.span.end as usize,
						));
					}
				}
			},

			Statement::VariableDeclaration(Decl) => {
				for Declarator in &Decl.declarations {
					match Declarator
						.id
						.get_identifier_name()
						.as_ref()
						.map(|Each| Each.as_str())
					{
						Some("ExtensionsScannerService") => {
							if Class_Start.is_none() {
								Class_Start = Some(Decl.span.start as usize);
							}
						},

						Some("__LandScanSystemExtensions") => {
							Wrapper_End = Some(
								Wrapper_End
									.unwrap_or(0)
									.max(Decl.span.end as usize),
							);
						},

						_ => {},
					}
				}
			},

			Statement::ExportNamedDeclaration(Decl) => {
				for Spec in &Decl.specifiers {
					if Module_Name(&Spec.local)
						== Some("ExtensionsScannerService")
						|| Module_Name(&Spec.exported)
							== Some("ExtensionsScannerService")
					{
						Export_Found = true;
					}
				}
			},

			Statement::ExpressionStatement(Expr) => {
				if let Expression::AssignmentExpression(Assign) =
					&Expr.expression
				{
					if Assign.left.get_identifier_name()
						== Some("scanSystemExtensions")
					{
						Wrapper_End = Some(
							Wrapper_End
								.unwrap_or(0)
								.max(Expr.span.end as usize),
						);
					}
				}
			},

			_ => {},
		}
	}

	// The wrapper must run after the class binding is initialised; a marker
	// before the class declaration is a previously prepended (TDZ-broken)
	// patch that gets repaired below.
	let Placed = match (Marker, Class_Start) {
		(Some((At, _)), Some(Class)) => At > Class,

		_ => false,
	};

	if Placed {
		// The wrapper is the module tail: rewrite it when it changed so a
		// live tree picks up the current patch without a tree rebuild.
		let (Marker_Start, _) = Marker?;

		let Prefix = Text.get(..Marker_Start)?;

		let Start = Prefix.trim_end().len();

		let Expected = Text.get(Start..)?.to_string();

		return Patch::Fn::Fn(
			Text,
			&[Patch::Edit::PatchEdit {
				End: Text.len(),

				Expected,

				Replacement: format!("\n{ElectronWrapper}"),

				Start,
			}],
		)
		.ok();
	}

	let URI_End = URI_Import_End?;

	if !Export_Found {
		return None;
	}

	let mut Edits: Vec<Patch::Edit::PatchEdit> = Vec::new();

	// Remove the legacy marker comment and its wrapper statements.
	let Removal = Marker.map(|(Start, Marker_End)| {
		(
			Start,
			Wrapper_End.unwrap_or(Text.len()).max(Marker_End).min(Text.len()),
		)
	});

	if let Some((Start, End)) = Removal {
		let Expected = Text.get(Start..End)?.to_string();

		Edits.push(Patch::Edit::PatchEdit {
			End,

			Expected,

			Replacement: String::new(),

			Start,
		});
	}

	// Remove previously injected imports that are no longer wanted.
	for (Start, End) in Existing_Imports {
		if let Some((Removal_Start, Removal_End)) = Removal {
			if Start < Removal_End && End > Removal_Start {
				continue;
			}
		}

		if Start == URI_End {
			continue;
		}

		let Expected = Text.get(Start..End)?.to_string();

		Edits.push(Patch::Edit::PatchEdit {
			End,

			Expected,

			Replacement: String::new(),

			Start,
		});
	}

	// Insert the compiled imports immediately after the URI import.
	Edits.push(Patch::Edit::PatchEdit {
		End: URI_End,

		Expected: String::new(),

		Replacement: format!("\n{}", ElectronImports.trim_end()),

		Start: URI_End,
	});

	let Base = Patch::Fn::Fn(Text, &Edits).ok()?;

	// Append the wrapper after the module body (after the class binding ran).
	let Trimmed = Base.trim_end().len();

	Patch::Fn::Fn(
		&Base,
		&[Patch::Edit::PatchEdit {
			End: Trimmed,

			Expected: String::new(),

			Replacement: format!("\n{ElectronWrapper}"),

			Start: Trimmed,
		}],
	)
	.ok()
}

fn Module_Name<'a>(Each: &'a ModuleExportName<'a>) -> Option<&'a str> {
	match Each {
		ModuleExportName::IdentifierName(Ident) => Some(Ident.name.as_str()),

		ModuleExportName::IdentifierReference(Ident) => {
			Some(Ident.name.as_str())
		},

		ModuleExportName::StringLiteral(Lit) => Lit.value.as_str(),
	}
}

use std::path::{Path, PathBuf};

use Syntactic::{
	Text::Patch,
	TypeScript::Oxc::{
		Allocator,
		Ast::ast::{
			Expression,
			ImportDeclarationSpecifier,
			ModuleExportName,
			Statement,
		},
		SourceType,
	},
};

use crate::Rewrite::Pass::Builtin::{
	Constants::{
		ElectronExportAnchor::Const as ElectronExportAnchor,
		ElectronImportAnchor::Const as ElectronImportAnchor,
		ElectronMarker::Const as ElectronMarker,
		ElectronMarker_Legacy::Const as ElectronMarker_Legacy,
		Signature::Const as Signature,
	},
	Program::{
		Electron_Parts::Fn as Electron_Parts,
		Replacement::Fn as Replacement,
	},
	Result::Report::ResultReportRow as Report,
};
