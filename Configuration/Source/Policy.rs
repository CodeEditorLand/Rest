//! # Policy: authority for the operations that weaken a trust boundary
//!
//! ## Contract
//!
//! - `Sensitive() -> Vec<&'static str>`: the operations that weaken a trust
//!   boundary.
//! - `Ordinary() -> Vec<&'static str>`: the operations Rest realises that are
//!   not security interventions.
//! - `Review(Operation: &str) -> Decision`: classifies one operation as
//!   `Allow`, `Refuse` or `Unknown`.
//! - `Permit(Operation: &str, Grants: &[Grant]) -> Decision`: allows an
//!   ordinary operation; for a sensitive one requires a grant whose
//!   `Operation` matches and whose `Target` and `Scope` are non-empty after
//!   trimming; treats `Unknown` as `Refuse`.
//! - `MUST NOT` treat an absent classification as permission (mechanism:
//!   `Decision::Unknown` arm returns `Refuse`).
//! - Refuses a sensitive operation without a matching grant as `Refuse`
//!   (mechanism: `match`/`any` over `Grants`).
//! - Refuses a grant with an empty target or scope: it authorises nothing
//!   (mechanism: `trim().is_empty()` check).
//!
//! ## Limits
//!
//! - `Permit` does not check that a grant's `Target` or `Scope` names the
//!   actual operation's target; it checks only that they are non-empty.
//! - A matching grant is a guard, not a qualification: it says the caller
//!   asked for the operation, not that the resulting boundary is safe.
//!
//! Because: a grant names the operation, target and scope, so authority is a
//! record rather than any non-empty string.

/// What a caller may do with one operation.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Decision {
	/// The operation is an ordinary mutation.
	Allow,

	/// The operation changes a trust boundary; it needs a matching grant.
	Refuse,

	/// Rest does not classify this operation at all.
	Unknown,
}

/// One statement of authority: this operation, on this target, in this scope.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Grant {
	/// The operation the grant is for.
	pub Operation:&'static str,

	/// What it may be applied to.
	pub Target:&'static str,

	/// The boundary or product scope it was granted in.
	pub Scope:&'static str,
}

/// The operations that weaken a trust boundary.
pub fn Sensitive() -> Vec<&'static str> {
	vec![
		"StripWebviewIframeSandbox",
		"PatchWebviewIframeServiceWorker",
		"RewriteWebviewShellCSP",
		"InjectWebviewBlobURLRewrite",
		"ExposeWorkbenchAccessor",
	]
}

/// The operations Rest realises that are not security interventions.
pub fn Ordinary() -> Vec<&'static str> {
	vec![
		"Artifact",
		"Configure",
		"Disable",
		"Hoist",
		"Inject",
		"Patch",
		"Replace",
		"Rewrite",
		"Sequential",
		"StaticBlock",
		"Strip",
		"Substitute",
	]
}

/// Classify one operation.
pub fn Review(Operation:&str) -> Decision {
	match Sensitive().contains(&Operation) {
		true => Decision::Refuse,

		false => {
			match Ordinary().contains(&Operation) {
				true => Decision::Allow,

				false => Decision::Unknown,
			}
		},
	}
}

/// Whether the grants authorise one operation.
pub fn Permit(Operation:&str, Grants:&[Grant]) -> Decision {
	match Review(Operation) {
		Decision::Allow => Decision::Allow,

		Decision::Refuse => {
			let Authorised = Grants.iter().any(|Each| {
				Each.Operation == Operation
					&& !Each.Target.trim().is_empty()
					&& !Each.Scope.trim().is_empty()
			});

			match Authorised {
				true => Decision::Allow,

				false => Decision::Refuse,
			}
		},

		// An unclassified operation never acquires authority by being unknown.
		Decision::Unknown => Decision::Refuse,
	}
}
