//! # Test::FactSnapshot::SidePassCache::Support::Row::LifecycleRow: lifecycle phase store row fixture
//!
//! ## Contract
//!
//! - `Fn(Name, Value) -> Store::Upstream::LifecyclePhase::Type`: one lifecycle
//!   phase row with origin
//!   `vs/workbench/services/lifecycle/common/lifecycle.ts#LifecyclePhase.<Name>`.

/// One lifecycle phase row with origin
/// `vs/workbench/services/lifecycle/common/lifecycle.ts#LifecyclePhase.<Name>`.
pub(crate) fn Fn(
	Name: &str,

	Value: u32,
) -> Store::Upstream::LifecyclePhase::Type {
	Store::Upstream::LifecyclePhase::Type {
		Name: Name.to_string(),

		Value,

		Origin: format!(
			"vs/workbench/services/lifecycle/common/lifecycle.ts#LifecyclePhase.{Name}"
		),
	}
}
