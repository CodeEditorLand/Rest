/**
 * # Rest/Configuration/Source/Rewrite/Polyfill/FileProtocol.ts: polyfill for VS Code's `vscode-file://` and related protocols.
 *
 * @module FileProtocolShim
 *
 * ## Contract
 *
 * - `installFileProtocolShim()`: claims `__FILE_PROTOCOL_SHIM_INSTALLED__` and replaces `window.fetch` with an interceptor that routes matching URLs to a protocol handler; a second call is a no-op. This module is the sole owner of `vscode-file://` fetch interception (Wind's `Shim/NetworkProxy.ts` is a no-op).
 * - `vscode-file://`: `GET` reads through `file:read` with the decoded path as the first positional argument and returns the bytes as a `Uint8Array`; `PUT`/`POST` and any other method fail and the handler returns the error in the response.
 * - `vscode-userdata://`: reads `file:user_data_path`, then `file:read` with `<userData>/<path>`; any failure returns empty content with no error.
 * - `vscode-resource://`: calls `cocoon:get_extension_resource` with `{ extension_id, resource_path }`.
 * - `vscode-remote://`: calls `cocoon:read_remote_file` with `{ host, path }`.
 * - `file://`: a `FileHandler` (`file:read`) is registered, but `needsInterception` excludes `file`, so fetch interception never routes it.
 * - MUST return binary content as a `Uint8Array`; a response body is never a raw object.
 *
 * ## Limits
 *
 * - `vscode-file://` writes are not implemented.
 * - Any failure inside the interceptor falls back to the original `window.fetch`; the error is not surfaced to the caller.
 * - MIME types are inferred from the path extension only, with `application/octet-stream` as the fallback.
 */

import Channel from "@codeeditorland/wind/Target/IPC/Channel.js";

import { Claim } from "./Claim.js";

import { Invoke as invokeTauri } from "./Tauri.js";

// ============================================================================
// Types
// ============================================================================

/** A protocol request parsed from a custom URL. */
interface FileSystemRequest {

	/** Protocol without its trailing colon (`vscode-file`, `file`). */
	protocol: string;

	/** Path component with the leading slash removed. */
	path: string;

	/** Query parameters as string values. */
	query?: Record<string, string>;

	/** Request headers, when the interceptor passed them. */
	headers?: Headers;
}

/** What a protocol handler returns for one request. */
interface FileSystemResponse {

	/**
	 * Body for the synthetic `Response`. `Uint8Array` is the canonical
	 * binary shape (WASM, fonts, images); `string` is used for text
	 * where a text/plain fallback is acceptable. Never return a raw
	 * object here - `new Response(object)` coerces to `"[object Object]"`
	 * which corrupts every binary consumer (breaks TextMate's WASM
	 * load with "module doesn't start with '\0asm'").
	 */
	content: Uint8Array | string | Blob | null;

	/** Handler failure; the interceptor throws it and falls back to native fetch. */
	error?: Error;

	/** Response metadata used to build the `Response` headers. */
	metadata?: {
		/** `Content-Type` header value; defaults to `application/octet-stream`. */
		mime?: string;

		/** Declared for completeness; the interceptor does not emit it. */
		version?: string;

		/** Declared for completeness; the interceptor does not emit it. */
		etag?: string;

		/** `Last-Modified` header value. */
		lastModified?: string;
	};
}

/** One protocol's matcher and async handler. */
interface ProtocolHandler {

	/** Protocol this handler owns, without its trailing colon (`vscode-file`, `file`). */
	protocol: string;

	/** Whether fetch interception should route this protocol to the handler. */
	intercept: boolean;

	/** Whether this handler owns `req.protocol`. */
	matches(req: FileSystemRequest): boolean;

	/** Produce the response for one matching request; a failed read is returned as `error`, not thrown. */
	handle(req: FileSystemRequest): Promise<FileSystemResponse>;
}

// ============================================================================
// Protocol Handlers
// ============================================================================

/**
 * Handler for `vscode-file://`: reads through `file:read`; writes are refused.
 */
const VSCodeFileHandler: ProtocolHandler = {

	protocol: "vscode-file",

	intercept: true,

	matches(req: FileSystemRequest): boolean {
		return req.protocol === this.protocol;
	},

	async handle(req: FileSystemRequest): Promise<FileSystemResponse> {
		try {
			// Decode URI-encoded path
			const decodedPath = decodeURIComponent(req.path);

			// Determine if this is a read or write request
			const method =
				(req.headers?.get("X-Http-Method") as string) || "GET";

			if (method === "GET" || !method) {
				// Mountain's `file:read` expects positional args (`Vec<Value>`)
				// and returns `{ buffer: <base64> }`. The previous shape here
				// (`{ path, encoding: "utf8" }` as a named-object arg) was
				// wrong on TWO axes:
				//
				//   1. `MountainIPCInvoke` deserialises `params` into
				//      `Vec<Value>`, so a single path/URI value must be the
				//      first array element - not an object of named fields.
				//   2. Mountain ignores an `encoding` arg; it always returns
				//      raw bytes. The `encoding: "utf8"` hint was already a
				//      no-op, but its presence implied that `content` would
				//      be a UTF-8 string. For binary files like
				//      `onig.wasm` that lie is catastrophic: the WASM
				//      loader gets `new Response("[object Object]")` and
				//      throws `WebAssembly.Module doesn't parse at byte 0:
				//      module doesn't start with '\0asm'`, which is exactly
				//      the TextMate syntax-highlighting regression.
				//
				// Fix: invoke with positional array args, receive the
				// `{ buffer: <base64> }` envelope, and return a Uint8Array
				// so `new Response(content, ...)` emits the correct bytes.
				const Raw = await invokeTauri<
					| { buffer?: number[] | string | Uint8Array }

					| number[]
					| string
					| null
					| undefined
				>(Channel.FileRead, [decodedPath]);

				return {
					content: UnwrapReadResult(Raw),

					metadata: {
						lastModified: new Date().toISOString(),

						mime: inferMIMEType(decodedPath),
					},
				};
			} else if (method === "PUT" || method === "POST") {
				// Writes are not implemented on this handler.
				throw new Error("File write not implemented via GET handler");
			}

			throw new Error(`Unsupported method: ${method}`);
		} catch (error: unknown) {
			return {
				content: null,

				error:
					error instanceof Error ? error : new Error(String(error)),
			};
		}
	},
};

/**
 * Decode a base64 payload from Mountain into raw bytes. The renderer is a
 * webview, so it has `atob` rather than Node's `Buffer`.
 */
function DecodeBase64(Encoded: string): Uint8Array {

	const Binary = atob(Encoded);

	const Bytes = new Uint8Array(Binary.length);

	for (let Index = 0; Index < Binary.length; Index++) {
		Bytes[Index] = Binary.charCodeAt(Index);
	}

	return Bytes;
}

/**
 * Unwrap the shape Mountain's `file:read` handler returns into a `Uint8Array`
 * or string suitable for `new Response(content, ...)`. Shapes accepted, in
 * the order they are tested:
 *
 *   - `null | undefined`        - empty `Uint8Array`
 *   - `string`                  - returned unchanged (legacy text return)
 *   - `Uint8Array`              - returned unchanged
 *   - `number[]`                - wrapped in a `Uint8Array`
 *   - `{ buffer: Uint8Array }`  - `buffer` returned unchanged
 *   - `{ buffer: string }`      - base64-decoded into a `Uint8Array`
 *   - `{ buffer: number[] }`    - legacy handler output, wrapped in a `Uint8Array`
 *   - anything else             - empty `Uint8Array`
 *
 * A string is passed through as text; Mountain returning a string for a binary
 * path would corrupt the body, so binary paths (WASM, fonts) rely on the
 * envelope being bytes.
 */
function UnwrapReadResult(
	Raw:
		| { buffer?: number[] | string | Uint8Array }
		| number[]
		| string
		| null
		| undefined,
): Uint8Array | string {

	if (Raw === null || Raw === undefined) {
		return new Uint8Array(0);
	}

	if (typeof Raw === "string") {
		return Raw;
	}

	if (Raw instanceof Uint8Array) {
		return Raw;
	}

	if (Array.isArray(Raw)) {
		return new Uint8Array(Raw);
	}

	const Buffer = (Raw as { buffer?: number[] | string | Uint8Array }).buffer;

	if (Buffer instanceof Uint8Array) {
		return Buffer;
	}

	if (typeof Buffer === "string") {
		return DecodeBase64(Buffer);
	}

	if (Array.isArray(Buffer)) {
		return new Uint8Array(Buffer);
	}

	// Unknown shape - return an empty buffer rather than a stringified
	// object. A failing WASM load is easier to diagnose as "zero bytes"
	// than as "corrupt [object Object]".
	return new Uint8Array(0);
}

/**
 * Handle vscode-userdata:// protocol requests
 * Routes to user data directory in Mountain
 */
const VSCodeUserDataHandler: ProtocolHandler = {

	protocol: "vscode-userdata",

	intercept: true,

	matches(req: FileSystemRequest): boolean {
		return req.protocol === this.protocol;
	},

	async handle(req: FileSystemRequest): Promise<FileSystemResponse> {
		try {
			// Get user data path from Mountain
			// No generated owner yet: `file:user_data_path` is absent from
			// the Common IPC channel registry / Wind `Channel.ts` mirror.
			const userDataPath = await invokeTauri<string>(
				"file:user_data_path",

				{},
			);

			// Positional-array args + binary-safe unwrap - see the
			// `VSCodeFileHandler` comment for the reasoning. The
			// user-data tier serves JSON/plain-text more often than
			// binary, but the same invariant holds: never let a raw
			// `{ buffer: ... }` envelope reach `new Response(...)`.
			const Raw = await invokeTauri<
				| { buffer?: number[] | string | Uint8Array }

				| number[]
				| string
				| null
				| undefined
			>(Channel.FileRead, [`${userDataPath}/${req.path.replace(/^\//, "")}`]);

			return {
				content: UnwrapReadResult(Raw),

				metadata: {
					lastModified: new Date().toISOString(),

					mime: inferMIMEType(req.path),
				},
			};
		} catch (error: unknown) {
			// Any failure (including a missing file) yields empty content and no error.
			return {
				content: "",

				error: undefined,
			};
		}
	},
};

/**
 * Handle vscode-resource:// protocol requests
 * Routes to extension resources via Cocoon
 */
const VSCodeResourceHandler: ProtocolHandler = {

	protocol: "vscode-resource",

	intercept: true,

	matches(req: FileSystemRequest): boolean {
		return req.protocol === this.protocol;
	},

	async handle(req: FileSystemRequest): Promise<FileSystemResponse> {
		try {
			// Parse extension resource path: vscode-resource://{extensionId}/{path}
			const [extensionId, ...pathParts] = req.path
				.split("/")
				.filter(Boolean);

			const resourcePath = pathParts.join("/");

			// Request the resource from Cocoon through the Tauri command
			// No generated owner yet: `cocoon:get_extension_resource` is
			// absent from the Common IPC channel registry / Wind mirror.
			const content = await invokeTauri<string>(
				"cocoon:get_extension_resource",

				{
					extension_id: extensionId,
					resource_path: resourcePath,
				},
			);

			return {
				content,

				metadata: {
					mime: inferMIMEType(resourcePath),
				},
			};
		} catch (error: unknown) {
			return {
				content: null,

				error:
					error instanceof Error ? error : new Error(String(error)),
			};
		}
	},
};

/**
 * Handle vscode-remote:// protocol requests
 * Routes to remote file system via Cocoon
 */
const VSCodeRemoteHandler: ProtocolHandler = {

	protocol: "vscode-remote",

	intercept: true,

	matches(req: FileSystemRequest): boolean {
		return req.protocol === this.protocol;
	},

	async handle(req: FileSystemRequest): Promise<FileSystemResponse> {
		try {
			// Parse remote path: vscode-remote://{host}/{path}
			const [host, ...pathParts] = req.path.split("/").filter(Boolean);

			const remotePath = pathParts.join("/");

			// Request the file from Cocoon through the Tauri command
			// No generated owner yet: `cocoon:read_remote_file` is absent
			// from the Common IPC channel registry / Wind mirror.
			const content = await invokeTauri<string>(
				"cocoon:read_remote_file",

				{
					host,
					path: remotePath,
				},
			);

			return {
				content,

				metadata: {
					mime: inferMIMEType(remotePath),
				},
			};
		} catch (error: unknown) {
			return {
				content: null,

				error:
					error instanceof Error ? error : new Error(String(error)),
			};
		}
	},
};

/**
 * Handle standard file:// protocol requests
 */
const FileHandler: ProtocolHandler = {

	protocol: "file",

	// Standard file:// is handled by Tauri's security model, not fetch interception.
	intercept: false,

	matches(req: FileSystemRequest): boolean {
		return req.protocol === this.protocol;
	},

	async handle(req: FileSystemRequest): Promise<FileSystemResponse> {
		try {
			const decodedPath = decodeURIComponent(req.path);

			// Positional-array args + binary-safe unwrap - see the
			// `VSCodeFileHandler` comment for the full reasoning.
			const Raw = await invokeTauri<
				| { buffer?: number[] | string | Uint8Array }

				| number[]
				| string
				| null
				| undefined
			>(Channel.FileRead, [decodedPath]);

			return {
				content: UnwrapReadResult(Raw),

				metadata: {
					lastModified: new Date().toISOString(),

					mime: inferMIMEType(decodedPath),
				},
			};
		} catch (error: unknown) {
			return {
				content: null,

				error:
					error instanceof Error ? error : new Error(String(error)),
			};
		}
	},
};

// ============================================================================
// Protocol Registry
// ============================================================================

/** The registered handlers, in lookup order. */
const PROTOCOL_HANDLERS: ProtocolHandler[] = [
	VSCodeFileHandler,

	VSCodeUserDataHandler,

	VSCodeResourceHandler,

	VSCodeRemoteHandler,

	FileHandler,
];

/**
 * Protocols routed by fetch interception, derived from the handler registry so
 * the protocol set has a single owner.
 */
const INTERCEPTED_PROTOCOLS: ReadonlySet<string> = new Set(
	PROTOCOL_HANDLERS.filter((handler) => handler.intercept).map(
		(handler) => handler.protocol,
	),
);

/**
 * Find matching handler for a request
 */
function findHandler(req: FileSystemRequest): ProtocolHandler | null {

	return PROTOCOL_HANDLERS.find((handler) => handler.matches(req)) ?? null;
}

// ============================================================================
// URL Parsing
// ============================================================================

/**
 * Parse custom protocol URL
 */
function parseProtocolURL(url: string): FileSystemRequest {

	try {
		const parsed = new URL(url);

		// Extract protocol (remove trailing colon)
		// vscode-file: → vscode-file
		const protocol = parsed.protocol.replace(/:$/, "");

		// Get path, removing leading slash if present
		const path = parsed.pathname.replace(/^\//, "");

		// Parse query string
		const query: Record<string, string> = {};

		parsed.searchParams.forEach((value, key) => {
			query[key] = value;
		});

		return {
			path,

			protocol,

			query,
		};
	} catch (error) {
		throw new Error(`Invalid protocol URL: ${url}`);
	}
}

// ============================================================================
// MIME Type Inference
// ============================================================================

/**
 * Infer MIME type from file path
 */
function inferMIMEType(path: string): string {
	const extension = path.split(".").pop()?.toLowerCase();

	// No shared MIME table exists elsewhere in Rest (checked Common/Sky and
	// Configuration/Source), so this map stays local until one is introduced.
	const mimeMap: Record<string, string> = {
		css: "text/css",

		gif: "image/gif",

		htm: "text/html",

		html: "text/html",

		jpeg: "image/jpeg",

		jpg: "image/jpeg",

		js: "application/javascript",

		json: "application/json",

		md: "text/markdown",

		png: "image/png",

		svg: "image/svg+xml",

		ts: "application/typescript",

		txt: "text/plain",

		wasm: "application/wasm",

		xml: "application/xml",
	};

	return mimeMap[extension ?? ""] ?? "application/octet-stream";
}

// ============================================================================
// Fetch Interception
// ============================================================================

/**
 * Override native fetch to intercept protocol requests
 */
function installFetchInterception(): void {
	const originalFetch = window.fetch;

	window.fetch = async function interceptFetch(
		input: RequestInfo | URL,

		init?: RequestInit,
	): Promise<Response> {
		try {
			// Only intercept URLs with custom protocols
			const url =
				typeof input === "string"
					? input
					: input instanceof URL
						? input.toString()

						: input.url;

			if (needsInterception(url)) {
				const request = parseProtocolURL(url);

				const handler = findHandler(request);

				if (handler) {
					const result = await handler.handle({
						...request,
						headers: new Headers(init?.headers),
					});

					if (result.error) {
						throw result.error;
					}

					// Build the Response from the handler result
					return new Response(
						result.content as unknown as BodyInit | null,

						{
							headers: {
								"Content-Type":
									result.metadata?.mime ??
									"application/octet-stream",
								"Cache-Control": "public, max-age=3600",
								...(result.metadata?.lastModified && {
									"Last-Modified":
										result.metadata.lastModified ?? "",
								}),
							},
							status: 200,
						},
					);
				}
			}

			// Fall back to original fetch for non-protocol URLs
			return originalFetch(input, init);
		} catch (error) {
			// Any failure in the intercepted path falls back to native fetch.
			return originalFetch(input, init);
		}
	};
}

/**
 * Check if URL needs protocol interception
 */
function needsInterception(url: string): boolean {
	return INTERCEPTED_PROTOCOLS.has(url.split(":")[0] ?? "");
}

// ============================================================================
// Installation
// ============================================================================

/**
 * Initialize the File Protocol Shim
 */
export function installFileProtocolShim(): void {
	if (!Claim("__FILE_PROTOCOL_SHIM_INSTALLED__")) {
		return;
	}

	// Install fetch interception
	installFetchInterception();
}

// ============================================================================
// Exports
// ============================================================================

/**
 * Handlers, URL parser, MIME inference and installer, exposed for tests and debugging.
 */
export const FileProtocolShim = {
	handlers: PROTOCOL_HANDLERS,

	inferMIMEType,

	install: installFileProtocolShim,

	parseProtocolURL,
};

// Auto-install on import
if (typeof window !== "undefined") {
	installFileProtocolShim();
}
