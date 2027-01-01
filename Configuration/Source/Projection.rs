//! # Projection: procedural Rest Container projection presets and generators
//!
//! ## Contract
//!
//! - `Define_Rest_Preset!` generates one zero-sized
//!   `Common::NoticeSupport::SlotPreset` type carrying compile-time
//!   Capability/Tier/Generator (and optional Guard) labels.
//! - `Define_Rest_Projection!` generates one typed `*_Containers()` projection
//!   over an iterator source using `Common::NoticeSupport::Wrap_Preset` (or
//!   `Wrap` for dynamic slots), adopting `ContainerRow::Row_Of` through the
//!   canonical helpers.
//! - `Define_Rest_Law_Test!` generates one law-based behavior test over a Rest
//!   projection using the canonical
//!   `LawKind`/`LawRow`/`Evaluate_Law`/`Evaluate_Law_Rows`/`Law_Coverage` owner
//!   (typed schema, identity uniqueness, non-empty non-parallel roots).
//!
//! ## Limits
//!
//! - Macros only; no runtime registry, table, cache or wrapper.

/// Generates one zero-sized Rest slot preset with compile-time labels.
#[macro_export]
macro_rules! Define_Rest_Preset {

	($Name:ident, $Capability:literal, $Tier:literal, $Generator:literal) => {
		#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
		pub(crate) struct $Name;

		impl Common::NoticeSupport::SlotPreset for $Name {
			const CAPABILITY: &'static str = $Capability;

			const TIER: &'static str = $Tier;

			const GENERATOR: &'static str = $Generator;
		}
	};

	(
		$Name:ident,

		$Capability:literal,

		$Tier:literal,

		$Generator:literal,

		$Guard:literal
	) => {
		#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
		pub(crate) struct $Name;

		impl Common::NoticeSupport::SlotPreset for $Name {
			const CAPABILITY: &'static str = $Capability;

			const TIER: &'static str = $Tier;

			const GENERATOR: &'static str = $Generator;

			const GUARD: &'static str = $Guard;
		}
	};
}

/// Generates one typed Rest projection over an iterator source using a
/// compile-time preset.
#[macro_export]
macro_rules! Define_Rest_Projection {

	($Vis:vis $Name:ident, $Kind:ident, $Preset:ident, $Source:expr, $ID:expr, $Body:expr) => {
		#[must_use]
		$Vis fn $Name() -> Vec<Common::Notice::Container<$Kind>> {
			$Source
				.map(|Row| Common::NoticeSupport::Wrap_Preset_Call::<$Kind, $Preset, _, _, _>($ID, $Body, Row))
				.collect()
		}
	};

	($Vis:vis $Name:ident, $Kind:ident, wrap $Source:expr, $ID:expr, $Body:expr, $Rule:expr, $Origin:expr) => {
		#[must_use]
		$Vis fn $Name() -> Vec<Common::Notice::Container<$Kind>> {
			$Source
				.map(|Row| Common::NoticeSupport::Wrap_Call::<$Kind, _, _, _, _, _>($ID, $Body, $Rule, $Origin, Row))
				.collect()
		}
	};
}

/// Generates one typed Rest projection over an iterator source using a
/// compile-time preset, for non-`Copy` items (the ID closure borrows, the Body
/// closure moves).
#[macro_export]
macro_rules! Define_Rest_Projection_NonCopy {

	($Vis:vis $Name:ident, $Kind:ident, $Preset:ident, $Source:expr, $ID:expr, $Body:expr) => {
		#[must_use]
		$Vis fn $Name() -> Vec<Common::Notice::Container<$Kind>> {
			$Source
				.map(|Row| Common::NoticeSupport::Wrap_Preset_Call_NonCopy::<$Kind, $Preset, _, _, _>($ID, $Body, Row))
				.collect()
		}
	};
}

/// Generates one law-based behavior test over a Rest Container projection.
#[macro_export]
macro_rules! Define_Rest_Law_Test {

	($Name:ident, $Rows:path, $Kind:ty) => {
		#[test]
		fn $Name() {
			let Rows = $Rows();

			assert!(!<$Kind as Common::Notice::ContainerRow>::Row_Is_Empty(&Rows));

			assert!(<$Kind as Common::Notice::ContainerRow>::Row_Count(&Rows).As_U64() > 0);

			let mut Seen = bbtree::unsync::BBTreeSet::new();

			let Unique = Rows.iter().all(|Row| Seen.insert(Row.NoticeID.clone()));

			let Valid = Rows.iter().all(|Row| Row.Validate().is_ok());

			let Laws = vec![
				Common::Notice::Evaluate_Law(Common::Notice::LawKind::Enum::GraphTypedSchema, Valid, "Rest projection validates through Kind hook"),

				Common::Notice::Evaluate_Law(Common::Notice::LawKind::Enum::GraphIdentityUniqueness, Unique, "Rest projection rows have unique NoticeID"),

				Common::Notice::Evaluate_Law(Common::Notice::LawKind::Enum::GraphNoParallelRoots, !Rows.is_empty(), "Rest projection is non-empty Container rows"),
			];

			let Held: Vec<Common::Notice::LawRow> = Laws
				.into_iter()
				.collect::<Result<Vec<_>, _>>()
				.expect("Rest projection must hold typed schema, identity and non-parallel-root laws");

			assert!(!Held.is_empty());

			assert!(Common::Notice::Evaluate_Law_Rows(&Held).is_empty());

			assert!(Common::Notice::Law_Coverage(&Held).is_ok());
		}
	};
}
