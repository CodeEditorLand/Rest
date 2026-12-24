//! # Rewrite::Shapes::Webview::Tests::Pre_Index_Rewrites_Every_Patch_And_Second_Run_Is_Satisfied

use regex::Regex;
use crate::Rewrite::Shapes::Webview::Contract::Effect::Enum as Effect;
use crate::Rewrite::Shapes::Webview::Contract::Marker_Service_Worker::Const as Marker_Service_Worker;
use crate::Rewrite::Shapes::Webview::Contract::Marker_Sandbox::Const as Marker_Sandbox;
use crate::Rewrite::Shapes::Webview::Contract::Marker_Blob::Const as Marker_Blob;
use crate::Rewrite::Shapes::Webview::Contract::Marker_Csp::Const as Marker_Csp;
use crate::Rewrite::Shapes::Webview::Apply::Apply::Fn as Apply;
use crate::Rewrite::Shapes::Webview::Tests::Support::Pre_Index_Module::Const as Pre_Index_Module;
use crate::Rewrite::Shapes::Webview::Tests::Support::Pre_Index::Const as Pre_Index;


	#[test]
	fn Pre_Index_Rewrites_Every_Patch_And_Second_Run_Is_Satisfied() {
		let First = match Apply(Pre_Index_Module, Pre_Index) {
			Some(Effect::Rewritten(Text)) => Text,

			Other => panic!("expected rewrite, got {:?}", Other),
		};

		assert!(First.contains(Marker_Service_Worker));

		assert!(First.contains("const disableServiceWorker = true;"));

		assert!(First.contains("void searchParams;"));

		assert!(First.contains("hash-soft"));

		assert!(First.contains("crypto-soft"));

		assert!(First.contains(
			"/* __LAND_DISABLE_WEBVIEW_SW__ dcl-poll */ if (isSafari) {"
		));

		assert!(
			First.contains("if (contentDocument.readyState !== 'loading') {")
		);

		assert!(!First.contains("if (!options.allowScripts && isSafari) {"));

		assert!(!First.contains("/fake.html"));

		assert!(First.contains(Marker_Sandbox));

		assert!(!First.contains("newFrame.setAttribute"));

		assert!(First.contains(Marker_Blob));

		assert!(First.contains("__LAND_WEBVIEW_BLOB_URL_REWRITE_SCRIPT__"));

		assert!(First.contains(
			"Document.prototype.write = function landBlobRewriteWrite()"
		));

		assert!(First.contains("vscode-webview-resource:\\/\\/[^\"'\\s)]+"));

		assert!(First.contains(Marker_Csp));

		assert!(
			First.contains("'unsafe-inline' 'unsafe-eval' 'wasm-unsafe-eval'")
		);

		assert!(
			!First
				.contains("content=\"default-src 'none'; script-src 'self';\"")
		);

		// The script lands immediately before the closing body tag.
		let BlobAt = match First.find(Marker_Blob) {
			Some(Each) => Each,

			None => panic!("blob marker missing"),
		};

		assert!(
			BlobAt
				< (match First.rfind("</body>") {
					Some(Each) => Each,

					None => panic!("closing body missing"),
				})
		);

		assert_eq!(Apply(Pre_Index_Module, &First), Some(Effect::Satisfied));
	}
