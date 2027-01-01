// @ts-nocheck
/**
 * # Rest/Configuration/Source/Rewrite/Search/Registration.ts: the upstream electron-browser search-service registration `Rewrite::Search` recognises.
 *
 * @module Search/Registration
 *
 * ## Contract
 *
 * - Compiled by `Build.rs` `Rewrite()` into
 *   `OUT_DIR/Rewrite/Search/Registration.js`; tests use it as the
 *   electron-browser original module text.
 * - The four lines are the upstream electron-browser module's import block
 *   plus its `registerSingleton(ISearchService, SearchService, ...)` call.
 *   `Rewrite::Pass::Search::Files` recognises that call from the OXC AST and
 *   also recognises the browser module's
 *   `registerSingleton(ISearchService, RemoteSearchService, ...)` call, then
 *   replaces either module with the one compiled `Search/Service.ts` shim on a
 *   `LandHost` build (`Flavor::ServiceOwner::Of_Process`); the Node server and
 *   server-served routes (`StockUpstream`) keep the upstream registration.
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
