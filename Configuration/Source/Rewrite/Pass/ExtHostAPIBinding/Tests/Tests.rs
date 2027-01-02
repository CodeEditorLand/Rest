//! # Rewrite::Pass::ExtHostAPIBinding::Tests: static gate: the canonical attribution fix must stay in the authored Editor TypeScript sources, not only in stale compiled output

const Interceptor: &str =
	"vs/workbench/api/common/extHostRequireInterceptor.js";

const Service: &str = "vs/workbench/api/node/extHostExtensionService.js";

fn Fixture() -> tempfile::TempDir {
	let Dir = tempfile::tempdir().expect("tempdir");

	for (Path, Text) in [
		(Interceptor, INTERCEPTOR),
		(Service, {
			let Eliminated: &str = r#"import { RequireInterceptor } from "../common/extHostRequireInterceptor.js";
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
			Eliminated
		}),
	] {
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

	assert!(A.contains("__landAPIBoundPackages.add(root);"));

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

	assert_eq!(super::Files::Fn(Dir.path(), true), Default::default());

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

		let Allocator = Syntactic::TypeScript::Oxc::Allocator::default();

		assert!(
			!Syntactic::TypeScript::Parse::File::Fn(&Allocator, &Text, Name)
				.diagnostics
				.has_errors(),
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

#[test]
fn Canonical_Editor_Fix_Is_Accepted_As_Already_Applied() {
	let Dir = tempfile::tempdir().expect("tempdir");

	for (Path, Text) in
		[(Interceptor, CANONICAL_INTERCEPTOR), (Service, CANONICAL_SERVICE)]
	{
		let Full = Dir.path().join(Path);

		std::fs::create_dir_all(Full.parent().expect("parent")).expect("mkdir");

		std::fs::write(&Full, Text).expect("write fixture");
	}

	let Report = super::Files::Fn(Dir.path(), false);

	assert!(Report.Refused.is_empty(), "{:?}", Report.Refused);

	assert!(Report.Written.is_empty());

	assert_eq!(Report.Unchanged, 2);

	assert_eq!(
		std::fs::read_to_string(Dir.path().join(Interceptor)).expect("read"),
		CANONICAL_INTERCEPTOR
	);

	assert_eq!(
		std::fs::read_to_string(Dir.path().join(Service)).expect("read"),
		CANONICAL_SERVICE
	);
}

/// Static gate: the canonical attribution fix must stay in the authored Editor
/// TypeScript sources, not only in stale compiled output. The Rest pass below
/// is a safety net for clean/older compiles; this assertion prevents the
/// upstream source fix from silently disappearing again.
#[test]
fn Editor_Source_Carries_Shared_Package_API_Attribution() {
	let Editor = std::path::PathBuf::from(env!("CARGO_MANIFEST_DIR")).join(
		"../../Dependency/Microsoft/Dependency/Editor/src/vs/workbench/api",
	);

	let Interceptor_Source = std::fs::read_to_string(
		Editor.join("common/extHostRequireInterceptor.ts"),
	)
	.expect("read authored Editor extHostRequireInterceptor.ts");

	let Service_Source =
		std::fs::read_to_string(Editor.join("node/extHostExtensionService.ts"))
			.expect("read authored Editor extHostExtensionService.ts");

	for Token in [
		"export function setLoadingExtension(",
		"export function takeApiBoundPackages(",
		"let loadingExtension",
		"apiBoundPackages = new Set",
		"function packageRoot(",
		"if (!ext && loadingExtension)",
		"apiBoundPackages.add(root);",
		"this._apiFactory(nullExtensionDescription, this._extensionRegistry, this._configProvider)",
	] {
		assert!(
			Interceptor_Source.contains(Token),
			"Editor extHostRequireInterceptor.ts lost shared-package API attribution token: {Token}"
		);
	}

	for Token in [
		"setLoadingExtension, takeApiBoundPackages",
		"this._releaseApiBoundSharedModules();",
		"setLoadingExtension(extension ?? undefined);",
		"setLoadingExtension(undefined);",
		"private _releaseApiBoundSharedModules(): void",
		"const roots = takeApiBoundPackages();",
		"delete require.cache[file];",
	] {
		assert!(
			Service_Source.contains(Token),
			"Editor extHostExtensionService.ts lost shared-package API attribution token: {Token}"
		);
	}
}

const INTERCEPTOR: &str = "class VSCodeNodeModuleFactory {\n\tload(_request, parent) {\n\t\tconst ext = this._extensionPaths.findSubstr(parent);\n\t\tif (ext) {\n\t\t\treturn ext;\n\t\t}\n\t}\n}\n";

const CANONICAL_INTERCEPTOR: &str = r#"let loadingExtension;
const apiBoundPackages = new Set();
export function setLoadingExtension(extension) {
	loadingExtension = extension;
}
export function takeApiBoundPackages() {
	const roots = [...apiBoundPackages];
	apiBoundPackages.clear();
	return roots;
}
function packageRoot(file) {
	return undefined;
}
class VSCodeNodeModuleFactory {
	load(_request, parent) {
		let ext = this._extensionPaths.findSubstr(parent);
		if (!ext && loadingExtension) {
			ext = loadingExtension;
			const root = packageRoot(parent.fsPath);
			if (root) {
				apiBoundPackages.add(root);
			}
		}
		if (ext) {
			return ext;
		}
	}
}
"#;

const CANONICAL_SERVICE: &str = r#"import { RequireInterceptor, setLoadingExtension, takeApiBoundPackages } from "../common/extHostRequireInterceptor.js";
class ExtHostExtensionService {
	async _doLoadModule(extension, module, activationTimesBuilder, mode) {
		try {
			if (mode === "esm") {
				r = await import(module.toString(true));
			} else {
				this._releaseApiBoundSharedModules();
				setLoadingExtension(extension ?? undefined);
				try {
					r = require(module.fsPath);
				} finally {
					setLoadingExtension(undefined);
				}
			}
		} finally {
		}
	}
	_releaseApiBoundSharedModules() {
		const roots = takeApiBoundPackages();
		if (roots.length === 0) {
			return;
		}
		for (const file of Object.keys(require.cache)) {
			const normalized = file.replace(/\\/g, "/").toLowerCase();
			if (roots.some(root => normalized === root || normalized.startsWith(`${root}/`))) {
				delete require.cache[file];
			}
		}
	}
	async _loadCommonJSModule(extension, module, activationTimesBuilder) {
		return this._doLoadModule(extension, module, activationTimesBuilder, "cjs");
	}
}
"#;
