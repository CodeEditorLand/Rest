//! # Test::Substitute::Install: substitute install tests: provider writes, gallery fallback and telemetry extension

#[path = "Install/InstallWritesProvidersAndReplacesOnce.rs"]
pub mod InstallWritesProvidersAndReplacesOnce;

#[path = "Install/GalleryProviderFallsBackToMountain.rs"]
pub mod GalleryProviderFallsBackToMountain;

#[path = "Install/TelemetryProviderExtendsNative.rs"]
pub mod TelemetryProviderExtendsNative;

#[path = "Install/GalleryLeavesWriteInOrder.rs"]
pub mod GalleryLeavesWriteInOrder;
