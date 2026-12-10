// Chromium keeps the game's compiled shader programs in these caches under userData, up to the size the shell asks
// for (app/main.cjs GPU_CACHE_KB). A program an update replaced stays there, and the engine reads what is kept at every
// start. So when the caches together pass GPU_CACHE_TURN_BYTES the shell deletes them before Chromium opens them
// (before ready, app/main.cjs), and that launch compiles afresh. An update alone clears nothing: most change no
// shader, and a launch on kept programs waits half as long as one on none. Nothing here may stop a launch: a failure
// is logged and the game starts on whatever is still there.
'use strict';

const nodeFs = require('node:fs');
const path = require('node:path');

/** The caches under userData (Electron's session data), as Electron 45's Chromium 156 names them: a partition's
 *  GPUCache, DawnWebGPUCache, DawnGraphiteCache (gpu_disk_cache_type.cc GetGpuDiskCacheSubdir); the reserved
 *  ShaderCache, GrShaderCache and GPUPersistentCache it opens beside them, and GraphiteDawnCache
 *  (electron_browser_client.cc, GpuCacheDirectory); and DawnCache, the older partition name. */
const CACHE_DIRS = Object.freeze([
  'GPUCache', 'DawnWebGPUCache', 'DawnGraphiteCache',
  'ShaderCache', 'GrShaderCache', 'GraphiteDawnCache', 'GPUPersistentCache',
  'DawnCache',
]);
/** The size past which the caches are turned: half of what the shell lets the program cache grow to. One game's
 *  programs are about 7 MB, so this is many updates' worth of replaced ones. */
const GPU_CACHE_TURN_BYTES = 64 * 1024 * 1024;

/** The bytes of every file under `dir`; 0 for a folder that is not there or does not read. */
function bytesUnder(dir, fs = nodeFs) {
  let entries;
  try { entries = fs.readdirSync(dir, { withFileTypes: true }); } catch { return 0; }
  let total = 0;
  for (const e of entries) {
    const p = path.join(dir, e.name);
    try { total += e.isDirectory() ? bytesUnder(p, fs) : fs.statSync(p).size; } catch { /* gone meanwhile: nothing to count */ }
  }
  return total;
}

/** The caches' size together, in bytes. */
function gpuCacheBytes(userData, fs = nodeFs) {
  return CACHE_DIRS.reduce((total, name) => total + bytesUnder(path.join(userData, name), fs), 0);
}

/**
 * Turn the GPU caches over when together they hold more than `limit` bytes. Never throws.
 * @param {{ userData: string, limit?: number, fs?: typeof nodeFs, log?: (...a: any[]) => void }} opts
 * @returns {{ turned: boolean, bytes: number, failed: string[] }}
 */
function turnGpuCache({ userData, limit = GPU_CACHE_TURN_BYTES, fs = nodeFs, log = console.warn }) {
  const bytes = gpuCacheBytes(userData, fs);
  if (!(bytes > limit)) return { turned: false, bytes, failed: [] };
  const failed = [];
  for (const name of CACHE_DIRS) {
    try { fs.rmSync(path.join(userData, name), { recursive: true, force: true, maxRetries: 2, retryDelay: 100 }); } catch (err) {
      failed.push(name);
      log(`[gpu] ${name} could not be cleared - the game starts with it:`, err?.message ?? err);
    }
  }
  return { turned: failed.length === 0, bytes, failed };
}

module.exports = { CACHE_DIRS, GPU_CACHE_TURN_BYTES, gpuCacheBytes, turnGpuCache };
