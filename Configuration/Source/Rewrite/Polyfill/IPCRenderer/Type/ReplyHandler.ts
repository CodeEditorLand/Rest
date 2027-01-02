/**
 * # Rest/Configuration/Source/Rewrite/Polyfill/IPCRenderer/Type/ReplyHandler.ts: reply handler for the client-side request-reply pattern.
 *
 * @module Rewrite/Polyfill/IPCRenderer/Type/ReplyHandler
 */

/**
 * Reply handler for client-side request-reply pattern
 */
type ReplyHandler = (response: unknown) => void;

export type { ReplyHandler as default };
