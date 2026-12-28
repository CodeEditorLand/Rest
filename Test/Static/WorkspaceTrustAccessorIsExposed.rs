/// The accessor exposes the live workbench workspace-trust service so Sky's
/// `sky://workspace/trustChanged` listener reaches it instead of only updating
/// globals/DOM attributes.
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

	// The exposed interface is the upstream owner; the method Sky calls must
	// exist there (no parallel implementation).
	let Upstream = include_str!(
		"../../../Dependency/Microsoft/Dependency/Editor/src/vs/platform/workspace/common/workspaceTrust.ts"
	);

	assert!(
		Upstream.contains("export interface IWorkspaceTrustManagementService"),

		"the upstream interface is the canonical owner"
	);

	assert!(
		Upstream
			.contains("setWorkspaceTrust(trusted: boolean): Promise<void>;"),

		"the upstream interface declares setWorkspaceTrust(boolean)"
	);

	// The Sky listener is the consumer that reads the bag key.
	let Listener = include_str!(
		"../../../Sky/Source/Function/Sky/Bridge/InstallDeadChannelListeners.ts"
	);

	assert!(
		Listener.contains("WorkspaceTrust?: {"),

		"the Sky listener reads WorkspaceTrust from the services bag"
	);

	assert!(
		Listener.contains("Trust.setWorkspaceTrust(Trusted);"),

		"the Sky listener calls setWorkspaceTrust on the exposed service"
	);
}
