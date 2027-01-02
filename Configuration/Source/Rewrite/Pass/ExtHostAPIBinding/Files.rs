//! # Rewrite::Pass::ExtHostAPIBinding::Files: rewrite the two Node extension-host modules under `Root`

/// Rewrite the two Node extension-host modules under `Root`.
pub fn Fn(Root: &Path, Skip: bool) -> Report {
	if Skip {
		return Report::default();
	}

	let Interceptor_Path = Root.join(Interceptor);

	let Service_Path = Root.join(Service);

	let Interceptor_Exists = Interceptor_Path.is_file();

	if !Service_Path.is_file() {
		// Products without the Node extension-host service do not load
		// CommonJS extension entry points and need no API-binding rewrite.
		return Report::default();
	}

	if !Interceptor_Exists {
		return Report {
			Refused: vec![format!(
				"extHost API binding needs both {Interceptor} and {Service}"
			)],
			..Report::default()
		};
	}

	let Ok(Interceptor_Text) = Hosted::Scan::File::Text(&Interceptor_Path)
	else {
		return Report {
			Refused: vec![format!(
				"cannot read {}",
				Interceptor_Path.display()
			)],
			..Report::default()
		};
	};

	let Ok(Service_Text) = Hosted::Scan::File::Text(&Service_Path) else {
		return Report {
			Refused: vec![format!("cannot read {}", Service_Path.display())],
			..Report::default()
		};
	};

	let Interceptor_Done = Interceptor_Already(&Interceptor_Text);

	let Service_Done = Service_Already(&Service_Text);

	if Interceptor_Done && Service_Done {
		return Report { Unchanged: 2, ..Report::default() };
	}

	let (Next_Interceptor, Next_Service) = match (
		match Interceptor_Done {
			true => Ok(Interceptor_Text.to_string()),

			false => Rewrite_Interceptor(&Interceptor_Text),
		},
		match Service_Done {
			true => Ok(Service_Text.to_string()),

			false => Rewrite_Service(&Service_Text),
		},
	) {
		(Ok(A), Ok(B)) => (A, B),

		(Err(A), Err(B)) => {
			return Report { Refused: vec![A, B], ..Report::default() };
		},

		(Err(A), _) | (_, Err(A)) => {
			return Report { Refused: vec![A], ..Report::default() };
		},
	};

	let mut Written = Vec::new();

	let mut Unchanged = 0usize;

	if Interceptor_Done {
		Unchanged += 1;
	} else {
		match Hosted::File::Writes::WriteAtomic::Fn(
			&Interceptor_Path,
			&Next_Interceptor,
		) {
			Ok(()) => {
				let _ = Hosted::Scan::Cache::Invalidate_Any(&Interceptor_Path);

				Written.push(Interceptor_Path)
			},

			Err(Cause) => {
				return Report {
					Refused: vec![format!(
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
		match Hosted::File::Writes::WriteAtomic::Fn(&Service_Path, &Next_Service) {
			Ok(()) => {
				let _ = Hosted::Scan::Cache::Invalidate_Any(&Service_Path);

				Written.push(Service_Path)
			},

			Err(Cause) => {
				return Report {
					Refused: vec![format!(
						"cannot write {}: {Cause}",
						Service_Path.display()
					)],

					Written,

					Unchanged,
				};
			},
		}
	}

	Report { Written, Unchanged, Refused: Vec::new() }
}

const Interceptor: &str =
	"vs/workbench/api/common/extHostRequireInterceptor.js";

const Service: &str = "vs/workbench/api/node/extHostExtensionService.js";

fn Interceptor_Already(Text: &str) -> bool {
	Text.contains(Marker)
		|| (Text.contains("export function setLoadingExtension(")
			&& Text.contains("export function takeApiBoundPackages(")
			&& Text.contains("apiBoundPackages")
			&& (Text.contains("if (!ext && loadingExtension)")
				|| Text.contains("if (!ext && __landLoadingExtension)")))
}

fn Service_Already(Text: &str) -> bool {
	Text.contains(Marker)
		|| (Text.contains("setLoadingExtension")
			&& Text.contains("takeApiBoundPackages")
			&& Text.contains("_releaseApiBoundSharedModules"))
}

fn Replace_Once(
	Text: &str,

	From: &str,

	To: &str,

	What: &str,
) -> Result<String, String> {
	let Count = Text.matches(From).count();

	if Count != 1 {
		return Err(format!(
			"extHost API binding: {What} anchor matched {Count} time(s), expected 1"
		));
	}

	Ok(Text.replacen(From, To, 1))
}

fn Mark(Text: String) -> String {
	match Text.contains(Marker) {
		true => Text,

		false => format!("{Marker}\n{Text}"),
	}
}

fn Rewrite_Interceptor(Text: &str) -> Result<String, String> {
	let With_Helpers = Replace_Once(
		Text,
		"class VSCodeNodeModuleFactory {",
		&format!(
			"{}\nclass VSCodeNodeModuleFactory {{",
			({
				let Eliminated: &str = include_str!("APIBinding.fragment");

				Eliminated
			})
			.trim_end()
		),
		"VSCodeNodeModuleFactory",
	)?;

	Ok(Mark(Replace_Once(
		&With_Helpers,
		"\t\tconst ext = this._extensionPaths.findSubstr(parent);",
		include_str!("LoadExtension.fragment").trim_end(),
		"VSCodeNodeModuleFactory.load",
	)?))
}

fn Rewrite_Service(Text: &str) -> Result<String, String> {
	let With_Import = Replace_Once(
		Text,
		"import { RequireInterceptor } from \"../common/extHostRequireInterceptor.js\";",
		include_str!("InterceptorImport.fragment").trim_end(),
		"RequireInterceptor import",
	)?;

	let With_Require = Replace_Once(
		&With_Import,
		"\t\t\t} else {\n\t\t\t\tr = require(module.fsPath);\n\t\t\t}",
		include_str!("RequireExtension.fragment").trim_end(),
		"CommonJS require",
	)?;

	Ok(Mark(Replace_Once(
		&With_Require,
		"\tasync _loadCommonJSModule(extension, module, activationTimesBuilder) {",
		&format!(
			"{}\n\tasync _loadCommonJSModule(extension, module, activationTimesBuilder) {{",
			({
				let Eliminated: &str =
					include_str!("ReleaseSharedModule.fragment");

				Eliminated
			})
			.trim_end()
		),
		"_loadCommonJSModule",
	)?))
}

use std::path::{Path, PathBuf};

use super::{
	Marker::Const as Marker,
	Report::ExtHostAPIBindingReportRow as Report,
};
