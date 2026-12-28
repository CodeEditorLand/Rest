// @ts-nocheck
/**
 * # Rest/Configuration/Source/Rewrite/Program/Payload/DisableLazyPaint.ts: replaces `requestAnimationFrame` with a coalesced `setTimeout(0)` queue and `IntersectionObserver` with a fire-on-observe stub.
 *
 * @module Payload/DisableLazyPaint
 *
 * ## Contract
 *
 * - Prepended to both workbench entry modules (`vs/code/browser/workbench/workbench.js`
 *   and `vs/code/electron-browser/workbench/workbench.js`) by `Rewrite::Payload`
 *   with marker `__LAND_DISABLE_LAZY_PAINT__`.
 * - Replaces `requestAnimationFrame` with a coalesced `setTimeout(0)` queue and `IntersectionObserver` with a fire-on-observe stub.
 * - The stylesheet that strips `content-visibility`/`contain` from workbench parts is the real `.css` asset `Rewrite/Style/DisableLazyPaint.css`, emitted into the compiled tree by `Rewrite::Shapes::Payload::Apply::Files`, bundled into `workbench.css` by `Server::Stylesheet` and linked from `vs/workbench/browser/media/land-disable-lazy-paint.css`; this program assembles no CSS at runtime.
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
	interface RAFEntry {
		ID: number;

		Callback: FrameRequestCallback;
	}

	interface FastIntersectionObserverInit {
		root?: Element | Document | null;

		rootMargin?: string;

		threshold?: number | Array<number>;
	}

	interface FastIntersectionEntry {
		target: Element;

		isIntersecting: boolean;

		intersectionRatio: number;

		time: number;

		boundingClientRect: DOMRectReadOnly;

		intersectionRect: DOMRectReadOnly;

		rootBounds: DOMRectReadOnly | null;
	}

	function DisableLazyPaint(): void {
		if (typeof window === "undefined") return;

		const Marker = "__LAND_DISABLE_LAZY_PAINT__";

		const Land = window as unknown as Record<string, unknown>;

		if (Land[Marker]) return;

		Land[Marker] = true;

		// The stylesheet is gated behind `html.land-runtime` so browser unit
		// tests (which never run this payload) keep upstream's lazy-paint
		// containment and hit-testing behaviour.
		try {
			if (typeof document !== "undefined") {
				document.documentElement.classList.add("land-runtime");
			}
		} catch {}

		const Base = (): string => {
			try {
				const Root = (globalThis as any)._VSCODE_FILE_ROOT;

				if (typeof Root === "string" && Root.length > 0) {
					return Root.endsWith("/") ? Root : Root + "/";
				}
			} catch {}

			return window.location.origin + "/Static/Application/";
		};

		const InstallStylesheet = (): void => {
			try {
				const Link = document.createElement("link");

				Link.rel = "stylesheet";

				Link.setAttribute("data-land-disable-lazy-paint", "1");

				Link.href =
					Base() +
					"vs/workbench/browser/media/land-disable-lazy-paint.css";

				(document.head ?? document.documentElement).appendChild(Link);
			} catch {}
		};

		InstallStylesheet();

		// ----- requestAnimationFrame + IntersectionObserver overrides -----
		// Why these overrides exist: WKWebView under Tauri does not always
		// fire native `rAF` callbacks on hidden / freshly-mounted webview
		// surfaces, and its `IntersectionObserver` callbacks are gated
		// behind viewport intersection that the editor element never
		// reaches until the user clicks (the editor stays unmounted until
		// interaction). Replacing both forces eager paint + render.
		//
		// We initially suspected this polyfill of starving keystroke
		// delivery via the macrotask queue (rAF→setTimeout(0)) and gated
		// it behind `__LAND_AGGRESSIVE_LAZY_PAINT__`. The actual culprit
		// turned out to be a Vim extension activating into Normal mode;
		// gating this polyfill regressed editor mount behaviour ("editor
		// doesn't load until click"). Restored unconditional.
		{
			let RAFCounter = 0;

			let RAFQueue: Array<RAFEntry> = [];

			let RAFFlushScheduled = false;

			const RAFCancelled = new Set<number>();

			window.requestAnimationFrame = (
				Callback: FrameRequestCallback,
			): number => {
				const Identifier = ++RAFCounter;

				RAFQueue.push({ Callback, ID: Identifier });

				if (!RAFFlushScheduled) {
					RAFFlushScheduled = true;

					setTimeout((): void => {
						RAFFlushScheduled = false;

						const Drain = RAFQueue;

						RAFQueue = [];

						const Timestamp = performance.now();

						for (const Entry of Drain) {
							if (RAFCancelled.has(Entry.ID)) {
								RAFCancelled.delete(Entry.ID);

								continue;
							}

							try {
								Entry.Callback(Timestamp);
							} catch (Error) {
								/* swallow - polyfill callback errors are non-fatal */
							}
						}
					}, 0);
				}

				return Identifier;
			};

			window.cancelAnimationFrame = (Identifier: number): void => {
				RAFCancelled.add(Identifier);
			};

			const OriginalIO = window.IntersectionObserver;

			class FastIntersectionObserver {
				private Callback: IntersectionObserverCallback;

				private Disconnected = false;

				private Observed = new Set<Element>();

				constructor(
					Callback: IntersectionObserverCallback,

					_Options?: FastIntersectionObserverInit,
				) {
					this.Callback = Callback;
				}

				observe(Target: Element): void {
					if (this.Disconnected) return;

					if (this.Observed.has(Target)) return;

					this.Observed.add(Target);

					const Self = this;

					queueMicrotask(() => {
						if (Self.Disconnected || !Self.Observed.has(Target))

							return;

						let Rectangle: DOMRectReadOnly;

						try {
							Rectangle = Target.getBoundingClientRect();
						} catch {
							Rectangle = {
								top: 0,
								left: 0,
								right: 0,
								bottom: 0,
								width: 0,
								height: 0,
								x: 0,
								y: 0,
								toJSON(): Record<string, unknown> {
									return {};
								},
							} as DOMRectReadOnly;
						}

						try {
							Self.Callback(
								[
									{
										boundingClientRect: Rectangle,
										intersectionRatio: 1,
										intersectionRect: Rectangle,
										isIntersecting: true,
										rootBounds: null,
										target: Target,
										time: performance.now(),
									} satisfies FastIntersectionEntry as unknown as IntersectionObserverEntry,
								],

								Self as unknown as IntersectionObserver,
							);
						} catch (Error) {
							/* swallow - polyfill callback errors are non-fatal */
						}
					});
				}

				unobserve(Target: Element): void {
					this.Observed.delete(Target);
				}

				disconnect(): void {
					this.Disconnected = true;

					this.Observed.clear();
				}

				takeRecords(): Array<IntersectionObserverEntry> {
					return [];
				}
			}

			if (OriginalIO) {
				Land["__OriginalIntersectionObserver__"] = OriginalIO;
			}

			(window as unknown as Record<string, unknown>)[
				"IntersectionObserver"
			] = FastIntersectionObserver;
		}
	}

	DisableLazyPaint();
})();
