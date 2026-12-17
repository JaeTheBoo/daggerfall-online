#!/usr/bin/env node
// CLI for Codex: modules, routes, schema, diff, moved paths, and DFU C# lookup.
import { isMain } from '../lib/isMain.mjs';
import { existsSync, readFileSync, realpathSync } from 'node:fs';
import { dirname, isAbsolute, join, posix, resolve } from 'node:path';
import { createCodex } from './engine.mjs';
import { insideReal } from './lib/cache.mjs';

/**
 * Returns 'outside' if p is absolute or escapes via .. or a symlink (checking the nearest existing parent
 * when p is missing), otherwise 'inside' or 'missing'.
 * @param {string} repoRoot @param {string} realRoot @param {string} p @returns {'inside' | 'missing' | 'outside'}
 */
function placeOf(repoRoot, realRoot, p) {
  const slashed = p.replace(/\\/g, '/');
  if (isAbsolute(slashed) || /^[a-zA-Z]:/.test(slashed) || slashed.startsWith('/')) return 'outside';
  const norm = posix.normalize(slashed);
  if (norm === '..' || norm.startsWith('../')) return 'outside';
  const abs = resolve(repoRoot, norm);
  let near = abs;
  while (!existsSync(near) && dirname(near) !== near) near = dirname(near);
  if (!insideReal(realRoot, near)) return 'outside';
  return near === abs ? 'inside' : 'missing';
}

/** The ledger's move chains, from each old path to its last new one; a row with a path outside the repository is
 *  dropped. @param {string} repoRoot */
function loadMoveChains(repoRoot) {
  const realRoot = realpathSync.native(repoRoot);
  const ledgerPath = join(repoRoot, 'tools', 'moveLedger.json');
  if (!existsSync(ledgerPath) || !insideReal(realRoot, ledgerPath, true)) return [];
  let rows = [];
  try {
    const raw = JSON.parse(readFileSync(ledgerPath, 'utf8'));
    if (Array.isArray(raw))
      rows = raw.filter(
        (r) =>
          Array.isArray(r) &&
          typeof r[0] === 'string' &&
          typeof r[1] === 'string' &&
          placeOf(repoRoot, realRoot, r[0]) !== 'outside' &&
          placeOf(repoRoot, realRoot, r[1]) !== 'outside',
      );
  } catch {
    return [];
  }
  const nextMap = new Map();
  for (const [from, to] of rows) nextMap.set(from, to);
  const chains = [];
  const seenFrom = new Set();
  for (const [from] of rows) {
    if (seenFrom.has(from)) continue;
    seenFrom.add(from);
    let cur = from;
    const visited = new Set([cur]);
    while (nextMap.has(cur)) {
      const nxt = nextMap.get(cur);
      if (!nxt || visited.has(nxt)) break;
      visited.add(nxt);
      cur = nxt;
    }
    if (cur !== from) chains.push({ from, to: cur, exists: placeOf(repoRoot, realRoot, cur) === 'inside' });
  }
  return chains;
}

function parseArgs(argv) {
  const flags = {
    json: false,
    force: false,
    noCache: false,
    limit: 25,
    root: null,
  };
  const positional = [];
  for (let i = 0; i < argv.length; i++) {
    const a = argv[i];
    if (a === '--json') flags.json = true;
    else if (a === '--force') flags.force = true;
    else if (a === '--no-cache') flags.noCache = true;
    else if (a === '--limit' && argv[i + 1]) flags.limit = Number(argv[++i]);
    else if (a === '--root' || a.startsWith('--root=')) {
      const dir = a === '--root' ? argv[++i] : a.slice('--root='.length);
      if (!dir) throw new Error('--root needs a directory.');
      flags.root = dir;
    } else positional.push(a);
  }
  return { cmd: positional[0] ?? 'help', rest: positional.slice(1), flags };
}

function usage() {
  return [
    'Usage: npm run codex -- <command> [args] [--json] [--root <dir>] [--no-cache]',
    '',
    'Commands:',
    '  module <file-or-dir>               AST exports, imports, callers, and line/binding metrics',
    '  routes [filter]                    HTTP account/relay routes, WS room frames, and save hooks',
    '  schema [filter]                    D1 SQLite tables/columns/indexes and room KV storage keys',
    '  moved <path-or-substr>             Resolve pre-PR-#130 paths via tools/moveLedger.json',
    '  diff [baseRef] [headRef]           Changed files, migrations, and their callers (git diff or status)',
    '  dfu-fetch [--force]                Shallow sparse checkout of Daggerfall Unity Assets/Scripts',
    '  dfu-search <query> [--limit <n>]   Search Daggerfall Unity and vendored C# sources',
    '  dfu-read <file> [start] [end]      Read line-numbered C# excerpt (supports file:start-end)',
    '  check                              Verify the scanners find routes, frames, save hooks, and schema',
  ].join('\n');
}

/** @param {string[]} [argv] */
export function runCli(argv = process.argv.slice(2)) {
  const { cmd, rest, flags } = parseArgs(argv);

  if (cmd === 'help' || cmd === '--help' || cmd === '-h') {
    console.log(usage());
    return 0;
  }

  const codex = createCodex({
    root: flags.root ?? undefined,
    useCache: !flags.noCache,
  });

  const out = (data, renderText) => {
    if (flags.json) console.log(JSON.stringify(data, null, 2));
    else console.log(renderText(data));
  };

  if (cmd === 'moved' || cmd === 'move') {
    const q = (rest[0] ?? '').trim().replace(/\\/g, '/').replace(/^\.\//, '');
    if (!q) {
      console.error('Usage: codex moved <path-or-substr>');
      return 1;
    }
    const repoRoot = codex.root;
    const chains = loadMoveChains(repoRoot);
    const qLc = q.toLowerCase();
    const exact = chains.filter((c) => c.from.toLowerCase() === qLc || c.to.toLowerCase() === qLc);
    const hits = (
      exact.length
        ? exact
        : chains.filter((c) => c.from.toLowerCase().includes(qLc) || c.to.toLowerCase().includes(qLc))
    ).slice(0, flags.limit);
    if (!hits.length) {
      if (posix.normalize(q) !== '.' && placeOf(repoRoot, realpathSync.native(repoRoot), q) === 'inside') {
        out(
          { query: q, unchanged: true, matches: [{ from: q, to: q, exists: true }] },
          () => `${q} -> ${q} (unchanged, exists)`,
        );
        return 0;
      }
      console.error(`No moveLedger entry matched: ${q}`);
      return 1;
    }
    out({ query: q, count: hits.length, matches: hits }, (d) =>
      d.matches.map((m) => `${m.from} -> ${m.to}${m.exists ? '' : ' (missing)'}`).join('\n'),
    );
    return 0;
  }

  if (cmd === 'module') {
    const target = rest[0];
    if (!target) {
      console.error('Usage: codex module <file-or-dir>');
      return 1;
    }
    let resolvedNote = null;
    let res = codex.queryModule(target);
    if (!res) {
      const repoRoot = codex.root;
      const norm = target.replace(/\\/g, '/').replace(/^\.\//, '').toLowerCase();
      const hit = loadMoveChains(repoRoot).find((c) => c.from.toLowerCase() === norm && c.exists);
      if (hit) {
        res = codex.queryModule(hit.to);
        if (res) resolvedNote = `(Resolved via tools/moveLedger.json: ${hit.from} -> ${hit.to})`;
      }
    }
    if (!res) {
      console.error(`No module or directory matched: ${target}`);
      return 1;
    }
    if (resolvedNote && !flags.json) console.log(resolvedNote);
    out(res, (d) => {
      if (d.kind === 'matches') {
        return `Multiple modules matched "${d.query}":\n` + d.candidates.map((c) => `  ${c}`).join('\n');
      }
      if (d.kind === 'directory') {
        const head = `${d.path}/ (${d.fileCount} files, ${d.totals.totalLines} lines, ${d.totals.exportCount} exports, ${d.totals.externalCallerCount} external callers)`;
        const rows = d.modules
          .slice(0, 60)
          .map((m) => `  ${m.file} (${m.lines}L, ${m.exports.length} exports, ${m.inboundCallerCount} callers)`);
        if (d.modules.length > 60) rows.push(`  ... (${d.modules.length - 60} more files)`);
        return [head, ...rows].join('\n');
      }
      const m = d.metrics;
      const lines = [
        `${d.file} (${m.totalLines} lines, ${m.nonEmptyLines} non-empty, ${m.commentLines} comment, ${m.topLevelBindings} top-level bindings)`,
      ];
      if (m.hostFunctions.length) {
        lines.push(
          `Host functions: ${m.hostFunctions.map((h) => `${h.name}@L${h.line} (${h.bindings} bindings)`).join(', ')}`,
        );
      }
      lines.push(`Exports (${d.exports.length}): ${d.exports.map((e) => `${e.name}@L${e.line}`).join(', ') || 'none'}`);
      lines.push(
        `Static imports (${d.staticImports.length}): ${
          d.staticImports
            .slice(0, 25)
            .map((i) => `${i.resolved ?? i.specifier}@L${i.line}`)
            .join(', ') || 'none'
        }`,
      );
      if (d.staticImports.length > 25) lines.push(`  ... (${d.staticImports.length - 25} more static imports)`);
      if (d.dynamicImports.length) {
        lines.push(
          `Dynamic imports (${d.dynamicImports.length}): ${d.dynamicImports.map((i) => `${i.resolved ?? i.specifier}@L${i.line}`).join(', ')}`,
        );
      }
      lines.push(
        `Inbound callers (${d.inboundCallers.length}): ${
          d.inboundCallers
            .slice(0, 30)
            .map((c) => `${c.file}:${c.line}`)
            .join(', ') || 'none'
        }`,
      );
      if (d.inboundCallers.length > 30) lines.push(`  ... (${d.inboundCallers.length - 30} more callers)`);
      return lines.join('\n');
    });
    return 0;
  }

  if (cmd === 'routes') {
    const res = codex.queryRoutes(rest.join(' '));
    out(res, (d) => {
      const lines = [
        `Routes summary [ws=${d.scannerStatus.wsFrames}]: ${d.counts.httpRoutes}/${d.counts.totalHttpRoutes} HTTP, ${d.counts.wsFrames}/${d.counts.totalWsFrames} WS frames, ${d.counts.saveHooks}/${d.counts.totalSaveHooks} save hooks`,
      ];
      if (d.httpRoutes.length) {
        lines.push('\nHTTP routes:');
        for (const r of d.httpRoutes.slice(0, 40)) {
          const h = r.handlers.map((s) => `${s.file}:${s.line}`).join(', ') || 'listed-only';
          lines.push(`  ${r.path} [${r.auth}, ${r.consistency}] -> ${h}`);
        }
        if (d.httpRoutes.length > 40) lines.push(`  ... (${d.httpRoutes.length - 40} more HTTP routes)`);
      }
      if (d.wsFrames.length) {
        lines.push('\nWebSocket room frames:');
        for (const f of d.wsFrames.slice(0, 60)) {
          lines.push(`  ${f.frame} (${f.handler}) -> ${f.server ?? 'missing'} | wire: ${f.wireRefs[0] ?? 'n/a'}`);
        }
      }
      if (d.saveHooks.length) {
        lines.push('\nSave hooks:');
        for (const s of d.saveHooks.slice(0, 35)) {
          const label = s.kind === 'modSaveData' ? `mod:${s.vendor}` : `fn:${s.name}`;
          lines.push(`  ${label} -> ${s.file}:${s.line}`);
        }
        if (d.saveHooks.length > 35) lines.push(`  ... (${d.saveHooks.length - 35} more save hooks)`);
      }
      return lines.join('\n');
    });
    return 0;
  }

  if (cmd === 'schema') {
    const res = codex.querySchema(rest.join(' '));
    out(res, (d) => {
      const lines = [
        `Schema [keys=${d.scannerStatus.roomKeys}]: ${d.migrationCount} migrations, ${d.tableCount} tables, ${d.triggerCount} triggers (${d.matchedTableCount} matched tables, ${d.matchedRoomKeyCount} room keys)`,
      ];
      for (const t of d.tables.slice(0, 30)) {
        const pk = t.primaryKeys.length ? ` pk=(${t.primaryKeys.join(',')})` : '';
        const cols = t.columns.map((c) => `${c.name}:${c.type}`).join(', ');
        lines.push(`  ${t.name} [${t.originMigration}]${pk} -> ${cols}`);
      }
      if (d.tables.length > 30) lines.push(`  ... (${d.tables.length - 30} more tables)`);
      if (d.roomKeys.length) {
        lines.push('\nRoom KV storage keys:');
        for (const k of d.roomKeys.slice(0, 40)) {
          lines.push(`  ${k.name} (${k.pattern}) -> ${k.file}:${k.line}`);
        }
        if (d.roomKeys.length > 40) lines.push(`  ... (${d.roomKeys.length - 40} more room keys)`);
      }
      return lines.join('\n');
    });
    return 0;
  }

  if (cmd === 'diff') {
    const res = codex.queryDiff(rest[0] ?? '', rest[1] ?? '');
    out(res, (r) => {
      const lines = [
        `Codex diff: ${r.changedCount} changed files, ${r.changedMigrations.length} migrations, ${r.callerFiles.length} caller files`,
      ];
      for (const f of r.changedFiles.slice(0, 60)) lines.push(`  changed: ${f}`);
      if (r.changedFiles.length > 60) lines.push(`  ... (${r.changedFiles.length - 60} more)`);
      for (const f of r.callerFiles.slice(0, 40)) lines.push(`  caller: ${f}`);
      if (r.callerFiles.length > 40) lines.push(`  ... (${r.callerFiles.length - 40} more callers)`);
      return lines.join('\n');
    });
    return 0;
  }

  if (cmd === 'dfu-fetch') {
    const res = codex.fetchDfu({ force: flags.force, download: true });
    out(res, (r) => `DFU C# reference (${r.status}): ${r.dir} (${r.csFileCount} .cs files)`);
    return 0;
  }

  if (cmd === 'dfu-search') {
    const q = rest.join(' ').trim();
    if (!q) {
      console.error('Usage: codex dfu-search <query> [--limit <n>]');
      return 1;
    }
    const res = codex.searchDfu(q, flags.limit);
    out(res, (r) => {
      const head = `DFU search "${r.query}": ${r.totalMatches} total matches (showing ${r.results.length})`;
      const rows = r.results.map((h) => `  [${h.source}] ${h.file}:${h.line}: ${h.text}`);
      return [head, ...rows].join('\n');
    });
    return 0;
  }

  if (cmd === 'dfu-read') {
    const rawTarget = rest[0];
    if (!rawTarget) {
      console.error('Usage: codex dfu-read <file> [startLine] [endLine]');
      return 1;
    }
    let file = rawTarget;
    let start = rest[1] ? Number(rest[1]) : 1;
    let end = rest[2] ? Number(rest[2]) : undefined;
    const colon = /^(.+):(\d+)(?:-(\d+))?$/.exec(rawTarget);
    if (colon) {
      file = colon[1];
      start = Number(colon[2]);
      end = colon[3] ? Number(colon[3]) : start + 80;
    }
    const res = codex.readDfu(file, start, end);
    if (!res) {
      console.error(`C# reference file not found: ${file}`);
      return 1;
    }
    out(
      res,
      (r) => `${r.file} (lines ${r.startLine}-${r.endLine} of ${r.totalLines}, source: ${r.source})\n${r.excerpt}`,
    );
    return 0;
  }

  if (cmd === 'check') {
    const schema = codex.querySchema('');
    const routes = codex.queryRoutes('');
    const dfu = codex.fetchDfu();
    // Flag unlisted routes tested in server-account/src or named only in account files;
    // paths also named by the relay, the game server, or infra may belong to those services.
    const unservedAccountRoutes = routes.httpRoutes.filter(
      (r) =>
        r.path.startsWith('/v1/') &&
        !r.inServiceRoutes &&
        (r.accountDispatched || r.handlers.every((h) => h.service === 'account')),
    );
    const scan = routes.scannerStatus;
    const empty = [
      ['listed account routes', scan.listedAccountRoutes],
      ['session read in server-account/src/index.js', scan.preSessionScan ? 1 : 0],
      ['account route dispatch', scan.accountDispatchRoutes],
      ['migrations', schema.migrationCount],
      ['tables', schema.tableCount],
      ['room keys', schema.matchedRoomKeyCount],
      ['HTTP routes', routes.counts.totalHttpRoutes],
      ['WS frames', routes.counts.totalWsFrames],
      ['save hooks', routes.counts.totalSaveHooks],
    ]
      .filter(([, n]) => !n)
      .map(([name]) => name);
    const ok = unservedAccountRoutes.length === 0 && empty.length === 0 && scan.preSessionAsSession.length === 0;
    const summary = {
      ok,
      cacheStatus: routes.cacheStatus,
      migrations: schema.migrationCount,
      tables: schema.tableCount,
      roomKeys: schema.matchedRoomKeyCount,
      httpRoutes: routes.counts.totalHttpRoutes,
      wsFrames: routes.counts.totalWsFrames,
      saveHooks: routes.counts.totalSaveHooks,
      unlistedAccountRoutes: unservedAccountRoutes.map((r) => r.path),
      preSessionRoutes: scan.preSessionRoutes,
      preSessionLabelledSession: scan.preSessionAsSession,
      emptyScanners: empty,
      dfuFiles: dfu.csFileCount,
    };
    out(summary, (s) => {
      const lines = [
        `codex check [cache=${s.cacheStatus}]: ${s.ok ? 'PASS' : 'FAIL'}`,
        `  Schema: ${s.migrations} migrations, ${s.tables} tables, ${s.roomKeys} room KV keys`,
        `  Routes: ${s.httpRoutes} HTTP routes, ${s.wsFrames} WS frames, ${s.saveHooks} save hooks`,
        `  DFU C#: ${s.dfuFiles} files indexed`,
      ];
      if (!s.dfuFiles) lines.push('  note: no Daggerfall Unity copy; C# lookups need `npm run codex -- dfu-fetch`');
      for (const name of s.emptyScanners) lines.push(`  FAIL scanner found no ${name}`);
      for (const p of s.unlistedAccountRoutes) lines.push(`  FAIL unlisted account route: ${p}`);
      for (const p of s.preSessionLabelledSession)
        lines.push(`  FAIL answered before the session read, labelled session: ${p}`);
      return lines.join('\n');
    });
    return ok ? 0 : 1;
  }

  console.error(`Unknown command: ${cmd}\n\n${usage()}`);
  return 1;
}

if (isMain(import.meta.url)) {
  try {
    process.exitCode = runCli();
  } catch (err) {
    console.error(err?.message ?? err);
    process.exitCode = 1;
  }
}
