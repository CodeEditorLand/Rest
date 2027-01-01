//! # Rest::Test::SurfaceFact::Schema::DtsInventoryWalksNonExportedAmbientNamespaces: bare ambient namespaces are surface
//!
//! ## Contract
//!
//! - A bare `namespace` inside `declare module 'vscode'` is an ambient export:
//!   it counts as a namespace and its exported members contribute
//!   `(Namespace, Name)` surface pairs, just like an `export namespace`.
//! - Only exported namespace members add member counts and surface pairs;
//!   non-exported members are skipped.
//! - Exported nested namespace declarations count as one member without
//!   descending.
//! - Exported top-level interface, function and `const` declarations count as
//!   declarations.
//!
//! ## Limits
//!
//! - Synthetic fixture only; pins parser metadata, not the live upstream file.

#[test]
pub fn Fn() {
	let Text = r#"
declare module 'vscode' {
	export namespace workspace {
		export function openTextDocument(): void;
		function hiddenWorkspaceHelper(): void;
	}

	namespace comments {
		export function createCommentController(id: string, label: string): CommentController;
		function hiddenCommentHelper(): void;
	}

	export namespace window {
		export function showInformationMessage(message: string): void;
	}

	export namespace nested {
		export namespace inner {
			export function hiddenNested(): void;
		}
	}

	export interface Document {}

	export const version: string;

	export function topLevel(): void;
}
"#;

	let Dts = LibraryRest::Schema::Inventory::Parse::Fn(
		Text,
		std::path::Path::new("vscode-fixture.d.ts"),
	)
	.expect("valid ambient vscode module parses");

	assert_eq!(Dts.Namespaces, 4);

	assert_eq!(Dts.Declarations, 3);

	assert_eq!(Dts.Members, 4);

	assert_eq!(
		Dts.Surface,
		vec![
			(String::from("workspace"), String::from("openTextDocument")),
			(String::from("comments"), String::from("createCommentController")),
			(String::from("window"), String::from("showInformationMessage")),
			(String::from("nested"), String::from("inner")),
		]
	);
}
