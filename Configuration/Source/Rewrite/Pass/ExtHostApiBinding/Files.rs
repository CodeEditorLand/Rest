//! # Rewrite::Pass::ExtHostApiBinding::Files

/// Rewrite the two Node extension-host modules under `Root`.
pub fn Fn(Root:&Path, Skip:bool) -> Report {
	if Skip {
		return Report::default();
	}

	let Interceptor_Path = Root.join(Interceptor);

	let Service_Path = Root.join(Service);

	let Interceptor_Exists = Interceptor_Path.is_file();

	let Service_Exists = Service_Path.is_file();

	if !Service_Exists {
		// Products without the Node extension-host service do not load
		// CommonJS extension entry points and need no API-binding rewrite.
		return Report::default();
	}

	if !Interceptor_Exists {
		return Report {
			Refused:vec![format!(
				"extHost API binding needs both {Interceptor} and {Service}"
			)],
			..Report::default()
		};
	}

	let Ok(Interceptor_Text) = std::fs::read_to_string(&Interceptor_Path)
	else {
		return Report {
			Refused:vec![format!("cannot read {}", Interceptor_Path.display())],
			..Report::default()
		};
	};

	let Ok(Service_Text) = std::fs::read_to_string(&Service_Path) else {
		return Report {
			Refused:vec![format!("cannot read {}", Service_Path.display())],
			..Report::default()
		};
	};

	let Interceptor_Done = Interceptor_Already(&Interceptor_Text);

	let Service_Done = Service_Already(&Service_Text);

	if Interceptor_Done && Service_Done {
		return Report { Unchanged:2, ..Report::default() };
	}

	let Next_Interceptor = match Interceptor_Done {
		true => Ok(Interceptor_Text),

		false => Rewrite_Interceptor(&Interceptor_Text),
	};

	let Next_Service = match Service_Done {
		true => Ok(Service_Text),

		false => Rewrite_Service(&Service_Text),
	};

	let (Next_Interceptor, Next_Service) =
		match (Next_Interceptor, Next_Service) {
			(Ok(A), Ok(B)) => (A, B),

			(Err(A), Err(B)) => {
				return Report { Refused:vec![A, B], ..Report::default() };
			},

			(Err(A), _) | (_, Err(A)) => {
				return Report { Refused:vec![A], ..Report::default() };
			},
		};

	let mut Written = Vec::new();

	let mut Unchanged = 0usize;

	if Interceptor_Done {
		Unchanged += 1;
	} else {
		match Hosted::File::WriteAtomic::Fn(
			&Interceptor_Path,
			&Next_Interceptor,
		) {
			Ok(()) => Written.push(Interceptor_Path),

			Err(Cause) => {
				return Report {
					Refused:vec![format!(
						"cannot write {}: {Cause}",
						Interceptor_Path.display()
					)],
					..Report::default()
				};
			},
		}
	}

	if Service_Done {
		Unchanged += 1;
	} else {
		match Hosted::File::WriteAtomic::Fn(&Service_Path, &Next_Service) {
			Ok(()) => Written.push(Service_Path),

			Err(Cause) => {
				return Report {
					Refused:vec![format!(
						"cannot write {}: {Cause}",
						Service_Path.display()
					)],
					Written,
					Unchanged,
				};
			},
		}
	}

	Report { Written, Unchanged, Refused:Vec::new() }
}

const Interceptor:&str = "vs/workbench/api/common/extHostRequireInterceptor.js";

const Service:&str = "vs/workbench/api/node/extHostExtensionService.js";

fn Interceptor_Already(Text:&str) -> bool {
	Text.contains(Marker)
		|| (Text.contains("export function setLoadingExtension(")
			&& Text.contains("export function takeApiBoundPackages(")
			&& Text.contains("apiBoundPackages")
			&& (Text.contains("if (!ext && loadingExtension)")
				|| Text.contains("if (!ext && __landLoadingExtension)")))
}

fn Service_Already(Text:&str) -> bool {
	Text.contains(Marker)
		|| (Text.contains("setLoadingExtension")
			&& Text.contains("takeApiBoundPackages")
			&& Text.contains("_releaseApiBoundSharedModules"))
}

fn Replace_Once(
	Text:&str,
	From:&str,
	To:&str,
	What:&str,
) -> Result<String, String> {
	let Count = Text.matches(From).count();

	if Count != 1 {
		return Err(format!(
			"extHost API binding: {What} anchor matched {Count} time(s), expected 1"
		));
	}

	Ok(Text.replacen(From, To, 1))
}

fn Mark(Text:String) -> String {
	match Text.contains(Marker) {
		true => Text,

		false => format!("{Marker}\n{Text}"),
	}
}

fn Rewrite_Interceptor(Text:&str) -> Result<String, String> {
	let With_Helpers = Replace_Once(
		Text,
		"class VSCodeNodeModuleFactory {",
		&format!("{Helpers}\nclass VSCodeNodeModuleFactory {{"),
		"VSCodeNodeModuleFactory",
	)?;

	let With_Load = Replace_Once(
		&With_Helpers,
		"\t\tconst ext = this._extensionPaths.findSubstr(parent);",
		"\t\tlet ext = this._extensionPaths.findSubstr(parent);\n\
		 \t\tif (!ext && __landLoadingExtension) {\n\
		 \t\t\text = __landLoadingExtension;\n\
		 \t\t\tconst root = __landPackageRoot(parent.fsPath);\n\
		 \t\t\tif (root) {\n\
		 \t\t\t\t__landApiBoundPackages.add(root);\n\
		 \t\t\t}\n\
		 \t\t}",
		"VSCodeNodeModuleFactory.load",
	)?;

	Ok(Mark(With_Load))
}

fn Rewrite_Service(Text:&str) -> Result<String, String> {
	let With_Import = Replace_Once(
		Text,
		"import { RequireInterceptor } from \"../common/extHostRequireInterceptor.js\";",
		"import { RequireInterceptor, setLoadingExtension, takeApiBoundPackages } from \"../common/extHostRequireInterceptor.js\";",
		"RequireInterceptor import",
	)?;

	let With_Require = Replace_Once(
		&With_Import,
		"\t\t\t} else {\n\t\t\t\tr = require(module.fsPath);\n\t\t\t}",
		"\t\t\t} else {\n\
		 \t\t\t\tthis._releaseApiBoundSharedModules();\n\
		 \t\t\t\tsetLoadingExtension(extension ?? undefined);\n\
		 \t\t\t\ttry {\n\
		 \t\t\t\t\tr = require(module.fsPath);\n\
		 \t\t\t\t} finally {\n\
		 \t\t\t\t\tsetLoadingExtension(undefined);\n\
		 \t\t\t\t}\n\
		 \t\t\t}",
		"CommonJS require",
	)?;

	let With_Release = Replace_Once(
		&With_Require,
		"\tasync _loadCommonJSModule(extension, module, activationTimesBuilder) {",
		&format!(
			"{Release}\n\tasync _loadCommonJSModule(extension, module, activationTimesBuilder) {{"
		),
		"_loadCommonJSModule",
	)?;

	Ok(Mark(With_Release))
}

const Helpers:&str = r#"let __landLoadingExtension;
const __landApiBoundPackages = new Set();
export function setLoadingExtension(extension) {
	__landLoadingExtension = extension;
}
export function takeApiBoundPackages() {
	const roots = [...__landApiBoundPackages];
	__landApiBoundPackages.clear();
	return roots;
}
function __landPackageRoot(file) {
	const parts = String(file).split(/[\\/]/);
	let index = -1;
	for (let each = parts.length - 1; each >= 0; each--) {
		if (parts[each] === "node_modules") {
			index = each;
			break;
		}
	}
	if (index === -1 || index + 1 >= parts.length) {
		return undefined;
	}
	let end = index + 2;
	if (parts[index + 1].startsWith("@") && end < parts.length) {
		end++;
	}
	return parts.slice(0, end).join("/").toLowerCase();
}"#;

const Release:&str = r#"	_releaseApiBoundSharedModules() {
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
	}"#;

use std::path::{Path, PathBuf};

use super::{Marker::Const as Marker, Report::Struct as Report};
