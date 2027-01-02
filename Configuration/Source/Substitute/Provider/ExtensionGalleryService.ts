// @ts-nocheck
/**
 * # Rest/Configuration/Source/Substitute/Provider/ExtensionGalleryService.ts: the Mountain-backed extension gallery; thin router over the decomposed provider leaves.
 *
 * @module Substitute/Provider/ExtensionGalleryService
 *
 * ## Contract
 *
 * - Compiled by `Configuration/Build.rs` `Scripts()` to
 *   `OUT_DIR/Substitute/Provider/ExtensionGalleryService.js` and written by
 *   `Substitute::Install` to
 *   `vs/platform/extensionManagement/common/CELGalleryService.js`.
 * - Extends the upstream `AbstractExtensionGalleryService` copied beside it to
 *   `CELNativeExtensionGalleryService.js`, so the workbench's
 *   `WorkbenchExtensionGalleryService` subclass, the compatibility helpers and
 *   the asset/version helpers keep their upstream behaviour.
 * - Overrides the network-facing methods with Mountain's `extensions:*`
 *   handlers: `query` uses `extensions:search` and forwards one options object
 *   (`text`, `pageSize`, `offset`, `sortBy`, `sortOrder`, `category`,
 *   `targetPlatform`, `productVersion`, `compatible`, `preRelease`, `exclude`,
 *   `source`);
 *   `getExtensions` uses `extensions:query` and forwards
 *   `{ targetPlatform, productVersion, compatible, preRelease, version,
 *   queryAllVersions, source, includeBlockedVersions }` in argument 2; when
 *   `queryAllVersions` is true and more than one identifier is requested, it
 *   queries each identifier separately (Mountain's single-identifier form
 *   returns the full version history) and concatenates the rows; `download`
 *   uses `extensions:download` with
 *   `[id, version, targetPlatform]` plus a trailing options object when no
 *   version is pinned; it copies the returned VSIX to the caller's location
 *   through
 *   `IFileService.copy`; `getManifest` downloads the VSIX and calls
 *   `extensions:getManifest`; `getExtensionsControlManifest` uses
 *   `extensions:getExtensionsControlManifest`.
 * - `MUST` keep upstream behaviour when the host invoke is absent (browser
 *   unit tests, Node CLI, or any non-hosted consumer): every overridden
 *   network method delegates to the copied upstream implementation
 *   (`super.query`, `super.getExtensions`, `super.getManifest`, ...), so the
 *   caller's `IRequestService`, marketplace deprecation parsing, control
 *   manifest and authorization rules run unchanged.
 * - `MUST` fall back gracefully when a handler fails while the host invoke is
 *   installed: `query` returns an empty pager, `getExtensions` returns `[]`,
 *   `getManifest` returns `null`, and `isEnabled` reports `true` whenever the
 *   Land host invoke is installed (Mountain serves the gallery routes
 *   independently of `product.json`); only a host without the invoke falls
 *   back to the upstream manifest check (mechanism: `MountainInvoke` rejection
 *   handling and the `isEnabled` check).
 * - `getReadme`/`getChangelog` fetch the resource through the configured
 *   `extensionsGallery.resourceUrlTemplate` with `fetch`, abort the request
 *   when the caller's cancellation token fires, and answer `""` on failure or
 *   cancellation. When the product carries no `resourceUrlTemplate` (or the
 *   direct fetch fails) they fall back to Mountain's
 *   `extensionGallery:getReadme`/`extensionGallery:getChangelog` routes, which
 *   read the registry's Open VSX file endpoint even without a product gallery
 *   object. A cancelled token answers `""` without calling either path.
 * - `isSigned` and `assets.signature` are derived from the version row's
 *   `Microsoft.VisualStudio.Services.VsixSignature` file asset (or the raw
 *   `signature`/`isSigned` fields); `assets.coreTranslations` is derived from
 *   the row's `Microsoft.VisualStudio.Code.Translation.<LOCALE>` file assets.
 *   `downloadSignatureArchive` fetches the signature asset URL and writes the
 *   bytes through `IFileService.writeFile`; it throws `No signature asset
 *   found` when the extension carries no signature asset. Both asset fetches
 *   accept an optional `CancellationToken` and abort after a 30 s timeout.
 * - `getCoreTranslation` fetches the matching locale's translation asset URL
 *   and parses the JSON body, answering `null` when the asset is absent or the
 *   fetch/parse fails.
 * - `detailsLink` uses the product's `extensionsGallery.itemUrl` when present,
 *   else the build-generated `globalThis.__LAND_EXTENSIONS_GALLERY__.itemUrl`
 *   (the boot `Backfill` fragment publishes the `const __LandGallery` Rest's
 *   build emits from the single authored `Element/Sky/Public/product.json`),
 *   else the editor's own `vscode:extension/<id>` URI. No registry URL literal
 *   lives in this provider.
 * - `getAllVersions` merges Mountain's version rows by version string, keeping
 *   every target platform for a version; `getAllCompatibleVersions` asks
 *   Mountain for engine-compatible rows (`compatible: true` with the product
 *   version) and then keeps only versions whose target platform is compatible
 *   and whose `engines.vscode` accepts the product version/date. Each mapped
 *   gallery extension's `allTargetPlatforms` carries every target platform its
 *   `versions` rows name, not only the primary version's platform.
 * - `getCompatibleExtension` returns the extension when compatible; otherwise,
 *   when the allowed-extensions service allows it, it queries the gallery with
 *   `compatible`, `queryAllVersions` and the product version for another
 *   compatible version and returns the first row or `null`.
 * - Re-exports `getBlockingInfo`, `sortExtensionVersions`,
 *   `filterLatestExtensionVersionsForTargetPlatform` and
 *   `getGalleryLinkTemplate` from the native copy so every upstream import of
 *   the replaced module keeps resolving.
 * - Carries the `LAND_SUBSTITUTE_GALLERY` legal-comment marker for idempotent
 *   placement.
 *
 * ## Limits
 *
 * - Mountain's `extensions:query` returns the full version history for a
 *   single identifier and only the primary version per row for multiple
 *   identifiers; `version` is forwarded only when a single identifier is
 *   requested. `queryAllVersions` is realised by querying each identifier
 *   separately; `source` is forwarded and Mountain logs it as the request
 *   source, while `includeBlockedVersions` is forwarded but Mountain does not
 *   read it (Open VSX publishes no blocked-version metadata).
 * - `query` forwards text, page size, offset, `sortBy`/`sortOrder`/`category`/
 *   `targetPlatform` and the `productVersion`/`compatible`/`preRelease`
 *   options; Mountain's `extensions:search` applies `exclude` client-side
 *   (identifiers removed from the returned page), logs `source`, and parses
 *   `tag:`/`featured` terms out of the text: a `tag:<value>` term filters the
 *   page by the extension's detail tags (one detail read per surviving entry),
 *   and a `featured` term is refused because Open VSX has no featured set (this
 *   provider surfaces that refusal as its empty-page fallback). `sortBy`
 *   aliases are normalised to VS Code `SortBy` spellings (`InstallCount`,
 *   `AverageRating`, `WeightedRating`, `PublisherName`, `Title`,
 *   `LastUpdatedDate`, `PublishedDate`, `NoneOrRelevance`) and `sortOrder` to
 *   `Ascending`/`Descending`; a `category:<value>` term is extracted from the
 *   text and also sent as `category`. Client-side `exclude`/tag filtering keeps
 *   the registry's `total`, so a filtered page can hold fewer rows than
 *   requested.
 * - Signature and translation assets exist only when the registry row names
 *   them; `isSigned` reflects the registry's published signature asset rather
 *   than a local verification. Mountain's gallery download now fetches and
 *   verifies a registry-published `.signature.zip` against the downloaded VSIX
 *   (`Gallery::API::Download::Download_With_Options`) before caching it, unless
 *   the caller's options carry `donotVerifySignature: true` or
 *   `verifySignature: false`; a failed archive fetch/check fails the download
 *   and removes the staged VSIX, and a package with no published archive is
 *   accepted (logged). This provider's `download` forwards `[id, version,
 *   targetPlatform]` and, when no version is pinned, its options object
 *   (`compatible`, `preRelease`, `productVersion`), so verification stays on.
 *   `reportStatistic` is a best-effort no-op; Mountain's
 *   `extensionGallery:reportStatistic` route is a matching no-op and
 *   `extensionGallery:getStatistics` refuses explicitly because Open VSX has
 *   no statistics endpoint.
 * - `getCoreTranslation` and `downloadSignatureArchive` accept an optional
 *   third `CancellationToken` argument and abort the fetch when it fires or
 *   after 30 s; the pre-existing two-argument callers keep working with no
 *   cancellation. A caller that passes no token still gets the timeout.
 * - `getManifest` caches a successful manifest per `id@version#targetPlatform`
 *   for the service's lifetime; a `null` result (transient failure) is not
 *   cached, so the next attempt retries (and drops the cached download URI so
 *   a cleaned cache is re-downloaded). A cleaned download cache is re-fetched
 *   by `download` too.
 * - Local VSIX signature verification and trust anchors are Mountain's
 *   `extensions:install` policy (`LAND_EXTENSION_TRUST_ANCHOR_SHA256` or
 *   product.json `extensionsGallery.trustedSignerSHA256` pins); the gallery
 *   download verification is integrity-only (CMS signature + manifest digests,
 *   no certificate chain/revocation/timestamp), and this provider only reports
 *   the registry-published `isSigned`/signature asset.
 * - In a process without the Land host invoke (browser unit tests and the Node
 *   CLI/server consumers of `ExtensionGalleryServiceWithNoStorageService`),
 *   the whole service is the upstream network-backed implementation: `isEnabled`
 *   uses the manifest check and every network method uses `IRequestService`.
 *
 * Implementation lives under `ExtensionGalleryService/`: host invoke access in
 * `Function/Host/`, legacy decorator helpers in `Function/Decorator/`, query
 * normalization and category parsing in `Function/Query/`, gallery row mapping
 * in `Function/Gallery/`, version and download-key helpers in
 * `Function/Version/`, the provider classes in `Class/`, and the asset fetch
 * timeout in `Value/`. The entry stays the compiled and installed module
 * (`OUT_DIR/Substitute/Provider/ExtensionGalleryService.js`); its leaves are
 * compiled under `OUT_DIR/Substitute/Provider/ExtensionGalleryService/` and
 * placed beside it by `Substitute::Install`.
 */

/*! LAND_SUBSTITUTE_GALLERY */

export { default as AbstractExtensionGalleryService } from "./ExtensionGalleryService/Class/AbstractExtensionGalleryService.js";

export { default as ExtensionGalleryService } from "./ExtensionGalleryService/Class/ExtensionGalleryService.js";

export { default as ExtensionGalleryServiceWithNoStorageService } from "./ExtensionGalleryService/Class/ExtensionGalleryServiceWithNoStorageService.js";

export {
	getBlockingInfo,

	sortExtensionVersions,

	filterLatestExtensionVersionsForTargetPlatform,

	getGalleryLinkTemplate,
} from "./CELNativeExtensionGalleryService.js";
