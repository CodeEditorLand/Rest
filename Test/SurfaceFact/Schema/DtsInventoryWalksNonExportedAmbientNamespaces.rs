//! # Rest::Test::SurfaceFact::Schema::DtsInventoryWalksNonExportedAmbientNamespaces: bare ambient namespaces are surface
//!
//! ## Contract
//!
//! - A bare `namespace` inside `declare module 'vscode'` is an ambient export:
//!   it counts as a namespace and its exported members contribute typed surface
//!   member rows, just like an `export namespace`.
//! - Only exported namespace members add member counts and surface rows;
//!   non-exported members are skipped.
//! - Each surface member row records the declared member kind (`function`,
//!   `property` for a non-event `const`, `variable` for `let`, `event` for an
//!   `Event`-typed `const`, or `namespace`) and the raw leading JSDoc block
//!   (empty when the declaration has no JSDoc).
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
		/** Opens a document. */
		export function openTextDocument(): void;
		/** Fires when documents change. */
		export const onDidChangeTextDocument: Event<TextDocumentChangeEvent>;
		/** The workspace name. */
		export const name: string;
		/** The active editor. */
		export let activeEditor: Document | undefined;
		function hiddenWorkspaceHelper(): void;
	}

	namespace comments {
		/** Creates a comment controller. */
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

	assert_eq!(Dts.Members, 7);

	let Member =
		|Namespace: &str, Name: &str, Kind: &str, Documentation: &str| {
			LibraryRest::Schema::Inventory::Dts::SurfaceMember {
				Namespace: String::from(Namespace),

				Name: String::from(Name),

				Kind: String::from(Kind),

				Documentation: String::from(Documentation),
			}
		};

	assert_eq!(
		Dts.Surface,
		vec![
			Member(
				"workspace",
				"openTextDocument",
				"function",
				"/** Opens a document. */"
			),
			Member(
				"workspace",
				"onDidChangeTextDocument",
				"event",
				"/** Fires when documents change. */"
			),
			Member(
				"workspace",
				"name",
				"property",
				"/** The workspace name. */"
			),
			Member(
				"workspace",
				"activeEditor",
				"variable",
				"/** The active editor. */"
			),
			Member(
				"comments",
				"createCommentController",
				"function",
				"/** Creates a comment controller. */"
			),
			Member("window", "showInformationMessage", "function", ""),
			Member("nested", "inner", "namespace", ""),
		]
	);
}
