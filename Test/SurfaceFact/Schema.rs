//! # Test::SurfaceFact::Schema: surface-fact schema tests: API, proxies, types, dts inventory round-trip and ambient namespaces

#[path = "Schema/DeclaredAPICollectorMapsModelAPIToSurfaceRows.rs"]
pub mod DeclaredAPICollectorMapsModelAPIToSurfaceRows;

#[path = "Schema/DeclaredProxiesCollectorMapsProtocolChannels.rs"]
pub mod DeclaredProxiesCollectorMapsProtocolChannels;

#[path = "Schema/DeclaredTypesCollectorMapsVSCodeDtsInventory.rs"]
pub mod DeclaredTypesCollectorMapsVSCodeDtsInventory;

#[path = "Schema/DtsInventorySerializesWithCamelCaseKeysAndRoundTrips.rs"]
pub mod DtsInventorySerializesWithCamelCaseKeysAndRoundTrips;

#[path = "Schema/DtsInventoryWalksNonExportedAmbientNamespaces.rs"]
pub mod DtsInventoryWalksNonExportedAmbientNamespaces;
