// @ts-nocheck
/**
 * # Rest/Configuration/Source/Rewrite/Programs/Payload/WebViewPolyfills.ts: installs WKWebView polyfills.
 *
 * @module Payload/WebViewPolyfills
 *
 * ## Contract
 *
 * - Prepended to both workbench entry modules (`vs/code/browser/workbench/workbench.js`
 *   and `vs/code/electron-browser/workbench/workbench.js`) by `Rewrite::Payloads`
 *   with marker `__LAND_WEBVIEW_POLYFILLS__`.
 * - Installs WKWebView polyfills (`requestIdleCallback`, `cancelIdleCallback`, `queryLocalFonts`, `__name`) and wraps `Blob` to rewrite `vscode-file://vscode-app/` URLs to the page origin and prepend a `__name` shim in JS blobs.
 * - Idempotent at runtime through its own window flag; the build-time marker
 *   guards a second injection.
 *
 * ## Limits
 *
 * - Fragment, not a module: runs at module evaluation before the workbench
 *   boot and depends on the DOM globals it names and on `// @ts-nocheck`.
 * - Swallows its own failures; nothing is logged when the host globals are absent.
 */

(() => {
	function WebViewPolyfills(): void {
		if (typeof window === "undefined") return;

		const Land = window as unknown as Record<string, unknown>;

		if (Land["__LAND_WEBVIEW_POLYFILLS__"]) return;

		Land["__LAND_WEBVIEW_POLYFILLS__"] = true;

		if (typeof window.requestIdleCallback !== "function") {
			window.requestIdleCallback = (
				Callback: (Deadline: {
					didTimeout: boolean;

					timeRemaining: () => number;
				}) => void,

				Options?: { timeout?: number },
			): number => {
				const Timeout = (Options && Options.timeout) || 1;

				const Start = Date.now();

				return setTimeout(() => {
					Callback({
						didTimeout: Timeout <= 0,
						timeRemaining: () =>
							Math.max(0, Timeout - (Date.now() - Start)),
					});
				}, Timeout) as unknown as number;
			};
		}

		if (typeof window.cancelIdleCallback !== "function") {
			window.cancelIdleCallback = (Id: number): void => {
				clearTimeout(Id);
			};
		}

		if (typeof window.queryLocalFonts !== "function") {
			window.queryLocalFonts = (): Promise<unknown[]> => Promise.resolve([]);
		}

		if (typeof Land["__name"] !== "function") {
			Land["__name"] = (Target: object, Value: string): object => {
				Object.defineProperty(Target, "name", {
					configurable: true,
					value: Value,
				});

				return Target;
			};
		}

		const OriginalBlob = globalThis.Blob;

		const NameShim =
			"var __defProp=Object.defineProperty;var __name=(t,v)=>__defProp(t,'name',{value:v,configurable:true});\n";

		const Origin = window.location.origin;

		const PatchedBlob = function PatchedBlob(
			Parts: BlobPart[],

			Options?: BlobPropertyBag,
		): Blob {
			let RewrittenParts: BlobPart[] = Parts;

			if (
				Options &&
				Options.type === "application/javascript" &&
				Parts &&
				Parts.length &&
				typeof Parts[0] === "string"
			) {
				RewrittenParts = Parts.map((Part) => {
					if (typeof Part !== "string") return Part;

					return Part.replace(
						/vscode-file:\/\/vscode-app\/Static\/Application\/out\//g,

						Origin + "/Static/Application/",
					).replace(/vscode-file:\/\/vscode-app\//g, Origin + "/");
				});

				RewrittenParts = [NameShim, ...RewrittenParts];
			}

			return new OriginalBlob(RewrittenParts, Options);
		} as unknown as typeof Blob;

		(PatchedBlob as unknown as { prototype: unknown }).prototype =
			OriginalBlob.prototype;

		globalThis.Blob = PatchedBlob;
	}

	WebViewPolyfills();
})();
