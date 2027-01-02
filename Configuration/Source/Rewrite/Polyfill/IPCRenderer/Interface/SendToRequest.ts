/**
 * # Rest/Configuration/Source/Rewrite/Polyfill/IPCRenderer/Interface/SendToRequest.ts: one `sendTo` request with its callback and registration timestamp.
 *
 * @module Rewrite/Polyfill/IPCRenderer/Interface/SendToRequest
 */

import type ReplyHandler from "../Type/ReplyHandler.js";

/** SendTo request with callback */
export default interface SendToRequest {
	/** Channel the request is sent on. */
	channel: string;

	/** Arguments passed to `invoke`. */
	args: unknown[];

	/** Called with the reply, or with `{ error }` when the invoke rejects. */
	callback: ReplyHandler;

	/** When the request was registered. */
	timestamp: number;
}
