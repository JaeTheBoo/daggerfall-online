// @ts-check
// The options every restart of the app hands Electron's app.relaunch: one rule for the loader and the shell.
//
// On Linux the app runs from its AppImage, which mounts itself in a temporary folder, or unpacks itself into one when
// started with --appimage-extract-and-run, and takes that folder away when the app quits. A plain relaunch starts the
// binary inside that folder, which crashes as its files go. The restart starts the AppImage file, which makes a new one.
'use strict';

const path = require('node:path');

/** The AppImage switch that unpacks it instead of mounting it, for a PC without FUSE. It must come first. */
const EXTRACT_AND_RUN_SWITCH = '--appimage-extract-and-run';
/** The start of the name of the folder an AppImage unpacks itself into. */
const EXTRACTED_FOLDER_PREFIX = 'appimage_extracted_';

/**
 * The options for app.relaunch that start this copy again with `args`: the AppImage file it runs from when there is
 * one (APPIMAGE), unpacked again when this run was unpacked; else the running executable.
 * @param {string[]} args  the arguments, the executable left out
 * @param {{ env?: Record<string, string | undefined>, execPath?: string }} [running]  this process's environment and
 *   executable
 * @returns {{ args: string[], execPath?: string }}
 */
function relaunchOptions(args, { env = process.env, execPath = process.execPath } = {}) {
  const appImage = env.APPIMAGE;
  if (!appImage) return { args };
  const isUnpacked = path.posix.basename(path.posix.dirname(execPath)).startsWith(EXTRACTED_FOLDER_PREFIX);
  return { execPath: appImage, args: isUnpacked ? [EXTRACT_AND_RUN_SWITCH, ...args] : args };
}

module.exports = { EXTRACT_AND_RUN_SWITCH, relaunchOptions };
