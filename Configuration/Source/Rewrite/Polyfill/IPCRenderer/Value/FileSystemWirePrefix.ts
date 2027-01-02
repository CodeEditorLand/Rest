/**
 * # Rest/Configuration/Source/Rewrite/Polyfill/IPCRenderer/Value/FileSystemWirePrefix.ts: filesystem wire prefix (`file:`), derived from Wind's generated route.
 *
 * @module Rewrite/Polyfill/IPCRenderer/Value/FileSystemWirePrefix
 */

import {
	LocalFileSystemChannel,
	LocalFileSystemRoute,
} from "@codeeditorland/wind/Target/Service/Generated/IPCStat.js";

/** Filesystem wire prefix (`file:`), derived from Wind's generated route. */
const FileSystemWirePrefix = `${LocalFileSystemRoute[LocalFileSystemChannel]}:`;

export default FileSystemWirePrefix;
