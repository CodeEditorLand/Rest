//! # Test::Helper: the decorator helpers are inlined, not imported
//!
//! ## What this is
//!
//! Compiles one decorated module and asserts what the emitted file contains:
//! no import of the helper package, the helper definitions present under the
//! names the emitter calls, and no export left behind.
//!
//! ## Why it exists
//!
//! OXC emits `import _decorate from "@oxc-project/runtime/helpers/decorate"`,
//! and that package exists in no `node_modules` here. Rest replaces each import
//! with the helper's own definition, so the emitted module carries what it uses.
//!
//! Every one of those properties has failed at least once while being built, and
//! each failure was invisible to `cargo check`:
//!
//! - the file-based variant emitted a **bare** specifier (`_oxc_helpers/...`),
//!   which ESM resolves as a package name and cannot find;
//! - the inlined variant left esbuild's trailing `export { _name as default }`
//!   in place, which is a duplicate `default` the moment two helpers land in one
//!   module;
//! - the rename arithmetic was off by one, emitting `function _decoratee(`.
//!
//! ## What it refuses
//!
//! - A presence check that a wrong name would satisfy: the assertions match the
//!   full signature, so `_decoratee` cannot pass as `_decorate`.
//! - A dependency on a prior build: the fixture is written and compiled here.

use std::path::PathBuf;

use Library::{Compiler, Configuration};

/// A decorated class with a parameter decorator, which needs two helpers.
const FIXTURE:&str = r#"
function sealed(target: any): any {
	return target;
}

function Inject(): any {
	return function (target: any, key: any, index: number): any {
		return target;
	};
}

@sealed
class Service {
	constructor(@Inject() private readonly value: number) {}

	get(): number {
		return this.value;
	}
}

export const Instance = new Service(1);
"#;

#[test]
fn InlinesTheDecoratorHelpers() {
	let Root = std::env::temp_dir()
		.join(format!("rest-helper-test-{}", std::process::id()));

	std::fs::create_dir_all(&Root).expect("the fixture directory is created");

	let Output:PathBuf = Root.join("Service.js");

	let Compiler =
		Compiler::Struct::Fn(Configuration::Compiler::Struct::default());

	Compiler
		.Compile("Service.ts", FIXTURE.to_string(), &Output, false)
		.expect("the decorated module compiles");

	let Code = std::fs::read_to_string(&Output).expect("the emitted module is readable");

	// Nothing may reference the package that does not exist.
	assert!(
		!Code.contains("oxc-project"),
		"no helper import remains: {}",
		Code
	);

	// Inlining two helpers into one module must not leave an export behind.
	assert!(
		!Code.contains("as default"),
		"no default export is left inlined: {}",
		Code
	);

	// The definitions are present under the names the emitter calls, matched
	// with their parameter lists so a mangled name cannot satisfy this.
	assert!(
		Code.contains("function _decorate(decorators"),
		"the class-decorator helper is defined: {}",
		Code
	);

	assert!(
		Code.contains("function _decorateParam(paramIndex"),
		"the parameter-decorator helper is defined: {}",
		Code
	);

	// And the module still calls them.
	assert!(
		Code.contains("_decorate(["),
		"the helper is applied: {}",
		Code
	);

	std::fs::remove_dir_all(&Root).ok();
}
