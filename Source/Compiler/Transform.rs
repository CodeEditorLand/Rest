//! # Compiler::Transform: TypeScript AST to JavaScript AST
//!
//! ## What this is
//!
//! The one transform pass: semantic analysis, then OXC's transformer with
//! the TypeScript, JSX, environment and class-field options the compiler
//! asked for.
//!
//! ## Why it exists
//!
//! OXC 0.133 needs a `Scoping` built from the program before the
//! transformer can rewrite it, and the transformer borrows the same
//! allocator as the parser. Both facts are stated once, here, instead of in
//! every caller.
//!
//! ## What it refuses
//!
//! - A transform without semantics: `build_with_scoping` needs the symbol
//!   table, so the semantic build is not optional.
//! - A silently dropped error: semantic and transform errors are returned as
//!   strings, never logged and discarded.
//! - A second transform: one pass per revision, which is what the pipeline
//!   calls.
//!
//! Implementation detail: the option assembly below is the OXC 0.133 shape
//! of `TransformOptions`; it exists only inside `Fn`.

use std::path::Path;

use oxc_allocator::Allocator;
use oxc_ast::ast::Program;
use oxc_semantic::SemanticBuilder;
use oxc_span::SourceType;
use oxc_transformer::{
	CompilerAssumptions,
	DecoratorOptions,
	EnvOptions,
	JsxOptions,
	JsxRuntime,
	Module as OxcModule,
	TransformOptions,
	Transformer,
	TypeScriptOptions,
};

use crate::Configuration;

/// Transform a parsed program in place.
pub fn Fn<'a>(
	Allocator:&'a Allocator,

	Program:&mut Program<'a>,

	SourcePath:&str,

	_SourceType:SourceType,

	Config:&Configuration::Transform::Struct,
) -> Result<(), Vec<String>> {
	// An enum is transformed by evaluating its members, which OXC only does
	// when the semantic pass was asked to. Without `with_enum_eval` the
	// transformer panics on the first `enum` it meets - and a panic in one
	// file kills the whole build rather than failing that file.
	let Semantic = SemanticBuilder::new().with_enum_eval(true).build(Program);

	match Semantic.diagnostics.has_errors() {
		false => {},

		true => {
			let Errors:Vec<String> = Semantic
				.diagnostics
				.iter()
				.map(|Each| Each.to_string())
				.collect();

			return Err(Errors);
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

	let JSX = match Config.JSX {
		true => {
			JsxOptions {
				runtime:JsxRuntime::Automatic,
				..JsxOptions::default()
			}
		},

		false => {
			JsxOptions { runtime:JsxRuntime::Classic, ..JsxOptions::default() }
		},
	};

	// `use_define_for_class_fields` false means loose mode, which OXC
	// spells as `set_public_class_fields = true`.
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
		legacy:Config.ExperimentalDecorators,

		emit_decorator_metadata:Config.EmitDecoratorsMetadata,

		..DecoratorOptions::default()
	};

	// An unrecognised target must not become a default configuration: the
	// emitted program would differ from the one the caller asked for, with
	// nothing to say so.
	let mut Environment = match EnvOptions::from_target(&Config.Target) {
		Ok(Each) => Each,

		Err(Cause) => {
			return Err(vec![format!(
				"Unknown compilation target {}: {}",
				Config.Target, Cause
			)]);
		},
	};

	// The declaration reaches OXC here. `EnvOptions::module` is evaluated by
	// the TypeScript transform alone, so `CommonJS` rewrites `import =` and
	// `export =` and leaves plain `import`/`export` as they were written.
	// AMD and UMD are in the declaration's vocabulary and not in OXC's, so a
	// caller asking for one is refused rather than silently given ESM.
	Environment.module = match Config.ModuleFormat {
		Configuration::ModuleFormat::Enum::None => OxcModule::Preserve,

		Configuration::ModuleFormat::Enum::EsModule => OxcModule::Esm,

		Configuration::ModuleFormat::Enum::CommonJS => OxcModule::CommonJS,

		Configuration::ModuleFormat::Enum::Amd
		| Configuration::ModuleFormat::Enum::Umd => {
			return Err(vec![format!(
				"Module format {} is not one OXC can emit (Preserve, Esm, \
				 CommonJS)",
				Config.ModuleFormat.As_str()
			)]);
		},
	};

	let Options = TransformOptions {
		typescript:TypeScript,

		jsx:JSX,

		env:Environment,

		decorator:Decorator,

		assumptions:Assumptions,
		..TransformOptions::default()
	};

	let Transformer =
		Transformer::new(Allocator, Path::new(SourcePath), &Options);

	let Built = Transformer.build_with_scoping(Scoping, Program);

	match Built.diagnostics.has_errors() {
		false => Ok(()),

		true => {
			let Errors:Vec<String> =
				Built.diagnostics.iter().map(|Each| Each.to_string()).collect();

			Err(Errors)
		},
	}
}
