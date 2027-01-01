//! # Configuration::Request::Compiler::JSX: whether JSX is enabled
//!
//! ## Contract
//!
//! - `JSX(&self) -> bool`: the compiler-wide JSX gate - true when
//!   `compilerOptions.jsx` declared an enabling spelling or `--JSX` was given.
//! - `JSX_Declared(Spelling: Option<&str>) -> bool`: whether a declared
//!   `compilerOptions.jsx` spelling enables JSX (`react`, `react-jsx`,
//!   `react-jsxdev`, `react-native`, `preserve`); `none`, an empty string or an
//!   absent value does not.
//! - `JSX_For(&self, FilePath: &str) -> bool`: whether a path is parsed as JSX
//!   - the compiler-wide gate, or the file's extension naming `.tsx`/`.jsx`
//!   through `Classify::SourceType`.
//!
//! ## Limits
//!
//! - It reads the option and the path extension only; it does not inspect the
//!   file's contents for JSX syntax.
//! - An unknown `jsx` spelling does not enable JSX; TypeScript would reject it
//!   rather than guess.

impl RequestCompilerRow {

	/// Whether JSX is enabled for every file.
	pub fn JSX(&self) -> bool { self.JSX }

	/// Whether a declared `compilerOptions.jsx` spelling enables JSX.
	pub fn JSX_Declared(Spelling:Option<&str>) -> bool {
		match Spelling.map(|Each| Each.trim().to_ascii_lowercase()) {
			Some(Each) => {
				matches!(
					Each.as_str(),

					"react"
						| "react-jsx"
						| "react-jsxdev"
						| "react-native"
						| "preserve"
				)
			},

			None => false,
		}
	}

	/// Whether a path is parsed as JSX: the compiler-wide gate or a
	/// `.tsx`/`.jsx` extension.
	pub fn JSX_For(&self, FilePath:&str) -> bool {
		self.JSX || crate::Classify::SourceType::Fn(FilePath).is_jsx()
	}
}

use super::RequestCompilerRow;

#[cfg(test)]
mod Tests {
	use crate::Configuration::{
		Request::{
			Compiler::RequestCompilerRow as Compiler,
			Effective::Model::Declared::ModelDeclaredRow as Declared,
		},
		Stage,
	};

	/// Every enabling tsconfig spelling turns the compiler gate on; `none` and
	/// an absent option leave it off.
	#[test]
	fn declared_jsx_spellings_enable_the_gate() {
		for (Spelling, Expected) in [
			("react", true),

			("react-jsx", true),

			("react-jsxdev", true),

			("react-native", true),

			("preserve", true),

			("React", true),

			("none", false),

			("", false),

			("unknown", false),
		] {
			assert_eq!(
				Compiler::JSX_Declared(Some(Spelling)),

				Expected,

				"jsx={Spelling}"
			);
		}

		assert!(!Compiler::JSX_Declared(None));
	}

	/// A declared `compilerOptions.jsx` reaches the compiler options and both
	/// stage option structs through `From` and `Struct::Fn`.
	#[test]
	fn declared_jsx_is_threaded_through_compiler_and_stages() {
		let Declared = Declared {
			JSX:Some("react-jsx".to_string()),
			..Declared::default()
		};

		let Config = Compiler::From(&Declared);

		assert!(Config.JSX(), "compiler gate");

		assert!(Stage::Parse::StageParse::Fn(&Config).JSX, "parser gate");

		assert!(Stage::Transform::StageTransform::Fn(&Config).JSX, "transform gate");

		let None_Declared = Declared::default();

		let Config = Compiler::From(&None_Declared);

		assert!(!Config.JSX());

		assert!(!Stage::Parse::StageParse::Fn(&Config).JSX);

		assert!(!Stage::Transform::StageTransform::Fn(&Config).JSX);
	}

	/// A `.tsx`/`.jsx` path is JSX even when the compiler gate is off; a `.ts`
	/// path is JSX only when the gate is on.
	#[test]
	fn jsx_for_detects_the_extension_or_the_gate() {
		let mut Config = Compiler::default();

		assert!(Config.JSX_For("view.tsx"));

		assert!(Config.JSX_For("view.jsx"));

		assert!(!Config.JSX_For("view.ts"));

		assert!(!Config.JSX_For("view.js"));

		Config.JSX = true;

		assert!(Config.JSX_For("view.ts"));

		assert!(Config.JSX_For("view.js"));
	}

	/// The effective declarations read `compilerOptions.jsx` from a tree's
	/// pinned tsconfig, and `From` inherits it.
	#[test]
	fn effective_declarations_read_jsx_from_tsconfig() {
		let Directory = tempfile::tempdir().expect("temp dir");

		let Source = Directory.path().join("src");

		std::fs::create_dir_all(&Source).expect("create src");

		std::fs::write(
			Source.join("tsconfig.base.json"),

			"{\"compilerOptions\":{\"target\":\"es2022\",\"jsx\":\"react\"}}",
		)
		.expect("write tsconfig");

		let Declared =
			crate::Configuration::Request::Effective::Fn::Fn(Directory.path())
				.expect("declared settings");

		assert_eq!(Declared.JSX.as_deref(), Some("react"));

		let Config = Compiler::From(&Declared);

		assert!(Config.JSX());

		assert!(Config.JSX_For("module.ts"));
	}
}
