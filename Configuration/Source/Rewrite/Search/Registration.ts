// @ts-nocheck
/**
 * # Rest/Configuration/Source/Rewrite/Search/Registration.ts: the upstream search-service registration `Rewrite::Search` replaces.
 *
 * @module Search/Registration
 *
 * ## Contract
 *
 * - Compiled by `Build.rs` `Rewrite()` into
 *   `OUT_DIR/Rewrite/Search/Registration.js`; `Search.rs` includes that
 *   output and matches it against the module's original registration tail.
 * - The four lines are the upstream module's import block plus its
 *   `registerSingleton(ISearchService, SearchService, ...)` call, which is
 *   what `Rewrite::Search` replaces with `Search/Service.ts`.
 *
 * ## Limits
 *
 * - Anchor only: it is never emitted into the tree; it names the exact
 *   compiled text the upstream module must still carry.
 * - Depends on the bundler keeping every import, so each binding is used by the
 *   `registerSingleton` call; an unused import would be elided and the
 *   compiled anchor would no longer match.
 */

import {
	InstantiationType,
	registerSingleton,
} from "../../../../platform/instantiation/common/extensions.js";

import { ISearchService } from "../common/search.js";

import { SearchService } from "../common/searchService.js";

registerSingleton(ISearchService, SearchService, InstantiationType.Delayed);
