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
 *   and replaces both workbench update modules
 *   (`vs/workbench/services/update/electron-browser/updateService.js` and
 *   `vs/workbench/services/update/browser/updateService.js`) with it.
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
 * - Carries the `LAND_SUBSTITUTE_UPDATE` legal-comment marker for idempotent
 *   placement.
 *
 * ## Limits
 *
 * - Mountain's `update:applyUpdate` / `update:quitAndInstall` open the cached
 *   installer detached; they do not install or quit the process themselves, so
 *   the service marks the update `Ready`/`Restarting` after the hand-off.
 * - `_getInitialState` is not a channel method here: the service starts in
 *   `State.Idle(UpdateType.Archive)`.
 * - `_applySpecificUpdate` reaches Mountain's stub ack; no specific package is
 *   installed.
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

function _decorateParam(paramIndex, decorator) {

	return function (target, key) {
		decorator(target, key, paramIndex);
	};
}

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

/** The host invoke function, or `undefined` outside the Land shell. */
const FindInvoke = () => {

	const Land = globalThis;

	if (typeof Land.__LAND_HOST_INVOKE__ === "function") {
		return Land.__LAND_HOST_INVOKE__;
	}

	const Invoke =
		Land.__TAURI_INTERNALS__?.invoke ??
		Land.__TAURI__?.core?.invoke ??
		Land.__TAURI__?.invoke ??
		Land.TAURI?.invoke;

	return typeof Invoke === "function" ? Invoke : undefined;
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
	}

	get state() {
		return this._state;
	}

	set state(StateValue) {
		this._state = StateValue;

		this._onStateChange.fire(StateValue);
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
			await MountainInvoke("update:applyUpdate", []);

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
			await MountainInvoke("update:quitAndInstall", []);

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
			await MountainInvoke("update:_applySpecificUpdate", [
				packagePath,
			]);
		} catch {
			// A stub ack or an absent host leaves the state unchanged.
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
			await MountainInvoke("update:setEarlyStagingDefault", [
				enabled,
			]);
		} catch {
			// Best effort: the channel is a stub ack in Mountain.
		}
	}
};

MountainUpdateService = _decorate(
	[_decorateParam(0, IConfigurationService)],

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
