// @ts-nocheck
/**
 * # Rest/Configuration/Source/Substitute/Provider/UpdateService.ts: the Mountain-backed update service.
 *
 * @module Substitute/Provider/UpdateService
 *
 * ## Contract
 *
 * - Compiled by `Configuration/Build.rs` `Scripts()` to
 *   `OUT_DIR/Substitute/Provider/UpdateService.js`; `Substitute::Install`
 *   writes it to `vs/workbench/services/update/common/CELUpdateService.js`
 *   and, on a `LandHost` build only (`Flavor::ServiceOwner::Of_Process`: the
 *   Tauri-rendered workbench), replaces both workbench update modules
 *   (`vs/workbench/services/update/electron-browser/updateService.js` and
 *   `vs/workbench/services/update/browser/updateService.js`) with it. The Node
 *   server, the server-served `Remote` and `Headless` routes and the
 *   Browser/Node shells (`StockUpstream`) keep the upstream
 *   `BrowserUpdateService`; this provider is never placed there, and a
 *   non-`LandHost` tree that still carries its marker is refused.
 * - Exports `MountainUpdateService` (also as `UpdateService` and
 *   `BrowserUpdateService`) and registers it for `IUpdateService`.
 * - Wires `checkForUpdates` to `update:checkForUpdates`, `downloadUpdate` to
 *   `update:downloadUpdate`, `applyUpdate` to `update:applyUpdate`,
 *   `quitAndInstall` to `update:quitAndInstall`, `isLatestVersion` to
 *   `update:isLatestVersion`, `_applySpecificUpdate` to
 *   `update:_applySpecificUpdate`, `setInternalOrg` to `update:setInternalOrg`
 *   and `setEarlyStagingDefault` to `update:setEarlyStagingDefault` through
 *   `MountainIPCInvoke`.
 * - `MUST` translate Mountain's state payloads into the workbench `State`
 *   values and emit `onStateChange` itself: Mountain's update handlers answer
 *   the state but push no `onStateChange` event, so a channel client alone
 *   leaves the update UI idle (mechanism: `checkForUpdates`/`downloadUpdate`
 *   state mapping).
 * - `MUST NOT` report "never update": when telemetry is disabled or the host
 *   invoke is absent the service reports the error in `State.Idle` rather than
 *   claiming the running version is the latest (mechanism: `catch` branches).
 * - An automatic check is skipped only when the `update.mode` setting is
 *   `none` or `manual`; an explicit check always asks Mountain (mechanism:
 *   the `explicit` branch in `checkForUpdates`).
 * - `applyUpdate` moves to `State.Ready` only when Mountain answers
 *   `{ applied: true }`; a missing confirmation or an `error` field is reported
 *   in `State.Idle` (mechanism: the result check inside `try`).
 * - `quitAndInstall` moves to `State.Restarting` only when Mountain answers
 *   `{ applied: true, quitting: true }`; a refusal leaves the service in
 *   `State.Idle` with the error (mechanism: the result check inside `try`).
 * - `_applySpecificUpdate` asks Mountain to stage, verify and open the chosen
 *   package and requires `{ applied: true }`; a refusal is surfaced in
 *   `State.Idle` and rethrown instead of being swallowed (mechanism: the
 *   `throw` in the catch branch).
 * - Update state machine: `Idle -> CheckingForUpdates -> AvailableForDownload
 *   -> Downloading -> Downloaded -> Updating -> Ready -> Restarting`; any
 *   failed Mountain result returns to `Idle` with the error (mechanism: the
 *   state assignments in each method).
 * - `_getInitialState` is wired to Mountain's `update:_getInitialState`: when
 *   the update cache already holds an installer newer than the running build,
 *   the constructor adopts `State.Downloaded` while the service is still
 *   `Idle`, so a previously downloaded update surfaces without a new check.
 * - Carries the `LAND_SUBSTITUTE_UPDATE` legal-comment marker for idempotent
 *   placement.
 *
 * ## Limits
 *
 * - Not a subclass of the upstream update modules: the upstream browser
 *   `BrowserUpdateService` constructor requires `(environmentService,
 *   hostService)`, immediately calls `checkForUpdates(false)` against an
 *   `environmentService.options.updateProvider`, and implements only the
 *   `CheckingForUpdates`/`Ready`/`Idle` states, while the upstream
 *   electron-browser module is only a `registerMainProcessRemoteService`
 *   registration surface. Mountain replaces the whole update backend and
 *   pushes no `onStateChange` events, so this provider implements
 *   `IUpdateService` directly over Mountain's `update:*` RPCs using upstream
 *   `State`/`UpdateType` factories, `Disposable` and `Emitter`. Subclassing
 *   upstream would discard the required Mountain state machine and event
 *   emission, so it is intentionally not done.
 * - Mountain's `update:applyUpdate` / `update:quitAndInstall` select the
 *   highest-version cached installer, verify cache containment, a non-empty
 *   file and an optional `.sha256` sidecar, and open the installer detached;
 *   `quitAndInstall` also requests `AppHandle::exit(0)`. The service marks the
 *   update `Ready`/`Restarting` after that hand-off, not after the installer
 *   finishes.
 * - The service starts in `State.Idle(UpdateType.Archive)` and asks Mountain
 *   for the cached-installer state asynchronously; when the host invoke is not
 *   installed yet it retries for about 2 s, then stays `Idle` until a check.
 *   A state that moved off `Idle` before the reply arrived is never overwritten.
 * - `_applySpecificUpdate` opens a specific package without a version
 *   comparison (a same-version reinstall is allowed) and does not quit the
 *   app; the release feed carries no manifest checksum or signature, so
 *   cryptographic verification depends on an optional `.sha256` sidecar.
 * - `setInternalOrg` and `setEarlyStagingDefault` still reach Mountain's
 *   documented no-op acks.
 * - Installed only on the Land host; the provider calls Mountain's `update:*`
 *   handlers through the route bridge (`__LAND_HOST__`). The Node server serves
 *   the stock workbench and stock extension host, so its browser workbench
 *   keeps the upstream `BrowserUpdateService` registration and update checks
 *   follow the stock workbench path.
 */

/*! LAND_SUBSTITUTE_UPDATE */
import { Emitter } from "../../../../base/common/event.js";

import { Disposable } from "../../../../base/common/lifecycle.js";

import { IConfigurationService } from "../../../../platform/configuration/common/configuration.js";

import {
	InstantiationType,
	registerSingleton,
} from "../../../../platform/instantiation/common/extensions.js";

import {
	IUpdateService,
	State,
	UpdateType,
} from "../../../../platform/update/common/update.js";

function _decorate(decorators, target, key, desc) {
	const Count = arguments.length;

	let Result =
		Count < 3
			? target
			: desc === null
				? (desc = Object.getOwnPropertyDescriptor(target, key))
				: desc;

	if (typeof Reflect === "object" && typeof Reflect.decorate === "function") {
		Result = Reflect.decorate(decorators, target, key, desc);
	} else {
		let Applied;

		for (let Index = decorators.length - 1; Index >= 0; Index--) {
			const Each = decorators[Index];

			if (Each) {
				Applied =
					(Count < 3
						? Each(Result)
						: Count > 3
							? Each(target, key, Result)
							: Each(target, key)) || Result;
			}
		}

		Result = Applied;
	}

	if (Count > 3 && Result) {
		Object.defineProperty(target, key, Result);
	}

	return Result;
}

/** The host invoke function installed by the route's bridge, or `undefined` before install. */
const FindInvoke = () => {
	const Land = globalThis;

	const Host = Land.__LAND_HOST__;

	if (Host && typeof Host.Invoke === "function") {
		return Host.Invoke;
	}

	return typeof Land.__LAND_HOST_INVOKE__ === "function"
		? Land.__LAND_HOST_INVOKE__
		: undefined;
};

/** Invoke one Mountain update method; a missing host is an explicit error. */
const MountainInvoke = async (Method, Params) => {
	const Invoke = FindInvoke();

	if (!Invoke) {
		throw new Error(`Mountain IPC unavailable for ${Method}`);
	}

	return await Invoke("MountainIPCInvoke", {
		method: Method,
		params: Params,
	});
};

/** One Mountain update payload mapped to the workbench `IUpdate` shape. */
const ToUpdate = (Value) => {
	if (!Value || typeof Value !== "object") {
		return undefined;
	}

	const Timestamp =
		typeof Value.timestamp === "number"
			? Value.timestamp
			: Date.parse(Value.timestamp || "") || undefined;

	return {
		path: typeof Value.path === "string" ? Value.path : undefined,

		productVersion:
			typeof Value.productVersion === "string"
				? Value.productVersion
				: undefined,

		timestamp: Timestamp,

		url: typeof Value.url === "string" ? Value.url : undefined,

		version: typeof Value.version === "string" ? Value.version : "",
	};
};

/** The error text of a caught value. */
const ErrorText = (Error) => String(Error?.message ?? Error);

let MountainUpdateService = class MountainUpdateService extends Disposable {
	constructor(configurationService) {
		super();

		this.configurationService = configurationService;

		this._onStateChange = this._register(new Emitter());

		this.onStateChange = this._onStateChange.event;

		this._state = State.Idle(UpdateType.Archive);

		void this.RestoreInitialState();
	}

	get state() {
		return this._state;
	}

	set state(StateValue) {
		this._state = StateValue;

		this._onStateChange.fire(StateValue);
	}

	/**
	 * Ask Mountain for the cached-installer state (`update:_getInitialState`)
	 * and adopt a `Downloaded` state only while nothing else has moved the
	 * service off its starting `Idle`. Retries while the host invoke is not
	 * installed yet, then leaves the service `Idle`.
	 */
	async RestoreInitialState(Attempt = 0) {
		if (this._state?.type !== "idle") return;

		if (typeof FindInvoke() !== "function") {
			if (Attempt < 20) {
				setTimeout(
					() => void this.RestoreInitialState(Attempt + 1),

					100,
				);
			}

			return;
		}

		try {
			const Initial = await this._getInitialState();

			if (this._state?.type === "idle" && Initial?.type !== "idle") {
				this.state = Initial;
			}
		} catch {
			// The service stays in its starting Idle state.
		}
	}

	async _getInitialState() {
		try {
			const Result = await MountainInvoke(
				"update:_getInitialState",

				[],
			);

			if (Result && Result.type === "downloaded" && Result.update) {
				return State.Downloaded(
					ToUpdate(Result.update),

					!!Result.explicit,

					!!Result.overwrite,
				);
			}

			if (Result && Result.type === "idle") {
				return State.Idle(
					typeof Result.updateType === "number"
						? Result.updateType
						: UpdateType.Archive,

					Result.error ? String(Result.error) : undefined,

					Result.notAvailable === true ? true : undefined,
				);
			}
		} catch {
			// No cached installer could be read; stay Idle.
		}

		return State.Idle(UpdateType.Archive);
	}

	async checkForUpdates(explicit) {
		const Mode = this.configurationService?.getValue("update.mode");

		if (!explicit && (Mode === "none" || Mode === "manual")) {
			this.state = State.Idle(UpdateType.Archive, undefined, true);

			return;
		}

		this.state = State.CheckingForUpdates(!!explicit);

		try {
			const Result = await MountainInvoke(
				"update:checkForUpdates",

				[],
			);

			if (Result && Result.canInstall && Result.update) {
				this.state = State.AvailableForDownload(
					ToUpdate(Result.update),

					true,
				);
			} else if (Result && Result.error) {
				this.state = State.Idle(
					UpdateType.Archive,

					String(Result.error),
				);
			} else {
				this.state = State.Idle(
					UpdateType.Archive,

					undefined,

					true,
				);
			}
		} catch (Error) {
			this.state = State.Idle(
				UpdateType.Archive,

				ErrorText(Error),
			);
		}
	}

	async downloadUpdate(explicit) {
		const Current = this._state?.update;

		if (Current) {
			this.state = State.Downloading(
				Current,

				!!explicit,

				false,

				0,

				0,

				Date.now(),
			);
		}

		try {
			const Result = await MountainInvoke(
				"update:downloadUpdate",

				[],
			);

			if (Result && Result.type === "downloaded" && Result.update) {
				this.state = State.Downloaded(
					ToUpdate(Result.update),

					!!Result.explicit,

					!!Result.overwrite,
				);
			} else if (Result && Result.error) {
				this.state = State.Idle(
					UpdateType.Archive,

					String(Result.error),
				);
			} else {
				this.state = State.Idle(
					UpdateType.Archive,

					undefined,

					true,
				);
			}
		} catch (Error) {
			this.state = State.Idle(
				UpdateType.Archive,

				ErrorText(Error),
			);
		}
	}

	async applyUpdate() {
		const Current = this._state?.update;

		if (Current) {
			this.state = State.Updating(Current, true, 0, 1);
		}

		try {
			const Result = await MountainInvoke("update:applyUpdate", []);

			if (!Result || Result.applied !== true) {
				throw new Error(
					Result?.error
						? String(Result.error)
						: "Mountain did not confirm the update was applied",
				);
			}

			if (Current) {
				this.state = State.Ready(Current, true, false);
			}
		} catch (Error) {
			this.state = State.Idle(
				UpdateType.Archive,

				ErrorText(Error),
			);
		}
	}

	async quitAndInstall(options) {
		const Current = this._state?.update;

		try {
			const Result = await MountainInvoke("update:quitAndInstall", []);

			if (
				!Result ||
				Result.applied !== true ||
				Result.quitting !== true
			) {
				throw new Error(
					Result?.error
						? String(Result.error)
						: "Mountain did not accept quit-and-install",
				);
			}

			if (Current) {
				this.state = State.Restarting(Current);
			}
		} catch (Error) {
			this.state = State.Idle(
				UpdateType.Archive,

				ErrorText(Error),
			);
		}
	}

	async isLatestVersion() {
		try {
			return !!(await MountainInvoke(
				"update:isLatestVersion",

				[],
			));
		} catch {
			return undefined;
		}
	}

	async _applySpecificUpdate(packagePath) {
		try {
			const Result = await MountainInvoke("update:_applySpecificUpdate", [
				packagePath,
			]);

			if (!Result || Result.applied !== true) {
				throw new Error(
					Result?.error
						? String(Result.error)
						: "Mountain did not apply the specific update",
				);
			}
		} catch (Error) {
			this.state = State.Idle(UpdateType.Archive, ErrorText(Error));

			throw Error;
		}
	}

	async setInternalOrg(internalOrg) {
		try {
			await MountainInvoke("update:setInternalOrg", [internalOrg]);
		} catch {
			// Best effort: the channel is a stub ack in Mountain.
		}
	}

	async setEarlyStagingDefault(enabled) {
		try {
			await MountainInvoke("update:setEarlyStagingDefault", [enabled]);
		} catch {
			// Best effort: the channel is a stub ack in Mountain.
		}
	}
};

MountainUpdateService = _decorate(
	[
		((paramIndex, decorator) => {
			return function (target, key) {
				decorator(target, key, paramIndex);
			};
		})(0, IConfigurationService),
	],

	MountainUpdateService,
);

registerSingleton(
	IUpdateService,

	MountainUpdateService,

	InstantiationType.Eager,
);

export {
	MountainUpdateService,
	MountainUpdateService as UpdateService,
	MountainUpdateService as BrowserUpdateService,
};
