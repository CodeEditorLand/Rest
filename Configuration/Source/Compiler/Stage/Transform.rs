//! # Compiler::Stage::Transform: TypeScript AST to JavaScript AST
//!
//! ## Contract
//!
//! - `Fn(<Inputs>) -> Result<(), Vec<String>>`: builds semantics with enum
//!   evaluation, then transforms the program in place with OXC using the
//!   configured JSX, class-field, decorator and module options.
//! - Refuses a transform without semantics: `build_with_scoping` needs the
//!   symbol table (mechanism: `SemanticBuilder` then `build_with_scoping`).
//! - Refuses an unknown target: `EnvOptions::from_target` failure returns `Err`
//!   (mechanism: `Take_Ok`/`Result`).
//! - Refuses `Amd` and `Umd`: OXC cannot emit them, so the match returns `Err`
//!   (mechanism: `match Config.ModuleFormat`).
//! - `MUST` return semantic and transform diagnostics as strings, never discard
//!   them (mechanism: `Result<(), Vec<String>>`).
//!
//! ## Limits
//!
//! - `SourceType` is written onto `Program.source_type` before the semantic
//!   pass and enables the automatic JSX runtime when `SourceType.is_jsx()` even
//!   if `Config.JSX` is false.
//! - The semantic pass enables enum evaluation; without it the transformer
//!   panics on an enum.

/// Transform a parsed program in place.
///
/// # Errors
///
/// Returns the semantic, target, module-format or transform diagnostics as
/// strings when the pass cannot proceed.
pub fn Fn<'a>(
	Allocator: &'a Allocator,

	Program: &mut Program<'a>,

	SourcePath: &str,

	SourceType: SourceType,

	Config: &Configuration::Stage::Transform::StageTransform,
) -> Result<(), Vec<String>> {
	// OXC's transformer reads `Program.source_type` for the TS gating, the
	// JSX pragma scan and the JSX emitter, so the caller's type is written
	// onto the program here.
	Program.source_type = SourceType;

	// An enum is transformed by evaluating its members, which OXC only does
	// when the semantic pass was asked to. Without `with_enum_eval` the
	// transformer panics on the first `enum` it meets - and a panic in one
	// file kills the whole build rather than failing that file.
	let Semantic = SemanticBuilder::new().with_enum_eval(true).build(Program);

	match Semantic.diagnostics.has_errors() {
		false => {},

		true => {
			return Err({
				let Eliminated: Vec<String> = Semantic
					.diagnostics
					.iter()
					.map(|Each| Each.to_string())
					.collect();

				Eliminated
			});
		},
	}

	// OXC 0.133 collapsed the separate symbol table and scope tree into one
	// `Scoping`, and `build_with_scoping` is the transformer entry point
	// that takes it.
	let Scoping = Semantic.semantic.into_scoping();

	let mut TypeScript = TypeScriptOptions::default();

	// TypeScript elides an imported name that is only used as a type. Setting
	// this true keeps every name in the import list, which produces ESM that
	// asks for exports that do not exist at runtime: `process.js` imported
	// `INodeProcess` - an interface - from `platform.js` and the module failed
	// to instantiate. VS Code's tsconfig does not set `verbatimModuleSyntax`,
	// so the elision is the compatible behaviour.
	TypeScript.only_remove_type_imports = false;

	let JSX = match Config.JSX || SourceType.is_jsx() {
		true => {
			JsxOptions {
				runtime: JsxRuntime::Automatic,
				..JsxOptions::default()
			}
		},

		false => {
			JsxOptions { runtime: JsxRuntime::Classic, ..JsxOptions::default() }
		},
	};

	// `UseDefineForClassFields: false` means loose mode, which OXC spells as
	// `set_public_class_fields = true`.
	let mut Assumptions = CompilerAssumptions::default();

	Assumptions.set_public_class_fields = !Config.UseDefineForClassFields;

	// The second half of TypeScript's `useDefineForClassFields: false`: a field
	// declared without an initializer is removed rather than created as
	// `undefined`. `set_public_class_fields` alone reproduces only the first
	// half, and VS Code's dependency injection observes the difference.
	TypeScript.remove_class_fields_without_initializer =
		!Config.UseDefineForClassFields;

	// Legacy decorators. Without `legacy`, a parameter decorator such as
	// `@ILogService` reaches the output verbatim and the emitted file is not
	// JavaScript: 31 of the 12,389 modules in `src/vs` did exactly that.
	let Decorator = DecoratorOptions {
		emit_decorator_metadata: Config.EmitDecoratorsMetadata,

		legacy: Config.ExperimentalDecorators,

		..DecoratorOptions::default()
	};

	// An unrecognised target must not become a default configuration: the
	// emitted program would differ from the one the caller asked for, with
	// nothing to say so.
	let mut Environment =
		R!(Take_Ok(EnvOptions::from_target(&Config.Target), Each, Cause, {
			return Err(vec![format!(
				"Unknown compilation target {}: {}",
				Config.Target, Cause
			)]);
		}));

	// The declaration reaches OXC here. `EnvOptions::module` is evaluated by
	// the TypeScript transform alone, so `CommonJS` rewrites `import =` and
	// `export =` and leaves plain `import`/`export` as they were written.
	// AMD and UMD are in the declaration's vocabulary and not in OXC's, so a
	// caller asking for one is refused rather than silently given ESM.
	Environment.module = match Config.ModuleFormat {
		Configuration::ModuleFormat::ConfigurationModuleFormat::None => {
			OxcModule::Preserve
		},

		Configuration::ModuleFormat::ConfigurationModuleFormat::EsModule => {
			OxcModule::Esm
		},

		Configuration::ModuleFormat::ConfigurationModuleFormat::CommonJS => {
			OxcModule::CommonJS
		},

		Configuration::ModuleFormat::ConfigurationModuleFormat::Amd
		| Configuration::ModuleFormat::ConfigurationModuleFormat::Umd => {
			return Err(vec![format!(
				"Module format {} is not one OXC can emit (Preserve, Esm, \
				 CommonJS)",
				Config.ModuleFormat.As_str()
			)]);
		},
	};

	let Options = TransformOptions {
		assumptions: Assumptions,

		decorator: Decorator,

		env: Environment,

		jsx: JSX,

		typescript: TypeScript,
		..TransformOptions::default()
	};

	let Transformer =
		Transformer::new(Allocator, Path::new(SourcePath), &Options);

	let Built = Transformer.build_with_scoping(Scoping, Program);

	match Built.diagnostics.has_errors() {
		false => Ok(()),

		true => {
			Err({
				let Eliminated: Vec<String> =
					R!(Texted_List(Built.diagnostics));

				Eliminated
			})
		},
	}
}

use std::path::Path;

use Syntactic::TypeScript::Oxc::{
	Allocator,
	Ast::ast::Program,
	Semantic::SemanticBuilder,
	SourceType,
	Transformer::{
		CompilerAssumptions,
		DecoratorOptions,
		EnvOptions,
		JsxOptions,
		JsxRuntime,
		Module as OxcModule,
		TransformOptions,
		Transformer,
		TypeScriptOptions,
	},
};

use crate::Configuration;
