/// The accessor exposes the live workbench workspace-trust service so Sky's
/// `sky://workspace/trustChanged` listener reaches it instead of only updating
/// globals/DOM attributes. The upstream interface and the Sky listener are
/// owned by their own trees; this test checks the Rest-owned accessor only.
#[test]
pub fn Fn() {
	let Accessor = include_str!(
		"../../Configuration/Source/Rewrite/Program/Payload/CELExposeAccessor.ts"
	);

	assert!(
		Accessor.contains(
			"import { IWorkspaceTrustManagementService } from \"../../platform/workspace/common/workspaceTrust.js\";"
		),

		"the accessor imports IWorkspaceTrustManagementService from the canonical upstream module"
	);

	assert!(
		Accessor.contains("WorkspaceTrust: Resolve("),
		"the accessor exposes WorkspaceTrust in __CEL_SERVICES__"
	);
}
