//! # Rewrite::Pass::ExtHostApiBinding::Tests

const Interceptor:&str = "vs/workbench/api/common/extHostRequireInterceptor.js";

const Service:&str = "vs/workbench/api/node/extHostExtensionService.js";

fn Fixture() -> tempfile::TempDir {
	let Dir = tempfile::tempdir().expect("tempdir");

	for (Path, Text) in [(Interceptor, INTERCEPTOR), (Service, SERVICE)] {
		let Full = Dir.path().join(Path);

		std::fs::create_dir_all(Full.parent().expect("parent")).expect("mkdir");

		std::fs::write(Full, Text).expect("write fixture");
	}

	Dir
}

#[test]
fn Rewrites_Both_Modules_Once_And_Is_Idempotent() {
	let Dir = Fixture();

	let First = super::Files::Fn(Dir.path(), false);

	assert_eq!(First.Written.len(), 2);

	assert!(First.Refused.is_empty(), "{:?}", First.Refused);

	let A =
		std::fs::read_to_string(Dir.path().join(Interceptor)).expect("read");

	let B = std::fs::read_to_string(Dir.path().join(Service)).expect("read");

	assert!(A.starts_with(super::Marker::Const));

	assert!(B.starts_with(super::Marker::Const));

	assert!(A.contains("export function setLoadingExtension(extension)"));

	assert!(A.contains("__landApiBoundPackages.add(root);"));

	assert!(B.contains("this._releaseApiBoundSharedModules();"));

	assert!(B.contains("setLoadingExtension(undefined);"));

	let Second = super::Files::Fn(Dir.path(), false);

	assert!(Second.Written.is_empty());

	assert_eq!(Second.Unchanged, 2);

	assert_eq!(
		std::fs::read_to_string(Dir.path().join(Interceptor)).expect("read"),
		A
	);

	assert_eq!(
		std::fs::read_to_string(Dir.path().join(Service)).expect("read"),
		B
	);
}

#[test]
fn Skip_Leaves_Both_Modules_Untouched() {
	let Dir = Fixture();

	let Report = super::Files::Fn(Dir.path(), true);

	assert_eq!(Report, Default::default());

	assert_eq!(
		std::fs::read_to_string(Dir.path().join(Interceptor)).expect("read"),
		INTERCEPTOR
	);
}

#[test]
fn Rewritten_JavaScript_Parses() {
	let Dir = Fixture();

	let Report = super::Files::Fn(Dir.path(), false);

	assert!(Report.Refused.is_empty(), "{:?}", Report.Refused);

	for (Name, Path) in [
		("extHostRequireInterceptor.js", Interceptor),
		("extHostExtensionService.js", Service),
	] {
		let Text =
			std::fs::read_to_string(Dir.path().join(Path)).expect("read");

		let Allocator = oxc_allocator::Allocator::default();

		let Parsed =
			Syntactic::TypeScript::Parse::File::Fn(&Allocator, &Text, Name);

		assert!(
			!Parsed.diagnostics.has_errors(),
			"{Name} parses after the rewrite"
		);
	}
}

#[test]
fn Missing_Pair_Or_Anchor_Is_Refused_Without_Writing() {
	let Dir = Fixture();

	std::fs::write(Dir.path().join(Service), "export const changed = true;\n")
		.expect("write");

	let Report = super::Files::Fn(Dir.path(), false);

	assert!(!Report.Refused.is_empty());

	assert!(Report.Written.is_empty());

	assert_eq!(
		std::fs::read_to_string(Dir.path().join(Interceptor)).expect("read"),
		INTERCEPTOR
	);
}

const INTERCEPTOR:&str = "class VSCodeNodeModuleFactory {\n\tload(_request, parent) {\n\t\tconst ext = this._extensionPaths.findSubstr(parent);\n\t\tif (ext) {\n\t\t\treturn ext;\n\t\t}\n\t}\n}\n";

const SERVICE:&str = r#"import { RequireInterceptor } from "../common/extHostRequireInterceptor.js";
class ExtHostExtensionService {
	async _doLoadModule(extension, module, activationTimesBuilder, mode) {
		try {
			if (mode === "esm") {
				r = await import(module.toString(true));
			} else {
				r = require(module.fsPath);
			}
		} finally {
		}
	}
	async _loadCommonJSModule(extension, module, activationTimesBuilder) {
		return this._doLoadModule(extension, module, activationTimesBuilder, "cjs");
	}
}
"#;
