// @ts-check
// The shell's code packs on this copy's disk (<userData>/Shell), and which one the loader may run.
//
// Each pack is the signed file as the release carries it (code-v<version>.json), checked again at every start. No
// file names the version to run: the loader takes the newest pack that verifies. state.json only holds what makes
// the loader more careful: the newest version that came up (the floor no pack may go below), the version on trial,
// and the versions that failed. A version on trial that never comes up in TRIAL_STARTS starts has failed, and the
// one before it runs again. No bridge a page can reach writes into this folder.
'use strict';

const fs = require('node:fs');
const path = require('node:path');
const { CODE_PACK_FORMAT, readCodePack, readKeyList, isNewerVersion } = require('./codePack.cjs');
const { trustedKeysOf } = require('./signingKeys.cjs');
const { writeAtomic } = require('./fileStorage.cjs');

/** The store's folder under userData. */
const CODE_STORE_FOLDER = 'Shell';
const STATE_FILE = 'state.json';
/** A signed key list that replaces the installed keys packs and releases are checked with. */
const KEY_LIST_FILE = 'keys.json';
const LOG_FILE = 'loader.log';
/** A pack's file name, and the version it holds. */
const PACK_FILE = /^code-v(\d+\.\d+\.\d+)\.json$/;
/** The starts a version on trial is given to come up: a player may close the app before its first window loads. */
const TRIAL_STARTS = 2;
/** How many failed versions are remembered: only a newer release is ever offered, so the oldest no longer matter. */
const FAILED_KEEP = 20;
/** The log is cut to its newer half past this size: a line a start, kept for a support question. */
const LOG_MAX_BYTES = 64 * 1024;

const VERSION = /^\d+\.\d+\.\d+$/;

/** @typedef {{ format: number, floor: string | null, trial: { version: string, starts: number } | null,
 *    failed: string[], keySerial: number }} CodeState */

/** @returns {CodeState} */
const freshState = () => ({ format: CODE_PACK_FORMAT, floor: null, trial: null, failed: [], keySerial: 0 });

/** @param {string} version */
const packFileName = (version) => `code-v${version}.json`;

/**
 * state.json's text held to its shape, or null when any field is not what the store writes.
 * @param {string} text
 * @returns {CodeState | null}
 */
function stateOf(text) {
  let state;
  try {
    state = JSON.parse(text);
  } catch {
    return null;
  }
  if (state?.format !== CODE_PACK_FORMAT) return null;
  if (state.floor !== null && !VERSION.test(state.floor)) return null;
  const trial = state.trial;
  if (trial !== null && (!VERSION.test(trial?.version) || !Number.isSafeInteger(trial.starts) || trial.starts < 1)) return null;
  if (!Array.isArray(state.failed) || !state.failed.every((version) => VERSION.test(version))) return null;
  if (!Number.isSafeInteger(state.keySerial) || state.keySerial < 0) return null;
  return {
    format: CODE_PACK_FORMAT,
    floor: state.floor,
    trial: trial && { version: trial.version, starts: trial.starts },
    failed: [...state.failed],
    keySerial: state.keySerial,
  };
}

/**
 * The code store over `root`.
 * @param {{ root: string, now?: () => Date }} where `root` is <userData>/Shell
 */
function openCodeStore({ root, now = () => new Date() }) {
  const file = (/** @type {string} */ name) => path.join(root, name);
  /** @type {CodeState} */
  let state = freshState();
  /** Did state.json exist and not read? The loader then runs the installed copy this once. */
  let stateUnreadable = false;

  try {
    const read = stateOf(fs.readFileSync(file(STATE_FILE), 'utf8'));
    if (read) state = read;
    else stateUnreadable = true;
  } catch (error) {
    if (/** @type {NodeJS.ErrnoException} */ (error).code !== 'ENOENT') stateUnreadable = true;
  }

  /** @param {CodeState} next */
  function save(next) {
    writeAtomic(file(STATE_FILE), `${JSON.stringify(next)}\n`);
    state = next;
  }

  /** @param {string} version */
  function removePack(version) {
    fs.rmSync(file(packFileName(version)), { force: true });
  }

  const store = {
    root,
    /** @returns {CodeState} */
    state: () => ({ ...state, trial: state.trial && { ...state.trial }, failed: [...state.failed] }),
    stateUnreadable: () => stateUnreadable,

    /** state.json written fresh, after a start that found it unreadable. The packs it guarded are deleted with it. */
    reset() {
      for (const version of store.packVersions()) removePack(version);
      save(freshState());
      stateUnreadable = false;
    },

    /** The versions of the packs on disk, newest first. @returns {string[]} */
    packVersions() {
      let names = [];
      try {
        names = fs.readdirSync(root);
      } catch {
        return [];
      }
      const versions = names.flatMap((name) => PACK_FILE.exec(name)?.slice(1, 2) ?? []);
      return versions.sort((left, right) => (isNewerVersion(left, right) ? -1 : isNewerVersion(right, left) ? 1 : 0));
    },

    /**
     * The keys packs and releases are checked with: the signed key list when there is one, else the installed keys -
     * or null when the list does not verify or is older than one this copy took. Null means doubt: run the
     * installed copy.
     * @param {ReadonlyArray<{ name: string, publicKey: string, signsKeyLists?: boolean }>} installedKeyList
     * @returns {{ keyList: ReadonlyArray<{ name: string, publicKey: string }>, serial: number } | null}
     */
    keyListFor(installedKeyList) {
      let bytes;
      try {
        bytes = fs.readFileSync(file(KEY_LIST_FILE));
      } catch {
        return state.keySerial === 0 ? { keyList: installedKeyList, serial: 0 } : null;
      }
      try {
        const list = readKeyList(bytes, { installedKeys: trustedKeysOf(installedKeyList) });
        return list.serial >= state.keySerial ? { keyList: list.keys, serial: list.serial } : null;
      } catch {
        return null;
      }
    },

    /**
     * The newest pack that may run here: newer than the installed copy, not below the floor, not failed, signed by
     * a key in `keys`, its version its file's, and built for the installed copy's fixed part. Every pack passed over
     * on the way is deleted, as none can ever run here. Answers the pack, or null, with why each was passed over.
     * @param {{ installedVersion: string, fixed: string, keys: ReturnType<typeof trustedKeysOf> }} installed
     */
    chooseCode({ installedVersion, fixed, keys }) {
      /** @type {string[]} */
      const passedOver = [];
      const passOver = (/** @type {string} */ version, /** @type {string} */ why) => {
        passedOver.push(`v${version}: ${why}`);
        removePack(version);
      };
      for (const version of store.packVersions()) {
        if (state.failed.includes(version)) passOver(version, 'it failed here');
        else if (!isNewerVersion(version, installedVersion)) passOver(version, `not newer than the installed v${installedVersion}`);
        else if (state.floor && isNewerVersion(state.floor, version)) passOver(version, `older than v${state.floor}, which ran`);
        else {
          let pack;
          try {
            pack = readCodePack(fs.readFileSync(file(packFileName(version))), { keys });
          } catch (error) {
            passOver(version, `it does not verify (${/** @type {Error} */ (error).message})`);
            continue;
          }
          if (pack.version !== version) passOver(version, `it holds v${pack.version}`);
          else if (pack.fixed !== fixed) passOver(version, 'it was built for another installed copy');
          else return { pack, passedOver };
        }
      }
      return { pack: null, passedOver };
    },

    /**
     * A version on trial whose starts ran out without the shell coming up has failed: answers it, or null.
     * @returns {string | null}
     */
    judgeTrial() {
      const trial = state.trial;
      if (!trial || trial.starts < TRIAL_STARTS) return null;
      store.fail(trial.version);
      return trial.version;
    },

    /**
     * `version` is about to run. Newer than the floor, it is on trial, and this start is counted.
     * @param {string} version
     * @returns {boolean} whether it runs on trial
     */
    startTrial(version) {
      if (state.floor === version) return false;
      const starts = state.trial?.version === version ? state.trial.starts + 1 : 1;
      save({ ...state, trial: { version, starts } });
      return true;
    },

    /**
     * The shell came up on `version`: its trial is over, it is the floor, and every older pack is deleted.
     * @param {string} version
     */
    prove(version) {
      if (state.trial?.version !== version) return;
      const floor = state.floor && isNewerVersion(state.floor, version) ? state.floor : version;
      save({ ...state, floor, trial: null });
      for (const older of store.packVersions()) if (isNewerVersion(floor, older)) removePack(older);
    },

    /**
     * `version` failed here: it never runs again, and its pack is deleted.
     * @param {string} version
     */
    fail(version) {
      const failed = [...state.failed.filter((known) => known !== version), version].slice(-FAILED_KEEP);
      save({ ...state, failed, trial: state.trial?.version === version ? null : state.trial });
      removePack(version);
    },

    /**
     * A pack file brought from a release, read and checked but not kept - or a throw. It must verify with `keys`, be
     * newer than the installed copy and not below the floor, not have failed here, and be built for the installed
     * copy's fixed part.
     * @param {Buffer} fileBytes
     * @param {{ installedVersion: string, fixed: string, keys: ReturnType<typeof trustedKeysOf> }} installed
     * @returns {ReturnType<typeof readCodePack>}
     */
    check(fileBytes, { installedVersion, fixed, keys }) {
      const pack = readCodePack(fileBytes, { keys });
      if (!isNewerVersion(pack.version, installedVersion)) throw new Error(`v${pack.version} is not newer than the installed copy`);
      if (state.floor && isNewerVersion(state.floor, pack.version)) throw new Error(`v${pack.version} is older than v${state.floor}`);
      if (state.failed.includes(pack.version)) throw new Error(`v${pack.version} failed here`);
      if (pack.fixed !== fixed) throw new Error(`v${pack.version} was built for another installed copy`);
      return pack;
    },

    /**
     * A pack file brought from a release, checked as `check` does and kept for the next start - or a throw, and
     * nothing written.
     * @param {Buffer} fileBytes
     * @param {{ installedVersion: string, fixed: string, keys: ReturnType<typeof trustedKeysOf> }} installed
     * @returns {string} the version kept
     */
    stage(fileBytes, installed) {
      const pack = store.check(fileBytes, installed);
      writeAtomic(file(packFileName(pack.version)), fileBytes);
      return pack.version;
    },

    /**
     * A key list brought from a release, kept - or a throw, and nothing written. Signed by an installed key marked
     * `signsKeyLists`, and never older than the list this copy holds. The list this copy holds already is not
     * written again.
     * @param {Buffer} fileBytes
     * @param {ReadonlyArray<{ name: string, publicKey: string, signsKeyLists?: boolean }>} installedKeyList
     * @returns {number} the list's serial
     */
    acceptKeyList(fileBytes, installedKeyList) {
      const list = readKeyList(fileBytes, { installedKeys: trustedKeysOf(installedKeyList) });
      if (list.serial < state.keySerial) throw new Error(`key list ${list.serial} is older than ${state.keySerial}`);
      if (list.serial === state.keySerial && store.keyListFor(installedKeyList)) return list.serial;
      writeAtomic(file(KEY_LIST_FILE), fileBytes);
      save({ ...state, keySerial: list.serial });
      return list.serial;
    },

    /**
     * One line in the loader's log, for a support question. Never throws: a log must not stop the app.
     * @param {string} line
     */
    log(line) {
      try {
        fs.mkdirSync(root, { recursive: true });
        const logFile = file(LOG_FILE);
        fs.appendFileSync(logFile, `${now().toISOString()} ${line}\n`);
        if (fs.statSync(logFile).size > LOG_MAX_BYTES) {
          const text = fs.readFileSync(logFile, 'utf8');
          writeAtomic(logFile, text.slice(text.indexOf('\n', text.length / 2) + 1));
        }
      } catch {
        // the app runs without its log
      }
    },
  };
  return store;
}

module.exports = {
  CODE_STORE_FOLDER,
  STATE_FILE,
  KEY_LIST_FILE,
  LOG_FILE,
  TRIAL_STARTS,
  FAILED_KEEP,
  LOG_MAX_BYTES,
  packFileName,
  stateOf,
  openCodeStore,
};
