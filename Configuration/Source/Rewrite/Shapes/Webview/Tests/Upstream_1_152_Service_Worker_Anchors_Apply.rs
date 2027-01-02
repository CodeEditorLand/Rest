//! # Rewrite::Shapes::Webview::Tests::Upstream_1_152_Service_Worker_Anchors_Apply: editor 1.152.0 emits the `crypto.subtle` throw on a single line, unlike the Prettier-wrapped form in `Test/PreIndex.html`

/// Editor 1.152.0 emits the `crypto.subtle` throw on a single line, unlike the
/// Prettier-wrapped form in `Test/PreIndex.html`. Every one of the five
/// service-worker edits must apply to the upstream shape.
#[test]
fn Upstream_1_152_Service_Worker_Anchors_Apply() {
	let Patched = match Patch_Service_Worker(
		r#"<!doctype html>
<html>
	<body>
		<script>
			const searchParams = new URL(location.toString()).searchParams;
			const disableServiceWorker = searchParams.has('disableServiceWorker');
			const signalReady = async () => {
				if (!crypto.subtle) {
					// cannot validate, not running in a secure context
					throw new Error(`'crypto.subtle' is not available so webviews will not work. This is likely because the editor is not running in a secure context (https://developer.mozilla.org/en-US/docs/Web/Security/Secure_Contexts).`);
				}
				throw new Error(`Expected '${parentOriginHash}' as hostname or subdomain!`);
			};
			newFrame.src = `./fake.html?${fakeUrlParams.toString()}`;
			if (!options.allowScripts && isSafari) {
				setInterval(() => {
					if (contentDocument.location.pathname.endsWith('/fake.html') && contentDocument.readyState !== 'loading') {
					}
				}, 10);
			}
		</script>
	</body>
</html>
"#,
	) {
		Step::Applied(Text) => Text,

		_ => {
			panic!(
				"expected the service-worker patch to apply to upstream 1.152.0"
			)
		},
	};

	assert_eq!(
		Patched.matches(Marker_Service_Worker).count(),
		4,
		"every service-worker edit must be present"
	);

	assert!(Patched.contains(
		"/* __LAND_DISABLE_WEBVIEW_SW__ */ const disableServiceWorker = true;"
	));

	assert!(Patched.contains("void searchParams;"));

	assert!(Patched.contains("hash-soft"));

	assert!(!Patched.contains("as hostname or subdomain!"));

	assert!(Patched.contains("crypto-soft"));

	assert!(!Patched.contains("'crypto.subtle' is not available"));

	assert!(Patched.contains(
		"/* __LAND_DISABLE_WEBVIEW_SW__ dcl-poll */ if (isSafari) {"
	));

	assert!(
		Patched.contains("if (contentDocument.readyState !== 'loading') {")
	);

	assert!(!Patched.contains("if (!options.allowScripts && isSafari) {"));

	assert!(
		!Patched.contains(
			"contentDocument.location.pathname.endsWith('/fake.html')"
		)
	);

	assert!(Patched.contains("newFrame.src = `./fake.html?"));

	assert!(matches!(Patch_Service_Worker(&Patched), Step::Skipped));
}

use regex::Regex;

use crate::Rewrite::Shapes::Webview::{
	Contract::Marker_Service_Worker::Const as Marker_Service_Worker,
	ServiceWorker::{
		Patch_Service_Worker::Fn as Patch_Service_Worker,
		Step::ServiceWorkerStepEnum as Step,
	},
};
