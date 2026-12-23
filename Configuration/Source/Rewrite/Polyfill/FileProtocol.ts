/**
 * # Rest/Configuration/Source/Rewrite/Polyfill/FileProtocol.ts: polyfill for VS Code's `vscode-file://` and related protocols.
 *
 * @module FileProtocolShim
 *
 * ## Contract
 *
 * - `installFileProtocolShim()`: claims `__FILE_PROTOCOL_SHIM_INSTALLED__` and replaces `window.fetch` with an interceptor that routes matching URLs to a protocol handler; a second call is a no-op. This module is the sole owner of `vscode-file://` fetch interception (Wind's `Shim/NetworkProxy.ts` is a no-op).
 * - `vscode-file://`: `GET` reads through `file:read` with the decoded path as the first positional argument and returns the bytes as a `Uint8Array`; `PUT`/`POST` writes the request body through `file:write` as `{ buffer: <base64> }` and any other method fails with the error in the response.
 * - `vscode-userdata://`: reads `nativeHost:getEnvironmentPaths` (`userDataDir`, falling back to the direct `MountainGetWorkbenchConfiguration` command), then `file:read` with `<userData>/<path>`; `PUT`/`POST` writes through `file:write` with `<userData>/<path>`; a read failure returns empty content with no error, a write failure returns an error.
 * - `vscode-resource://`: a `file`/empty authority reads the decoded path through `file:read`; any other authority is resolved through `extensions:get` to the extension's `ExtensionLocation`, then `file:read` of `<location>/<path>`. An unknown extension or a missing location is an error.
 * - `vscode-remote://`: a local authority (`file`, `localhost`, empty) reads the decoded path through `file:read`; any other authority fails honestly because Mountain has no remote file provider.
 * - `file://`: a `FileHandler` (`file:read`) is registered, but `needsInterception` excludes `file`, so fetch interception never routes it.
 * - MUST return binary content as a `Uint8Array`; a response body is never a raw object.
 *
 * ## Limits
 *
 * - Request bodies are converted from `string`, `Uint8Array`, `ArrayBuffer`, any `ArrayBufferView` or `Blob`; `URLSearchParams` is encoded as text and other `BodyInit` shapes are refused. Writes travel as base64 JSON, so binary payloads are base64-encoded on both paths.
 * - `vscode-resource://` resolves an extension only by its `<publisher>.<name>` identifier in the URL authority; a resource URI whose authority is an encoded extension path is not resolved.
 * - `vscode-remote://` serves only local authorities; no remote extension host exists to read a remote path.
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

	/** URL authority (host) without its port; empty for `vscode-userdata:///...`. */
	authority: string;

	/** Path component with the leading slash removed. */
	path: string;

	/** Query parameters as string values. */
	query?: Record<string, string>;

	/** Request headers, when the interceptor passed them. */
	headers?: Headers;

	/** HTTP method from the intercepted fetch init, when present. */
	method?: string;

	/** Request body from the intercepted fetch init, when present. */
	body?: BodyInit | null;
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
// Path Helpers
// ============================================================================

/** Decode one URI path component, leaving a malformed escape unchanged. */
function DecodePath(Path: string): string {

	try {
		return decodeURIComponent(Path);
	} catch {
		return Path;
	}
}

/** Base64-encode bytes for `file:write`'s `{ buffer }` argument. */
function EncodeBase64(Bytes: Uint8Array): string {

	let Binary = "";

	for (let Index = 0; Index < Bytes.length; Index++) {
		Binary += String.fromCharCode(Bytes[Index]);
	}

	return btoa(Binary);
}

/** Convert an intercepted fetch body into bytes for `file:write`. */
async function BodyBytes(Body: BodyInit | null | undefined): Promise<Uint8Array> {

	if (Body === null || Body === undefined) return new Uint8Array(0);

	if (typeof Body === "string") return new TextEncoder().encode(Body);

	if (Body instanceof Uint8Array) return Body;

	if (Body instanceof ArrayBuffer) return new Uint8Array(Body);

	if (ArrayBuffer.isView(Body)) {
		return new Uint8Array(Body.buffer, Body.byteOffset, Body.byteLength);
	}

	if (typeof Blob !== "undefined" && Body instanceof Blob) {
		return new Uint8Array(await Body.arrayBuffer());
	}

	if (
		typeof URLSearchParams !== "undefined" &&
		Body instanceof URLSearchParams
	) {
		return new TextEncoder().encode(Body.toString());
	}

	throw new Error("unsupported request body shape for protocol write");
}

/**
 * Turn a decoded URL path into the path `file:read` expects: a Windows drive
 * path loses its URL leading slash (`/C:/...` becomes `C:/...`), while a POSIX
 * absolute path keeps it.
 */
function NormalizeLocalPath(Path: string): string {

	const WithoutLeading = Path.replace(/^\/+/, "");

	if (/^[A-Za-z]:[\\/]/.test(WithoutLeading)) {
		return WithoutLeading;
	}

	return Path;
}

/**
 * A resource/remote path as a filesystem path: an absolute path is kept, and a
 * path that lost its POSIX root at the authority split gets the leading slash
 * back (`vscode-resource://file/Users/a` arrives as `Users/a`).
 */
function LocalResourcePath(Path: string): string {

	const Normalized = NormalizeLocalPath(Path);

	if (
		Normalized.startsWith("/") ||
		Normalized.startsWith("\\\\") ||
		/^[A-Za-z]:[\\/]/.test(Normalized)
	) {
		return Normalized;
	}

	return `/${Normalized}`;
}

/** POSIX roots a `vscode-file://vscode-app/` path can carry without its leading slash. */
const PosixRoots: readonly string[] = [
	"Volumes/",

	"Users/",

	"Library/",

	"System/",

	"Applications/",

	"private/",

	"tmp/",

	"var/",

	"etc/",

	"opt/",

	"home/",

	"usr/",

	"srv/",

	"mnt/",

	"root/",
];

/**
 * A `vscode-file://` path as `file:read` expects: restore the leading slash
 * for the POSIX roots Mountain's own scheme handler recognizes, strip the URL
 * slash from a Windows drive path, and leave relative tree paths alone.
 */
function FileReadPath(Path: string): string {

	const Decoded = DecodePath(Path);

	if (PosixRoots.some((Root) => Decoded.startsWith(Root))) {
		return `/${Decoded}`;
	}

	return NormalizeLocalPath(Decoded);
}

/** Join a base path and a relative path with the base's separator. */
function JoinPath(Base: string, Relative: string): string {

	const CleanBase = Base.replace(/[\\/]+$/, "");

	const CleanRelative = Relative.replace(/^[\\/]+/, "");

	if (!CleanBase) return CleanRelative;

	if (!CleanRelative) return CleanBase;

	const Separator =
		CleanBase.includes("\\") && !CleanBase.includes("/") ? "\\" : "/";

	return `${CleanBase}${Separator}${CleanRelative}`;
}

/**
 * The filesystem path of an `ExtensionLocation` value as Mountain serialises
 * it: a canonical `file://` URL string, a legacy `{ fsPath | external | href |
 * path }` object, or a bare path.
 */
function ExtensionLocationPath(Extension: unknown): string | null {

	if (!Extension || typeof Extension !== "object") return null;

	const Record = Extension as Record<string, unknown>;

	const Raw = Record["ExtensionLocation"] ?? Record["extensionLocation"];

	if (typeof Raw === "string") {
		if (Raw.startsWith("file://")) {
			try {
				const Parsed = new URL(Raw);

				const Path = NormalizeLocalPath(DecodePath(Parsed.pathname));

				if (Parsed.hostname && Parsed.hostname !== "localhost") {
					return `//${Parsed.hostname}${Path.startsWith("/") ? Path : `/${Path}`}`;
				}

				return Path;
			} catch {
				return Raw;
			}
		}

		return Raw;
	}

	if (Raw && typeof Raw === "object") {
		const Each = Raw as Record<string, unknown>;

		for (const Key of ["fsPath", "external", "href", "path"]) {
			const Value = Each[Key];

			if (typeof Value !== "string" || !Value) continue;

			if (Key === "href" || Value.startsWith("file://")) {
				try {
					return NormalizeLocalPath(
						DecodePath(new URL(Value).pathname),
					);
				} catch {
					return Value;
				}
			}

			return NormalizeLocalPath(Value);
		}
	}

	return null;
}

// ============================================================================
// Protocol Handlers
// ============================================================================

/**
 * Handler for `vscode-file://`: `GET` reads through `file:read`; `PUT`/`POST`
 * writes through `file:write`.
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
			const decodedPath = FileReadPath(req.path);

			// Determine if this is a read or write request
			const method = (
				req.method ||
				(req.headers?.get("X-Http-Method") as string) ||
				"GET"
			).toUpperCase();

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
				// Writes go through Mountain's `file:write` with the same
				// positional path and `{ buffer: <base64> }` content shape the
				// native handler decodes.
				const Bytes = await BodyBytes(req.body);

				await invokeTauri(Channel.FileWrite, [
					decodedPath,

					{ buffer: EncodeBase64(Bytes) },
				]);

				return {
					content: null,

					metadata: {
						lastModified: new Date().toISOString(),

						mime: inferMIMEType(decodedPath),
					},
				};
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
		let Writing = false;

		try {
			// Mountain's real user-data path source: `nativeHost:getEnvironmentPaths`
			// returns `userDataDir` (the app-data dir VS Code calls userData).
			// The direct workbench-configuration command carries the same value
			// and is the fallback when the native-host route is unavailable.
			let userDataPath = "";

			try {
				const Paths = await invokeTauri<{ userDataDir?: unknown }>(
					"nativeHost:getEnvironmentPaths",

					[],
				);

				if (typeof Paths?.userDataDir === "string") {
					userDataPath = Paths.userDataDir;
				}
			} catch {
				// Fall through to the workbench configuration.
			}

			if (!userDataPath) {
				const Configuration = await invokeTauri<{
					userDataDir?: unknown;
				}>("MountainGetWorkbenchConfiguration", {});

				if (typeof Configuration?.userDataDir === "string") {
					userDataPath = Configuration.userDataDir;
				}
			}

			if (!userDataPath) {
				throw new Error(
					"vscode-userdata: no user data directory reported by the host",
				);
			}

			const relativePath = DecodePath(req.path).replace(/^[\\/]+/, "");

			const fullPath = JoinPath(userDataPath, relativePath);

			const method = (
				req.method ||
				(req.headers?.get("X-Http-Method") as string) ||
				"GET"
			).toUpperCase();

			if (method === "PUT" || method === "POST") {
				Writing = true;

				const Bytes = await BodyBytes(req.body);

				await invokeTauri(Channel.FileWrite, [
					fullPath,

					{ buffer: EncodeBase64(Bytes) },
				]);

				return {
					content: null,

					metadata: {
						lastModified: new Date().toISOString(),

						mime: inferMIMEType(req.path),
					},
				};
			}

			if (method !== "GET") {
				throw new Error(`Unsupported method: ${method}`);
			}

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
			>(Channel.FileRead, [fullPath]);

			return {
				content: UnwrapReadResult(Raw),

				metadata: {
					lastModified: new Date().toISOString(),

					mime: inferMIMEType(req.path),
				},
			};
		} catch (error: unknown) {
			if (
				Writing ||
				["PUT", "POST"].includes(
					(req.method || "").toUpperCase(),
				)
			) {
				return {
					content: null,

					error:
						error instanceof Error
							? error
							: new Error(String(error)),
				};
			}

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
 * Routes to extension resources via Mountain's extension registry and file reader
 */
const VSCodeResourceHandler: ProtocolHandler = {

	protocol: "vscode-resource",

	intercept: true,

	matches(req: FileSystemRequest): boolean {
		return req.protocol === this.protocol;
	},

	async handle(req: FileSystemRequest): Promise<FileSystemResponse> {
		try {
			const authority = req.authority;

			const resourcePath = DecodePath(req.path);

			// `vscode-resource://file/<path>` (the legacy stock shape) names a
			// local filesystem path directly; an extension-id authority names
			// an extension whose install location comes from Mountain's
			// `extensions:get` handler.
			const localAuthority =
				authority === "" ||
				authority === "file" ||
				authority === "vscode-file" ||
				authority === "vscode-app";

			let absolutePath: string;

			if (localAuthority) {
				absolutePath = LocalResourcePath(resourcePath);
			} else {
				if (authority === "vscode-remote" || authority.includes("+")) {
					throw new Error(
						`vscode-resource: no remote resource provider for authority '${authority}'`,
					);
				}

				const Extension = await invokeTauri<Record<
					string,

					unknown
				> | null>("extensions:get", [authority]);

				const ExtensionPath = ExtensionLocationPath(Extension);

				if (!ExtensionPath) {
					throw new Error(
						`vscode-resource: extension '${authority}' has no location`,
					);
				}

				absolutePath = JoinPath(ExtensionPath, resourcePath);
			}

			const Raw = await invokeTauri<
				| { buffer?: number[] | string | Uint8Array }

				| number[]
				| string
				| null
				| undefined
			>(Channel.FileRead, [absolutePath]);

			return {
				content: UnwrapReadResult(Raw),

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
 * Serves local authorities from disk and refuses remote ones
 */
const VSCodeRemoteHandler: ProtocolHandler = {

	protocol: "vscode-remote",

	intercept: true,

	matches(req: FileSystemRequest): boolean {
		return req.protocol === this.protocol;
	},

	async handle(req: FileSystemRequest): Promise<FileSystemResponse> {
		try {
			const host = req.authority;

			const remotePath = DecodePath(req.path);

			// No remote extension host exists in Land: only local authorities
			// (`vscode-remote://file/...`, `localhost`, or an empty authority)
			// can be served from disk. Any real remote authority fails honestly
			// instead of fabricating an empty file.
			const localAuthority =
				host === "" || host === "file" || host === "localhost";

			if (!localAuthority) {
				throw new Error(
					`vscode-remote: no remote file provider for authority '${host}'`,
				);
			}

			const Raw = await invokeTauri<
				| { buffer?: number[] | string | Uint8Array }

				| number[]
				| string
				| null
				| undefined
			>(Channel.FileRead, [LocalResourcePath(remotePath)]);

			return {
				content: UnwrapReadResult(Raw),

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
			const decodedPath = FileReadPath(req.path);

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

		// Authority (host) carries the extension id for `vscode-resource://`
		// and the remote authority for `vscode-remote://`.
		const authority = parsed.hostname;

		// Get path, removing leading slash if present
		const path = parsed.pathname.replace(/^\//, "");

		// Parse query string
		const query: Record<string, string> = {};

		parsed.searchParams.forEach((value, key) => {
			query[key] = value;
		});

		return {
			authority,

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

		eot: "application/vnd.ms-fontobject",

		gif: "image/gif",

		htm: "text/html",

		html: "text/html",

		ico: "image/x-icon",

		jpeg: "image/jpeg",

		jpg: "image/jpeg",

		js: "application/javascript",

		json: "application/json",

		map: "application/json",

		md: "text/markdown",

		mjs: "application/javascript",

		otf: "font/otf",

		png: "image/png",

		svg: "image/svg+xml",

		ts: "application/typescript",

		ttf: "font/ttf",

		txt: "text/plain",

		wasm: "application/wasm",

		webmanifest: "application/manifest+json",

		webp: "image/webp",

		woff: "font/woff",

		woff2: "font/woff2",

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
						body:
							init?.body ??
							(typeof Request !== "undefined" &&
							input instanceof Request
								? await input
										.clone()
										.arrayBuffer()
										.catch(() => null)
								: null),
						headers: new Headers(init?.headers),
						method:
							init?.method ??
							(typeof Request !== "undefined" &&
							input instanceof Request
								? input.method
								: undefined),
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
