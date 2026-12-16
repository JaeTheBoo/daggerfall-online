// Codex engine: live AST module graph, HTTP/WS/save routes, D1 SQLite schema, git diff impact,
// and read-only Daggerfall Unity C# lookup.
import { execFileSync, spawnSync } from 'node:child_process';
import { existsSync, lstatSync, mkdirSync, readdirSync, readFileSync, realpathSync, statSync } from 'node:fs';
import { delimiter, dirname, extname, isAbsolute, posix, relative, resolve, sep } from 'node:path';
import { fileURLToPath } from 'node:url';
import { parse } from 'acorn';
import { computeWorkspaceFingerprint, insideReal, readDiskCache, writeDiskCache } from './lib/cache.mjs';
import {
  classifyAccountRoutes,
  collectConstLists,
  scanCoreSaveHooks,
  scanMainRoomKeys,
  scanMainWsFrames,
  scanAccountDispatch,
} from './lib/mainScanners.mjs';

const MODULE_ROOT = resolve(dirname(fileURLToPath(import.meta.url)), '..', '..');
const SCAN_DIRS = ['src', 'server/src', 'game-server/src', 'server-account/src', 'infra', 'app'];
const SKIP_DIRS = new Set([
  'node_modules',
  '.git',
  '.cache',
  '.wrangler',
  'dist',
  'dist-gun',
  'dist-pistol',
  'dist-poi-editor',
  'parity',
  'release',
]);
const COMMENT_LINES_MAX = 8;
const VERSION_LOG_LINE = /^\/\/\s*(?:world|acct)\d+:/;
const MAJOR_SCOPE_NAMES = new Set([
  'bootWorld',
  'createWorldModes',
  'buildDungeonContext',
  'bootExterior',
  'createAccountService',
  'createExteriorFoes',
  'createCityGuards',
  'createFoesWorld',
]);
export const DFU_REPO_URL = 'https://github.com/Interkarma/daggerfall-unity.git';

// Routes server-account/src/index.js answers before it reads a session: each carries its own proof, or is public.
// `codex check` fails when a route answered before the session read is still labelled session.
const OWN_PROOF_ROUTES = new Map([
  ['/v1/health', 'open'],
  ['/v1/pubkey', 'open'],
  ['/v1/relaykey', 'open'],
  ['/v1/discord', 'open'],
  ['/v1/discord/url', 'open'],
  ['/v1/seats/sieges/live', 'open'],
  ['/v1/homes/yards/cells', 'open'],
  ['/v1/homes/yards', 'gone'],
  ['/v1/poi/live', 'open'],
  ['/v1/shop/buy', 'shop-ticket'],
  ['/v1/shop/checkout', 'shop-ticket'],
  ['/v1/shop/webhook', 'stripe-signed'],
  ['/v1/shop/done', 'open'],
  ['/v1/shop/cancel', 'open'],
  ['/v1/mod/grant-feed', 'relay-signed'],
  ['/v1/mod/hidden-seen', 'relay-signed'],
  ['/v1/gs/chapters', 'game-server-signed'],
  ['/v1/gs/dungeon-day', 'game-server-signed'],
  ['/v1/gs/metrics', 'game-server-signed'],
  ['/v1/staff/login', 'staff-password-and-key'],
  ['/v1/staff/enroll', 'staff-password-and-key'],
  ['/v1/staff/discord/start', 'staff-discord-sign-in'],
  ['/v1/staff/discord/finish', 'staff-discord-sign-in'],
  ['/v1/staff/order', 'staff-key-signed'],
  ['/v1/staff/net-feed', 'relay-signed'],
  ['/v1/mod/reaction-feed', 'relay-signed'],
  ['/v1/gs/seat', 'game-server-token'],
  ['/v1/gs/grant', 'game-server-signed'],
]);
// Named route sets answered before the session read, labelled as a whole.
const OWN_PROOF_SETS = new Map([
  ['DISCORD_LOGIN_ROUTES', 'discord-sign-in'],
  ['METRIC_READ_ROUTES', 'staff-session'],
]);
const DYNAMIC_MATCHERS = [
  ['/v1/realm/:id/data', 'realmPathOf', 'server-account/src/service.js', 'dynamic-matcher'],
  ['/v1/poi/:route', 'poiPathOf', 'server-account/src/service.js', 'dynamic-matcher'],
  ['/v1/saves/:slot', 'savePathOf', 'server-account/src/service.js', 'dynamic-matcher'],
  ['/v1/guilds/logo/:id', 'guildLogoPathOf', 'src/net/guild/guildLogoLaw.js', 'open'],
];

const toPosix = (p) => p.split(sep).join('/');

/** @param {string} dir @returns {boolean} */
export function isGameRepo(dir) {
  return existsSync(resolve(dir, 'server-account/migrations')) && existsSync(resolve(dir, 'src/main.js'));
}

/**
 * Resolves the checkout root, ignoring the working directory. Accepts --root, explicitRoot, or DFO_ROOT only
 * when it matches this checkout or appears in DFO_ALLOWED_ROOTS (or allowedRoots).
 * @param {string} [explicitRoot] @param {string[]} [allowedRoots] @returns {string}
 */
export function resolveRoot(explicitRoot, allowedRoots) {
  const named = explicitRoot || process.env.DFO_ROOT;
  if (named) return resolveAllowedRoot(named, MODULE_ROOT, allowedRoots);
  if (isGameRepo(MODULE_ROOT)) return realpathSync.native(MODULE_ROOT);
  throw new Error(`${MODULE_ROOT} is not a game repository; pass --root with a checkout listed in DFO_ALLOWED_ROOTS.`);
}

/**
 * Allows defaultRoot or exact absolute paths in allowedRoots (overriding DFO_ALLOWED_ROOTS, split by the
 * platform's path delimiter, even when empty; ignores relative entries) and returns the real path.
 * @param {string} candidate @param {string} defaultRoot @param {string[]} [allowedRoots] @returns {string}
 */
export function resolveAllowedRoot(candidate, defaultRoot, allowedRoots) {
  const abs = resolve(candidate);
  if (!existsSync(abs) || !isGameRepo(abs)) {
    throw new Error(`Target root is not a valid game repository: ${abs}`);
  }
  const envList = (process.env.DFO_ALLOWED_ROOTS ?? '')
    .split(delimiter)
    .map((p) => p.trim())
    .filter(Boolean);
  const listed = (allowedRoots ?? envList).filter((p) => isAbsolute(p));
  const real = (p) => (existsSync(p) ? realpathSync.native(p) : resolve(p));
  const key = (p) => (process.platform === 'win32' ? real(resolve(p)).toLowerCase() : real(resolve(p)));
  const roots = [defaultRoot, ...listed].map(key);
  if (!roots.includes(key(abs))) {
    throw new Error(`Target root "${abs}" is not the checkout or listed in DFO_ALLOWED_ROOTS.`);
  }
  return realpathSync.native(abs);
}

/** Lists files under relDir whose real path stays inside the root: a linked directory is not followed, and a linked
 *  file counts only when it resolves inside. */
function walkFiles(root, relDir, pred, out = [], realRoot = '') {
  const absDir = resolve(root, relDir);
  if (!realRoot) {
    realRoot = realpathSync.native(root);
    if (!existsSync(absDir) || !insideReal(realRoot, absDir)) return out;
  }
  for (const entry of readdirSync(absDir, { withFileTypes: true })) {
    if (SKIP_DIRS.has(entry.name)) continue;
    const relPath = relDir ? `${relDir}/${entry.name}` : entry.name;
    if (entry.isDirectory()) walkFiles(root, relPath, pred, out, realRoot);
    else if (!pred(entry.name, relPath)) continue;
    else if (entry.isFile()) out.push(relPath);
    else if (entry.isSymbolicLink() && insideReal(realRoot, resolve(absDir, entry.name), true)) out.push(relPath);
  }
  return out;
}

function commentMetrics(text) {
  let commentLines = 0;
  let run = 0;
  let inBlock = false;
  let excess = 0;
  const flush = () => {
    excess += Math.max(0, run - COMMENT_LINES_MAX);
    run = 0;
  };
  for (const line of text.split('\n')) {
    const trimmed = line.trim();
    if (!trimmed && !inBlock) continue;
    let isComment = false;
    if (inBlock) {
      isComment = true;
      if (trimmed.includes('*/')) inBlock = false;
    } else if (trimmed.startsWith('//')) {
      isComment = true;
    } else if (trimmed.startsWith('/*')) {
      isComment = true;
      if (!trimmed.includes('*/')) inBlock = true;
    }
    if (isComment) commentLines++;
    if (isComment && !inBlock && VERSION_LOG_LINE.test(trimmed)) {
      flush();
      continue;
    }
    if (isComment) run++;
    else flush();
  }
  excess += Math.max(0, run - COMMENT_LINES_MAX);
  return { commentLines, commentExcess: excess };
}

function collectPatternNames(pattern, out = []) {
  if (!pattern) return out;
  switch (pattern.type) {
    case 'Identifier':
      out.push(pattern.name);
      break;
    case 'ObjectPattern':
      for (const prop of pattern.properties) {
        if (prop.type === 'RestElement') collectPatternNames(prop.argument, out);
        else collectPatternNames(prop.value, out);
      }
      break;
    case 'ArrayPattern':
      for (const el of pattern.elements) if (el) collectPatternNames(el, out);
      break;
    case 'AssignmentPattern':
      collectPatternNames(pattern.left, out);
      break;
    case 'RestElement':
      collectPatternNames(pattern.argument, out);
      break;
    default:
      break;
  }
  return out;
}

function walkAst(node, visit) {
  if (!node || typeof node.type !== 'string') return;
  visit(node);
  for (const key of Object.keys(node)) {
    if (key === 'loc' || key === 'range') continue;
    const val = node[key];
    if (Array.isArray(val)) {
      for (const child of val) if (child && typeof child.type === 'string') walkAst(child, visit);
    } else if (val && typeof val === 'object' && typeof val.type === 'string') {
      walkAst(val, visit);
    }
  }
}

function parseJs(src, relPath) {
  const isCjs = relPath.endsWith('.cjs');
  try {
    return parse(src, { ecmaVersion: 'latest', sourceType: isCjs ? 'script' : 'module', locations: true });
  } catch {
    try {
      return parse(src, { ecmaVersion: 'latest', sourceType: isCjs ? 'module' : 'script', locations: true });
    } catch {
      return null;
    }
  }
}

function resolveImportPath(fromFile, specifier, knownSet) {
  if (!specifier || !specifier.startsWith('.')) return null;
  const base = posix.normalize(posix.join(posix.dirname(fromFile), specifier));
  if (knownSet.has(base)) return base;
  for (const ext of ['.js', '.mjs', '.cjs', '/index.js', '/index.mjs']) {
    if (knownSet.has(base + ext)) return base + ext;
  }
  return base;
}

function isFunctionInit(node) {
  return node?.type === 'ArrowFunctionExpression' || node?.type === 'FunctionExpression';
}

function isFactoryCall(node) {
  return (
    node?.type === 'CallExpression' &&
    node.callee?.type === 'Identifier' &&
    /^(?:create|build|make)[A-Z]/.test(node.callee.name)
  );
}

function pushSymbol(out, seen, entry) {
  if (!entry.name) return;
  const key = `${entry.scope ?? ''}\0${entry.name}\0${entry.startLine}`;
  if (seen.has(key)) return;
  seen.add(key);
  out.push(
    entry.scope ? entry : { name: entry.name, kind: entry.kind, startLine: entry.startLine, endLine: entry.endLine },
  );
}

function extractInnerSymbols(bodyStmts, scope, out, seen) {
  if (!Array.isArray(bodyStmts)) return;
  for (const s of bodyStmts) {
    const sStart = s.loc?.start.line ?? 1;
    const sEnd = s.loc?.end.line ?? sStart;
    if (s.type === 'FunctionDeclaration' && s.id) {
      pushSymbol(out, seen, { name: s.id.name, kind: 'function', startLine: sStart, endLine: sEnd, scope });
    } else if (s.type === 'ClassDeclaration' && s.id) {
      const clsName = s.id.name;
      pushSymbol(out, seen, { name: clsName, kind: 'class', startLine: sStart, endLine: sEnd, scope });
      for (const m of s.body?.body ?? []) {
        if (m.type === 'MethodDefinition' && m.key) {
          const mName = m.key.name ?? String(m.key.value ?? '');
          const mStart = m.loc?.start.line ?? sStart;
          const mEnd = m.loc?.end.line ?? mStart;
          pushSymbol(out, seen, {
            name: mName,
            kind: 'method',
            startLine: mStart,
            endLine: mEnd,
            scope: `${scope}.${clsName}`,
          });
        }
      }
    } else if (s.type === 'VariableDeclaration') {
      for (const v of s.declarations) {
        const vStart = v.loc?.start.line ?? sStart;
        const vEnd = v.loc?.end.line ?? vStart;
        const vSpan = vEnd - vStart + 1;
        if (v.id?.type === 'Identifier' && isFunctionInit(v.init)) {
          pushSymbol(out, seen, { name: v.id.name, kind: 'function', startLine: vStart, endLine: vEnd, scope });
        } else if (s.kind === 'const' && v.id?.type === 'Identifier') {
          if (
            /^[A-Z][A-Z0-9_]{2,}$/.test(v.id.name) ||
            isFactoryCall(v.init) ||
            v.init?.type === 'NewExpression' ||
            vSpan >= 4
          ) {
            pushSymbol(out, seen, { name: v.id.name, kind: 'const', startLine: vStart, endLine: vEnd, scope });
          }
        } else if (s.kind === 'const' && v.id?.type === 'ObjectPattern' && isFactoryCall(v.init)) {
          for (const prop of v.id.properties) {
            if (prop.type === 'Property' && prop.value?.type === 'Identifier') {
              const pLine = prop.loc?.start.line ?? vStart;
              pushSymbol(out, seen, { name: prop.value.name, kind: 'const', startLine: pLine, endLine: pLine, scope });
            }
          }
        }
      }
    }
  }
}

function extractSymbols(ast) {
  const out = [];
  if (!ast?.body) return out;
  const seen = new Set();

  for (const stmt of ast.body) {
    const isExported = stmt.type === 'ExportNamedDeclaration' || stmt.type === 'ExportDefaultDeclaration';
    const decl = isExported ? stmt.declaration : stmt;
    if (!decl) continue;
    const stmtStart = stmt.loc?.start.line ?? 1;
    const stmtEnd = stmt.loc?.end.line ?? stmtStart;

    if (decl.type === 'FunctionDeclaration') {
      const fnName = decl.id?.name ?? (stmt.type === 'ExportDefaultDeclaration' ? 'default' : null);
      if (fnName) {
        pushSymbol(out, seen, { name: fnName, kind: 'function', startLine: stmtStart, endLine: stmtEnd });
        const span = (decl.loc?.end.line ?? stmtEnd) - (decl.loc?.start.line ?? stmtStart) + 1;
        if ((span >= 80 || MAJOR_SCOPE_NAMES.has(fnName)) && decl.body?.body) {
          extractInnerSymbols(decl.body.body, fnName, out, seen);
        }
      }
    } else if (decl.type === 'ClassDeclaration') {
      const clsName = decl.id?.name ?? (stmt.type === 'ExportDefaultDeclaration' ? 'default' : null);
      if (clsName) {
        pushSymbol(out, seen, { name: clsName, kind: 'class', startLine: stmtStart, endLine: stmtEnd });
        for (const m of decl.body?.body ?? []) {
          if (m.type === 'MethodDefinition' && m.key) {
            const mName = m.key.name ?? String(m.key.value ?? '');
            const mStart = m.loc?.start.line ?? stmtStart;
            const mEnd = m.loc?.end.line ?? mStart;
            pushSymbol(out, seen, { name: mName, kind: 'method', startLine: mStart, endLine: mEnd, scope: clsName });
            if (mEnd - mStart + 1 >= 80 && m.value?.body?.body) {
              extractInnerSymbols(m.value.body.body, `${clsName}.${mName}`, out, seen);
            }
          }
        }
      }
    } else if (decl.type === 'VariableDeclaration') {
      for (const v of decl.declarations) {
        const vStart = v.loc?.start.line ?? stmtStart;
        const vEnd = v.loc?.end.line ?? stmtEnd;
        const vSpan = vEnd - vStart + 1;
        if (v.id?.type === 'Identifier' && isFunctionInit(v.init)) {
          pushSymbol(out, seen, { name: v.id.name, kind: 'function', startLine: vStart, endLine: vEnd });
          if ((vSpan >= 80 || MAJOR_SCOPE_NAMES.has(v.id.name)) && v.init.body?.type === 'BlockStatement') {
            extractInnerSymbols(v.init.body.body, v.id.name, out, seen);
          }
        } else if (isExported || decl.kind === 'const') {
          if (v.id?.type === 'Identifier') {
            const keepTopConst =
              isExported ||
              /^[A-Z][A-Z0-9_]{2,}$/.test(v.id.name) ||
              vSpan >= 3 ||
              v.init?.type === 'ObjectExpression' ||
              v.init?.type === 'ArrayExpression' ||
              v.init?.type === 'NewExpression' ||
              isFactoryCall(v.init) ||
              (v.init?.type === 'CallExpression' && v.init.callee?.property?.name === 'freeze');
            if (keepTopConst) {
              pushSymbol(out, seen, { name: v.id.name, kind: 'const', startLine: vStart, endLine: vEnd });
            }
          } else if (isExported) {
            for (const nm of collectPatternNames(v.id)) {
              pushSymbol(out, seen, { name: nm, kind: 'const', startLine: vStart, endLine: vEnd });
            }
          }
        }
      }
    }
  }
  return out;
}

function analyzeFile(root, relFile, knownSet) {
  const src = readFileSync(resolve(root, relFile), 'utf8');
  const lines = src.split('\n');
  const totalLines = lines.length;
  const nonEmptyLines = lines.filter((l) => /\S/.test(l)).length;
  const { commentLines, commentExcess } = commentMetrics(src);
  const ast = parseJs(src, relFile);

  const exports = [];
  const staticImports = [];
  const dynamicImports = [];
  const hostFunctions = [];
  const stringConsts = new Map();
  let topLevelBindings = 0;

  if (ast) {
    for (const stmt of ast.body) {
      const line = stmt.loc?.start.line ?? 1;
      const unwrap = stmt.type === 'ExportNamedDeclaration' ? stmt.declaration : stmt;
      if (unwrap?.type === 'VariableDeclaration') {
        for (const decl of unwrap.declarations) {
          topLevelBindings += collectPatternNames(decl.id).length;
          if (decl.id?.type === 'Identifier' && decl.init?.type === 'Literal' && typeof decl.init.value === 'string') {
            stringConsts.set(decl.id.name, decl.init.value);
          }
        }
      } else if (unwrap?.type === 'FunctionDeclaration' || unwrap?.type === 'ClassDeclaration') {
        if (unwrap.id) topLevelBindings += 1;
      }
      if (unwrap?.type === 'FunctionDeclaration' && unwrap.body?.body) {
        let fnBindings = 0;
        for (const inner of unwrap.body.body) {
          if (inner.type === 'VariableDeclaration') fnBindings += inner.declarations.length;
          else if (inner.type === 'FunctionDeclaration' || inner.type === 'ClassDeclaration') fnBindings += 1;
        }
        if (fnBindings >= 20) {
          hostFunctions.push({
            name: unwrap.id?.name ?? 'anonymous',
            line: unwrap.loc?.start.line ?? line,
            bindings: fnBindings,
          });
        }
      }

      if (stmt.type === 'ImportDeclaration') {
        const specifier = String(stmt.source.value);
        const imported = stmt.specifiers.map((sp) => {
          if (sp.type === 'ImportDefaultSpecifier') return 'default';
          if (sp.type === 'ImportNamespaceSpecifier') return `* as ${sp.local.name}`;
          return sp.imported?.name ?? sp.local.name;
        });
        staticImports.push({
          specifier,
          resolved: resolveImportPath(relFile, specifier, knownSet),
          imported,
          line,
        });
      } else if (stmt.type === 'ExportNamedDeclaration') {
        if (stmt.source) {
          const specifier = String(stmt.source.value);
          const imported = stmt.specifiers.map((sp) => sp.local?.name ?? sp.exported?.name ?? '*');
          staticImports.push({
            specifier,
            resolved: resolveImportPath(relFile, specifier, knownSet),
            imported,
            line,
          });
        }
        if (stmt.declaration) {
          const d = stmt.declaration;
          const dLine = d.loc?.start.line ?? line;
          if (d.type === 'FunctionDeclaration' && d.id) {
            exports.push({ name: d.id.name, kind: 'function', line: dLine });
          } else if (d.type === 'ClassDeclaration' && d.id) {
            exports.push({ name: d.id.name, kind: 'class', line: dLine });
          } else if (d.type === 'VariableDeclaration') {
            for (const decl of d.declarations) {
              for (const name of collectPatternNames(decl.id)) {
                exports.push({ name, kind: d.kind, line: decl.loc?.start.line ?? dLine });
              }
            }
          }
        }
        for (const sp of stmt.specifiers ?? []) {
          exports.push({
            name: sp.exported?.name ?? sp.exported?.value ?? sp.local?.name,
            kind: stmt.source ? 're-export' : 'specifier',
            line: sp.loc?.start.line ?? line,
          });
        }
      } else if (stmt.type === 'ExportDefaultDeclaration') {
        exports.push({ name: 'default', kind: 'default', line });
      } else if (stmt.type === 'ExportAllDeclaration') {
        const specifier = String(stmt.source.value);
        staticImports.push({
          specifier,
          resolved: resolveImportPath(relFile, specifier, knownSet),
          imported: ['*'],
          line,
        });
        exports.push({ name: stmt.exported ? `* as ${stmt.exported.name}` : '*', kind: 'export-all', line });
      }
    }

    walkAst(ast, (node) => {
      if (node.type === 'ImportExpression') {
        const line = node.loc?.start.line ?? 1;
        const raw =
          node.source?.type === 'Literal' && typeof node.source.value === 'string' ? node.source.value : '<dynamic>';
        dynamicImports.push({
          specifier: raw,
          resolved: raw !== '<dynamic>' ? resolveImportPath(relFile, raw, knownSet) : null,
          line,
        });
      }
    });
  }

  const symbols = ast ? extractSymbols(ast) : [];

  return {
    file: relFile,
    ast,
    src,
    stringConsts,
    exports,
    staticImports,
    dynamicImports,
    symbols,
    metrics: {
      totalLines,
      nonEmptyLines,
      commentLines,
      commentExcess,
      staticImportCount: staticImports.length,
      dynamicImportCount: dynamicImports.length,
      exportCount: exports.length,
      symbolCount: symbols.length,
      topLevelBindings,
      hostFunctions,
    },
  };
}

function buildWorkspaceGraph(root) {
  const files = [];
  for (const dir of SCAN_DIRS) {
    walkFiles(root, dir, (name) => /\.(?:m?js|cjs)$/.test(name), files);
  }
  files.sort();
  const knownSet = new Set(files);
  const byFile = new Map();
  const inbound = new Map();
  for (const f of files) inbound.set(f, []);

  for (const f of files) {
    byFile.set(f, analyzeFile(root, f, knownSet));
  }

  for (const info of byFile.values()) {
    for (const imp of info.staticImports) {
      if (imp.resolved && inbound.has(imp.resolved)) {
        inbound.get(imp.resolved).push({
          file: info.file,
          imported: imp.imported,
          kind: 'static',
          line: imp.line,
        });
      }
    }
    for (const imp of info.dynamicImports) {
      if (imp.resolved && inbound.has(imp.resolved)) {
        inbound.get(imp.resolved).push({
          file: info.file,
          imported: ['*'],
          kind: 'dynamic',
          line: imp.line,
        });
      }
    }
  }

  return { files, knownSet, byFile, inbound };
}

function serializeGraph(graph) {
  /** @type {Record<string, any>} */
  const entries = {};
  for (const [file, info] of graph.byFile.entries()) {
    entries[file] = {
      file: info.file,
      exports: info.exports,
      staticImports: info.staticImports,
      dynamicImports: info.dynamicImports,
      symbols: info.symbols ?? [],
      metrics: info.metrics,
    };
  }
  /** @type {Record<string, any[]>} */
  const inboundObj = {};
  for (const [file, list] of graph.inbound.entries()) {
    inboundObj[file] = list;
  }
  return { files: graph.files, entries, inbound: inboundObj };
}

function hydrateGraph(serialized) {
  const files = serialized.files ?? [];
  const knownSet = new Set(files);
  const byFile = new Map(Object.entries(serialized.entries ?? {}));
  const inbound = new Map(Object.entries(serialized.inbound ?? {}));
  return { files, knownSet, byFile, inbound };
}

function findLineNumbers(src, needle) {
  const out = [];
  const lines = src.split('\n');
  for (let i = 0; i < lines.length; i++) {
    if (lines[i].includes(needle)) out.push(i + 1);
  }
  return out;
}

function buildRoutesIndex(root, graph) {
  const constPaths = new Map();
  for (const info of graph.byFile.values()) {
    if (
      info.file.startsWith('server-account/src/') ||
      info.file.startsWith('server/src/') ||
      info.file.startsWith('src/net/')
    ) {
      for (const [k, v] of info.stringConsts) {
        if (v.startsWith('/v1/') || v.startsWith('/internal/') || v.startsWith('/')) constPaths.set(k, v);
      }
    }
  }

  const serviceInfo = graph.byFile.get('server-account/src/service.js');
  const listsIn = collectConstLists(graph.byFile);
  const indexInfo = graph.byFile.get('server-account/src/index.js');
  const {
    listedRoutes,
    openRoutes,
    patreonOpenRoutes,
    safeOpenRoutes,
    staffRoutes,
    replicaRoutes,
    primaryFirstRoutes,
    anyReplicaRoutes,
  } = classifyAccountRoutes(serviceInfo, constPaths, listsIn(serviceInfo));
  const setLabels = new Map();
  for (const [name, label] of OWN_PROOF_SETS) {
    for (const p of listsIn(indexInfo)(name) ?? listsIn(serviceInfo)(name) ?? []) setLabels.set(p, label);
  }
  const dispatch = scanAccountDispatch(graph.byFile, constPaths, listsIn);

  const handlerSites = new Map();
  const addSite = (map, routePath, site) => {
    if (!map.has(routePath)) map.set(routePath, []);
    const list = map.get(routePath);
    if (!list.some((s) => s.file === site.file && s.line === site.line)) list.push(site);
  };

  for (const info of graph.byFile.values()) {
    const isAcct = info.file.startsWith('server-account/src/') && info.file !== 'server-account/src/service.js';
    const isRelay = info.file.startsWith('server/src/');
    const isGame = info.file.startsWith('game-server/src/');
    const isInfra = info.file.startsWith('infra/');
    if (!isAcct && !isRelay && !isGame && !isInfra) continue;
    const service = isRelay ? 'relay' : isGame ? 'game-server' : isInfra ? 'infra' : 'account';
    const lines = info.src.split('\n');
    for (let i = 0; i < lines.length; i++) {
      const lineText = lines[i];
      const trimmed = lineText.trim();
      if (trimmed.startsWith('//') || trimmed.startsWith('*') || trimmed.startsWith('/*')) continue;
      for (const m of lineText.matchAll(/['`](\/(?:v1|internal)\/[a-z0-9\-/]+)['`]/g)) {
        const p = m[1];
        if (!p.endsWith('/') && !p.endsWith('-')) {
          addSite(handlerSites, p, { file: info.file, line: i + 1, service });
        }
      }
      for (const [constName, constVal] of constPaths) {
        if (
          (constVal.startsWith('/v1/') || constVal.startsWith('/internal/')) &&
          lineText.includes(constName) &&
          !lineText.includes(`const ${constName}`)
        ) {
          addSite(handlerSites, constVal, { file: info.file, line: i + 1, service });
        }
      }
    }
  }

  const clientSites = new Map();
  for (const info of graph.byFile.values()) {
    if (!info.file.startsWith('src/')) continue;
    const lines = info.src.split('\n');
    for (let i = 0; i < lines.length; i++) {
      const lineText = lines[i];
      const trimmed = lineText.trim();
      if (trimmed.startsWith('//') || trimmed.startsWith('*')) continue;
      for (const m of lineText.matchAll(/['`](\/v1\/[a-z0-9\-/]+)['`]/g)) {
        const p = m[1];
        if (!p.endsWith('/') && !p.endsWith('-')) addSite(clientSites, p, { file: info.file, line: i + 1 });
      }
    }
  }

  const allRoutePaths = new Set([...listedRoutes, ...handlerSites.keys(), ...dispatch.dispatched]);
  // The POI store's one open read, matched by poiPathOf rather than named in ROUTES.
  const indexSrc = graph.byFile.get('server-account/src/index.js')?.src ?? '';
  const poiLiveLines = findLineNumbers(indexSrc, "poiPath.route === 'live'");
  if (poiLiveLines.length) {
    allRoutePaths.add('/v1/poi/live');
    addSite(handlerSites, '/v1/poi/live', {
      file: 'server-account/src/index.js',
      line: poiLiveLines[0],
      service: 'account',
    });
  }
  const isPoiRoute = (p) =>
    /^\/v1\/poi\/(?:live|me|list|queue|draft|submit|withdraw|retire|review|rollback|shelf|unshelve|trade|event-claim)$/.test(
      p,
    );
  const httpRoutes = [...allRoutePaths].sort().map((routePath) => {
    const handlers = handlerSites.get(routePath) ?? [];
    const auth = OWN_PROOF_ROUTES.has(routePath)
      ? OWN_PROOF_ROUTES.get(routePath)
      : setLabels.has(routePath)
        ? setLabels.get(routePath)
        : routePath.startsWith('/v1/vault/')
          ? 'vault-key'
          : openRoutes.has(routePath)
            ? 'open'
            : patreonOpenRoutes.has(routePath)
              ? 'patreon-open'
              : safeOpenRoutes.has(routePath)
                ? 'safe-open'
                : staffRoutes.has(routePath)
                  ? 'staff-session'
                  : routePath.startsWith('/internal/')
                    ? 'relay-internal'
                    : 'session';
    const consistency = primaryFirstRoutes.has(routePath)
      ? 'primary-first'
      : anyReplicaRoutes.has(routePath)
        ? 'any-replica'
        : replicaRoutes.has(routePath)
          ? 'replica'
          : 'primary';
    return {
      path: routePath,
      inServiceRoutes: listedRoutes.has(routePath) || isPoiRoute(routePath),
      ...(dispatch.dispatched.has(routePath) ? { accountDispatched: true } : {}),
      auth,
      consistency,
      handlers,
      clientCallers: (clientSites.get(routePath) ?? []).slice(0, 8),
    };
  });

  for (const [pattern, fnName, file, auth] of DYNAMIC_MATCHERS) {
    const src = graph.byFile.get(file)?.src ?? '';
    const fnLines = [...findLineNumbers(src, `function ${fnName}(`), ...findLineNumbers(src, `const ${fnName} =`)];
    if (fnLines.length) {
      httpRoutes.push({
        path: pattern,
        inServiceRoutes: true,
        auth,
        consistency: 'primary',
        handlers: [{ file, line: Math.min(...fnLines), service: 'account' }],
        clientCallers: [],
      });
    }
  }
  const preSessionAsSession = httpRoutes
    .filter((r) => dispatch.preSession.has(r.path) && r.auth === 'session')
    .map((r) => r.path);

  const findFrameRefs = (info, frameType) => {
    if (!info) return [];
    const hits = [];
    const lines = info.src.split('\n');
    const patterns = [
      `t: '${frameType}'`,
      `t:'${frameType}'`,
      `t === '${frameType}'`,
      `case '${frameType}':`,
      `'${frameType}'`,
    ];
    for (let i = 0; i < lines.length; i++) {
      const trimmed = lines[i].trim();
      if (trimmed.startsWith('//') || trimmed.startsWith('*')) continue;
      if (patterns.slice(0, 4).some((p) => lines[i].includes(p))) hits.push(`${info.file}:${i + 1}`);
    }
    if (!hits.length) {
      for (let i = 0; i < lines.length; i++) {
        const trimmed = lines[i].trim();
        if (trimmed.startsWith('//') || trimmed.startsWith('*')) continue;
        if (lines[i].includes(patterns[4])) hits.push(`${info.file}:${i + 1}`);
      }
    }
    return hits.slice(0, 6);
  };

  let wsFrames = [];
  let wsFrameSource = 'none';
  if (graph.byFile.has('server/src/index.js')) {
    wsFrameSource = 'main-monolith';
    wsFrames = scanMainWsFrames(graph, findFrameRefs);
  }

  const saveHooks = [];
  for (const info of graph.byFile.values()) {
    if (!info.file.startsWith('src/') || !info.ast) continue;
    walkAst(info.ast, (node) => {
      if (
        node.type === 'CallExpression' &&
        node.callee?.type === 'Identifier' &&
        node.callee.name === 'registerModSaveData'
      ) {
        const arg0 = node.arguments[0];
        let vendor = '<dynamic>';
        if (arg0?.type === 'Literal' && typeof arg0.value === 'string') vendor = arg0.value;
        else if (arg0?.type === 'Identifier') vendor = info.stringConsts.get(arg0.name) ?? arg0.name;
        const arg1 = node.arguments[1];
        const hooks =
          arg1?.type === 'ObjectExpression'
            ? arg1.properties.map((p) => p.key?.name ?? p.key?.value).filter(Boolean)
            : [];
        saveHooks.push({
          kind: 'modSaveData',
          vendor,
          file: info.file,
          line: node.loc?.start.line ?? 1,
          hooks,
        });
      }
    });
  }
  saveHooks.push(...scanCoreSaveHooks(graph));

  return {
    scannerStatus: {
      wsFrames: wsFrameSource,
      listedAccountRoutes: listedRoutes.size,
      preSessionScan: dispatch.found,
      accountDispatchRoutes: dispatch.dispatched.size,
      preSessionRoutes: dispatch.preSession.size,
      preSessionAsSession,
    },
    httpRoutes,
    wsFrames,
    saveHooks,
  };
}

const REPLAY_SCRIPT = fileURLToPath(new URL('./lib/replay.mjs', import.meta.url));
const REPLAY_TIMEOUT_MS = 60_000;

/** Runs the migration replay in a child process and stops it at the deadline, so no migration can hold Codex. */
function replayInChild(migDir, timeoutMs) {
  const r = spawnSync(process.execPath, ['--no-warnings', REPLAY_SCRIPT, migDir], {
    encoding: 'utf8',
    timeout: timeoutMs,
    killSignal: 'SIGKILL',
    maxBuffer: 256 * 1024 * 1024,
    windowsHide: true,
  });
  if (r.error?.code === 'ETIMEDOUT' || r.signal) {
    const last = (r.stderr ?? '').trim().split('\n').pop();
    throw new Error(
      `Migration replay ran past its ${timeoutMs / 1000} s limit${last ? ` in ${last}` : ''} and was stopped.`,
    );
  }
  if (r.error) throw r.error;
  let out;
  try {
    out = JSON.parse(r.stdout);
  } catch {
    throw new Error(`Migration replay failed: ${(r.stderr ?? '').trim().slice(-500)}`);
  }
  if (out.error) throw new Error(out.error);
  return out.schema;
}

function buildSchemaIndex(root, graph, timeoutMs) {
  const { files, tables, triggerCount, authorizer } = replayInChild(
    resolve(root, 'server-account/migrations'),
    timeoutMs,
  );

  const roomKeys = [];
  const seenRoomKeys = new Set();
  const pushRoomKey = (entry) => {
    const sig = `${entry.name}\0${entry.pattern}`;
    if (seenRoomKeys.has(sig)) return;
    seenRoomKeys.add(sig);
    roomKeys.push(entry);
  };
  let roomKeySource = 'none';
  if (graph.byFile.has('server/src/index.js')) {
    roomKeySource = 'main-monolith';
    for (const entry of scanMainRoomKeys(graph.byFile.get('server/src/index.js'))) pushRoomKey(entry);
  }

  return {
    // Which guard held the replay: SQLite's authorizer with the statement checks, or the statement checks alone.
    scannerStatus: { roomKeys: roomKeySource, replay: authorizer ? 'authorizer' : 'statement-checks' },
    migrationCount: files.length,
    tableCount: tables.length,
    triggerCount,
    migrations: files,
    tables,
    roomKeys,
  };
}

function resolveDfuDirs(root) {
  const envDir = process.env.DFU_SOURCE_DIR ? resolve(process.env.DFU_SOURCE_DIR) : null;
  const repoCache = resolve(root, '.cache/dfu-scripts');
  const sharedCache = resolve(MODULE_ROOT, '.cache/dfu-scripts');
  const primary =
    envDir && existsSync(envDir)
      ? envDir
      : existsSync(repoCache)
        ? repoCache
        : existsSync(sharedCache)
          ? sharedCache
          : repoCache;
  const isOverride = Boolean(envDir && existsSync(envDir));
  // The bound each source must stay inside: DFU_SOURCE_DIR is the user's own choice; the caches and vendor/ must stay
  // inside the checkout that holds them.
  const real = (p) => (existsSync(p) ? realpathSync.native(p) : p);
  const primaryBound = isOverride ? real(primary) : real(primary === sharedCache ? MODULE_ROOT : root);
  const vendorDir = resolve(root, 'vendor');
  return { primary, primaryBound, vendorDir, vendorBound: real(root), isOverride };
}

/** Lists the .cs files under baseDir when baseDir resolves inside bound. A linked directory is not followed, and a
 *  linked file counts only when it resolves inside baseDir. */
function collectCsFiles(baseDir, bound, sourceTag, rootPrefix = '') {
  if (!existsSync(baseDir) || !insideReal(bound, baseDir)) return [];
  const realBase = realpathSync.native(baseDir);
  const out = [];
  const stack = [baseDir];
  while (stack.length) {
    const cur = stack.pop();
    for (const entry of readdirSync(cur, { withFileTypes: true })) {
      if (entry.name === '.git' || entry.name === 'node_modules') continue;
      const full = resolve(cur, entry.name);
      if (entry.isDirectory()) stack.push(full);
      else if (extname(entry.name).toLowerCase() !== '.cs') continue;
      else if (entry.isFile() || (entry.isSymbolicLink() && insideReal(realBase, full, true))) {
        const rel = toPosix(relative(baseDir, full));
        out.push({
          source: sourceTag,
          relPath: rootPrefix ? `${rootPrefix}/${rel}` : rel,
          absPath: full,
          realBase,
        });
      }
    }
  }
  out.sort((a, b) => a.relPath.localeCompare(b.relPath));
  return out;
}

/** @param {{ root?: string, allowedRoots?: string[], useCache?: boolean, cacheDir?: string, replayTimeoutMs?: number }} [options] */
export function createCodex(options = {}) {
  const root = resolveRoot(options.root, options.allowedRoots);
  const useCache = options.useCache ?? true;
  const cacheDir = resolve(options.cacheDir ?? resolve(MODULE_ROOT, '.cache/codex'));
  const replayTimeoutMs = options.replayTimeoutMs ?? REPLAY_TIMEOUT_MS;

  let memSnapshot = null;
  let dfuFilesCache = null;

  function ensureSnapshot() {
    const fp = computeWorkspaceFingerprint(root, SCAN_DIRS, SKIP_DIRS);
    if (memSnapshot && memSnapshot.fingerprint === fp.fingerprint) {
      return { ...memSnapshot, cacheStatus: 'memory-hit' };
    }
    if (useCache) {
      const disk = readDiskCache(cacheDir, root, fp.fingerprint);
      if (disk?.graph && disk?.routes && disk?.schema) {
        memSnapshot = {
          fingerprint: fp.fingerprint,
          head: fp.head,
          graph: hydrateGraph(disk.graph),
          routes: disk.routes,
          schema: disk.schema,
        };
        return { ...memSnapshot, cacheStatus: 'disk-hit' };
      }
    }

    const fullGraph = buildWorkspaceGraph(root);
    const routes = buildRoutesIndex(root, fullGraph);
    const schema = buildSchemaIndex(root, fullGraph, replayTimeoutMs);
    const serializedGraph = serializeGraph(fullGraph);
    if (useCache) {
      writeDiskCache(cacheDir, root, fp.fingerprint, {
        head: fp.head,
        graph: serializedGraph,
        routes,
        schema,
      });
    }
    memSnapshot = {
      fingerprint: fp.fingerprint,
      head: fp.head,
      graph: hydrateGraph(serializedGraph),
      routes,
      schema,
    };
    return { ...memSnapshot, cacheStatus: 'rebuilt' };
  }

  const getDfuFiles = () => {
    if (dfuFilesCache) return dfuFilesCache;
    const { primary, primaryBound, vendorDir, vendorBound } = resolveDfuDirs(root);
    const dfuList = collectCsFiles(primary, primaryBound, 'dfu');
    const vendorList = collectCsFiles(vendorDir, vendorBound, 'vendor', 'vendor');
    dfuFilesCache = [...dfuList, ...vendorList];
    return dfuFilesCache;
  };

  /** Returns the normalized target, or throws when it leaves the repository. @param {string} rel @returns {string} */
  function assertInsideRoot(rel) {
    if (isAbsolute(rel) || /^[a-zA-Z]:/.test(rel) || rel.startsWith('/')) {
      throw new Error(`Module target must be a path inside the repository: ${rel}`);
    }
    const normalized = posix.normalize(rel).replace(/\/+$/, '');
    if (normalized === '..' || normalized.startsWith('../')) {
      throw new Error(`Module target escapes the repository: ${rel}`);
    }
    const abs = resolve(root, normalized);
    if (existsSync(abs) && !insideReal(realpathSync.native(root), abs)) {
      throw new Error(`Module target resolves outside the repository: ${rel}`);
    }
    return normalized;
  }

  /** @param {string} target @param {{ filter?: string, verbose?: boolean, compact?: boolean }} [opts] */
  function queryModule(target, opts) {
    const snap = ensureSnapshot();
    const graph = snap.graph;
    const raw = toPosix(String(target ?? '').trim())
      .replace(/^\.\//, '')
      .replace(/\/+$/, '');
    if (!raw) throw new Error('queryModule requires a file or directory target.');
    const norm = assertInsideRoot(raw);
    const hasOpts = opts !== undefined && opts !== null;
    const filterText = hasOpts
      ? String(opts.filter ?? '')
          .trim()
          .toLowerCase()
      : '';
    const verbose = hasOpts ? opts.verbose === true : true;
    const compact = hasOpts ? opts.compact !== false : false;

    const absCandidate = resolve(root, norm);
    if (existsSync(absCandidate) && statSync(absCandidate).isDirectory()) {
      const prefix = `${norm}/`;
      let matched = graph.files.filter((f) => f.startsWith(prefix));
      if (!matched.length) {
        matched = walkFiles(root, norm, (name) => /\.(?:m?js|cjs)$/.test(name)).sort();
        for (const f of matched) {
          if (!graph.byFile.has(f)) graph.byFile.set(f, analyzeFile(root, f, graph.knownSet));
        }
      }
      let totalLines = 0;
      let nonEmptyLines = 0;
      let commentLines = 0;
      let exportCount = 0;
      let externalCallerCount = 0;
      const allModules = matched.map((f) => {
        const info = graph.byFile.get(f);
        const callers = graph.inbound.get(f) ?? [];
        const externalCallers = callers.filter((c) => !c.file.startsWith(prefix));
        totalLines += info.metrics.totalLines;
        nonEmptyLines += info.metrics.nonEmptyLines;
        commentLines += info.metrics.commentLines;
        exportCount += info.metrics.exportCount;
        externalCallerCount += externalCallers.length;
        return {
          file: f,
          lines: info.metrics.totalLines,
          nonEmptyLines: info.metrics.nonEmptyLines,
          exports: info.exports.map((e) => e.name),
          inboundCallerCount: callers.length,
          externalCallerCount: externalCallers.length,
        };
      });
      const filteredModules = filterText
        ? allModules.filter(
            (m) =>
              m.file.toLowerCase().includes(filterText) || m.exports.some((e) => e.toLowerCase().includes(filterText)),
          )
        : allModules;
      const modules =
        compact && !verbose && !filterText && filteredModules.length > 60
          ? filteredModules.slice(0, 60)
          : filteredModules;
      return {
        kind: 'directory',
        cacheStatus: snap.cacheStatus,
        path: norm,
        ...(filterText ? { filter: filterText } : {}),
        fileCount: allModules.length,
        ...(filterText ? { matchedFileCount: filteredModules.length } : {}),
        ...(modules.length < filteredModules.length ? { modulesTruncated: true } : {}),
        totals: { totalLines, nonEmptyLines, commentLines, exportCount, externalCallerCount },
        modules,
      };
    }

    let resolvedFile = graph.byFile.has(norm) ? norm : null;
    if (!resolvedFile && existsSync(absCandidate) && statSync(absCandidate).isFile() && /\.(?:m?js|cjs)$/.test(norm)) {
      graph.byFile.set(norm, analyzeFile(root, norm, graph.knownSet));
      resolvedFile = norm;
    }
    if (!resolvedFile) {
      for (const ext of ['.js', '.mjs', '.cjs']) {
        if (graph.byFile.has(norm + ext)) {
          resolvedFile = norm + ext;
          break;
        }
      }
    }
    if (!resolvedFile) {
      const matches = graph.files.filter(
        (f) => f.endsWith(`/${norm}`) || f.endsWith(`/${norm}.js`) || f.endsWith(`/${norm}.mjs`) || f.includes(norm),
      );
      if (matches.length === 1) resolvedFile = matches[0];
      else if (matches.length > 1) {
        return { kind: 'matches', query: norm, candidates: matches.slice(0, 25) };
      }
    }
    if (!resolvedFile) return null;
    assertInsideRoot(resolvedFile);

    const info = graph.byFile.get(resolvedFile);
    const allCallers = graph.inbound.get(resolvedFile) ?? [];
    const allSymbols = info.symbols ?? [];

    if (!compact) {
      return {
        kind: 'file',
        cacheStatus: snap.cacheStatus,
        file: info.file,
        metrics: info.metrics,
        exports: info.exports,
        staticImports: info.staticImports,
        dynamicImports: info.dynamicImports,
        inboundCallers: allCallers,
        symbols: allSymbols,
      };
    }

    if (filterText) {
      const exports = info.exports.filter((e) => e.name.toLowerCase().includes(filterText));
      const staticHits = info.staticImports.filter(
        (i) =>
          i.specifier.toLowerCase().includes(filterText) ||
          (i.resolved && i.resolved.toLowerCase().includes(filterText)) ||
          i.imported.some((s) => s.toLowerCase().includes(filterText)),
      );
      const dynamicImports = info.dynamicImports.filter(
        (i) =>
          i.specifier.toLowerCase().includes(filterText) ||
          (i.resolved && i.resolved.toLowerCase().includes(filterText)),
      );
      const callerHits = allCallers.filter(
        (c) =>
          c.file.toLowerCase().includes(filterText) || c.imported.some((s) => s.toLowerCase().includes(filterText)),
      );
      const symbolHits = allSymbols.filter(
        (s) => s.name.toLowerCase().includes(filterText) || (s.scope && s.scope.toLowerCase().includes(filterText)),
      );
      const symbols = verbose ? symbolHits : symbolHits.slice(0, 40);
      return {
        kind: 'file',
        cacheStatus: snap.cacheStatus,
        file: info.file,
        filter: filterText,
        metrics: info.metrics,
        totalCounts: {
          exports: info.exports.length,
          staticImports: info.staticImports.length,
          dynamicImports: info.dynamicImports.length,
          inboundCallers: allCallers.length,
          symbols: allSymbols.length,
        },
        exports,
        staticImports:
          verbose || staticHits.length <= 25
            ? staticHits
            : {
                totalCount: staticHits.length,
                sample: staticHits.slice(0, 25).map((i) => i.resolved || i.specifier),
                hint: 'Pass a narrower filter or verbose:true for full import specifiers.',
              },
        dynamicImports,
        inboundCallers:
          verbose || callerHits.length <= 40
            ? callerHits
            : {
                totalCount: callerHits.length,
                sample: callerHits.slice(0, 40).map((c) => `${c.file}:${c.line}`),
                hint: 'Pass a narrower filter or verbose:true for full inbound callers.',
              },
        totalSymbols: symbolHits.length,
        symbolsTruncated: symbolHits.length > symbols.length,
        symbols,
      };
    }

    const staticImports =
      !verbose && info.staticImports.length > 25
        ? {
            totalCount: info.staticImports.length,
            sample: info.staticImports.slice(0, 25).map((i) => i.resolved || i.specifier),
            hint: 'Pass filter or verbose:true for full import specifiers.',
          }
        : info.staticImports;
    const inboundCallers =
      !verbose && allCallers.length > 40
        ? {
            totalCount: allCallers.length,
            sample: allCallers.slice(0, 40).map((c) => `${c.file}:${c.line}`),
            hint: 'Pass filter or verbose:true for full inbound callers.',
          }
        : allCallers;
    let symbols = allSymbols;
    if (!verbose && allSymbols.length > 40) {
      const prioritized = [
        ...allSymbols.filter((s) => !s.scope),
        ...allSymbols.filter((s) => s.scope && s.kind !== 'const'),
        ...allSymbols.filter((s) => s.scope && s.kind === 'const'),
      ];
      symbols = prioritized.slice(0, 40).sort((a, b) => a.startLine - b.startLine);
    }
    return {
      kind: 'file',
      cacheStatus: snap.cacheStatus,
      file: info.file,
      metrics: info.metrics,
      exports: info.exports,
      staticImports,
      dynamicImports: info.dynamicImports,
      inboundCallers,
      totalSymbols: allSymbols.length,
      symbolsTruncated: allSymbols.length > symbols.length,
      symbols,
    };
  }

  function queryRoutes(filter = '') {
    const snap = ensureSnapshot();
    const all = snap.routes;
    const q = String(filter ?? '')
      .trim()
      .toLowerCase();
    const matchText = (parts) =>
      !q ||
      parts.some((p) =>
        String(p ?? '')
          .toLowerCase()
          .includes(q),
      );
    const httpRoutes = all.httpRoutes.filter((r) =>
      matchText([
        r.path,
        r.auth,
        r.consistency,
        ...r.handlers.map((h) => h.file),
        ...r.clientCallers.map((c) => c.file),
      ]),
    );
    const wsFrames = all.wsFrames.filter((f) =>
      matchText([f.frame, f.handler, f.server, ...f.wireRefs, ...f.clientRefs]),
    );
    const saveHooks = all.saveHooks.filter((s) => matchText([s.kind, s.vendor, s.name, s.file, ...(s.hooks ?? [])]));
    return {
      cacheStatus: snap.cacheStatus,
      scannerStatus: all.scannerStatus,
      filter: q || null,
      counts: {
        httpRoutes: httpRoutes.length,
        wsFrames: wsFrames.length,
        saveHooks: saveHooks.length,
        totalHttpRoutes: all.httpRoutes.length,
        totalWsFrames: all.wsFrames.length,
        totalSaveHooks: all.saveHooks.length,
      },
      httpRoutes,
      wsFrames,
      saveHooks,
    };
  }

  function querySchema(filter = '') {
    const snap = ensureSnapshot();
    const schema = snap.schema;
    const q = String(filter ?? '')
      .trim()
      .toLowerCase();
    const tables = !q
      ? schema.tables
      : schema.tables.filter(
          (t) =>
            t.name.toLowerCase().includes(q) ||
            String(t.originMigration ?? '')
              .toLowerCase()
              .includes(q) ||
            t.modifiedInMigrations.some((m) => m.toLowerCase().includes(q)) ||
            t.columns.some((c) => c.name.toLowerCase().includes(q)) ||
            t.indexes.some((ix) => ix.name.toLowerCase().includes(q)),
        );
    const roomKeys = !q
      ? schema.roomKeys
      : schema.roomKeys.filter(
          (k) =>
            k.name.toLowerCase().includes(q) || k.pattern.toLowerCase().includes(q) || k.file.toLowerCase().includes(q),
        );
    return {
      cacheStatus: snap.cacheStatus,
      scannerStatus: schema.scannerStatus,
      filter: q || null,
      migrationCount: schema.migrationCount,
      tableCount: schema.tableCount,
      triggerCount: schema.triggerCount,
      matchedTableCount: tables.length,
      matchedRoomKeyCount: roomKeys.length,
      tables,
      roomKeys,
    };
  }

  /** @param {string} [baseRef] @param {string} [headRef] */
  function queryDiff(baseRef = '', headRef = '') {
    if (String(baseRef).startsWith('-') || String(headRef).startsWith('-')) {
      throw new Error('A git ref must not start with "-".');
    }
    if (headRef && !baseRef) throw new Error('A head ref needs a base ref.');
    const snap = ensureSnapshot();
    const changedSet = new Set();

    if (baseRef) {
      const range = headRef ? `${baseRef}...${headRef}` : baseRef;
      const diffOut = execFileSync(
        'git',
        ['-c', 'core.autocrlf=false', 'diff', '--name-only', '--end-of-options', range],
        {
          cwd: root,
          encoding: 'utf8',
        },
      );
      for (const line of diffOut.split('\n')) {
        const p = line.trim();
        if (p) changedSet.add(toPosix(p));
      }
    } else {
      const statusOut = execFileSync('git', ['-c', 'core.autocrlf=false', 'status', '--porcelain'], {
        cwd: root,
        encoding: 'utf8',
      });
      for (const line of statusOut.split('\n')) {
        if (!line.trim()) continue;
        const body = line.slice(3).trim();
        const arrow = body.indexOf(' -> ');
        const p = arrow === -1 ? body : body.slice(arrow + 4);
        if (p) changedSet.add(toPosix(p.replace(/^"|"$/g, '')));
      }
    }

    const changedFiles = [...changedSet].sort();
    const changedMigrations = changedFiles.filter(
      (f) => f.startsWith('server-account/migrations/') && f.endsWith('.sql'),
    );
    const callerFilesOfChanged = new Set();
    for (const f of changedFiles) {
      for (const caller of snap.graph.inbound.get(f) ?? []) {
        if (!changedSet.has(caller.file)) callerFilesOfChanged.add(caller.file);
      }
    }

    return {
      baseRef: baseRef || null,
      headRef: headRef || null,
      changedCount: changedFiles.length,
      changedFiles,
      changedMigrations,
      callerFiles: [...callerFilesOfChanged].sort(),
    };
  }

  function fetchDfu(fetchOptions = {}) {
    dfuFilesCache = null;
    const { primary, primaryBound, isOverride } = resolveDfuDirs(root);
    if (isOverride) {
      const existing = collectCsFiles(primary, primaryBound, 'dfu');
      return { status: 'override', dir: toPosix(primary), csFileCount: existing.length };
    }
    const existing = collectCsFiles(primary, primaryBound, 'dfu');
    if (existing.length > 0 && !fetchOptions.force) {
      return { status: 'ready', dir: toPosix(relative(root, primary)), csFileCount: existing.length };
    }
    if (!fetchOptions.download) {
      return { status: 'missing', dir: toPosix(relative(root, primary)), csFileCount: 0 };
    }
    for (const dir of [dirname(primary), primary]) {
      let near = dir;
      while (!existsSync(near) && dirname(near) !== near) near = dirname(near);
      const linked = existsSync(dir) && lstatSync(dir).isSymbolicLink();
      if (linked || !insideReal(primaryBound, near)) {
        throw new Error(
          `Refusing to fetch into ${toPosix(relative(root, primary))}: ` +
            `${toPosix(relative(root, dir))} is a link or leads outside the checkout.`,
        );
      }
    }
    mkdirSync(dirname(primary), { recursive: true });
    if (!existsSync(resolve(primary, '.git'))) {
      execFileSync(
        'git',
        ['-c', 'core.autocrlf=false', 'clone', '--depth', '1', '--filter=blob:none', '--sparse', DFU_REPO_URL, primary],
        { stdio: 'pipe' },
      );
    }
    execFileSync('git', ['-C', primary, 'sparse-checkout', 'set', 'Assets/Scripts'], { stdio: 'pipe' });
    if (fetchOptions.force) {
      execFileSync('git', ['-C', primary, 'fetch', '--depth', '1', 'origin'], { stdio: 'pipe' });
      execFileSync('git', ['-C', primary, 'reset', '--hard', 'FETCH_HEAD'], { stdio: 'pipe' });
    }
    const fetched = collectCsFiles(primary, primaryBound, 'dfu');
    return { status: 'cloned', dir: toPosix(relative(root, primary)), csFileCount: fetched.length };
  }

  function searchDfu(query, limit = 25) {
    const q = String(query ?? '').trim();
    if (!q) return { query: '', totalMatches: 0, results: [] };
    const qLow = q.toLowerCase();
    const cap = Math.max(1, Math.min(200, Number(limit) || 25));
    const files = getDfuFiles();
    const hits = [];
    let totalMatches = 0;

    for (const entry of files) {
      const fileNameMatch = entry.relPath.toLowerCase().includes(qLow);
      const text = readFileSync(entry.absPath, 'utf8');
      if (!fileNameMatch && !text.toLowerCase().includes(qLow)) continue;
      const lines = text.split('\n');
      let matchedInFile = false;
      for (let i = 0; i < lines.length; i++) {
        if (lines[i].toLowerCase().includes(qLow)) {
          matchedInFile = true;
          totalMatches++;
          const trimmed = lines[i].trim();
          const isDecl = /\b(?:class|struct|enum|interface|void|public|private|protected|internal)\b/.test(trimmed);
          hits.push({
            source: entry.source,
            file: entry.relPath,
            line: i + 1,
            text: trimmed.slice(0, 200),
            rank: (fileNameMatch ? 4 : 0) + (isDecl ? 2 : 0) + (lines[i].includes(q) ? 1 : 0),
          });
        }
      }
      if (fileNameMatch && !matchedInFile) {
        totalMatches++;
        hits.push({
          source: entry.source,
          file: entry.relPath,
          line: 1,
          text: lines[0]?.trim().slice(0, 200) ?? '',
          rank: 5,
        });
      }
    }

    hits.sort((a, b) => b.rank - a.rank || a.file.localeCompare(b.file) || a.line - b.line);
    return {
      query: q,
      totalMatches,
      results: hits.slice(0, cap).map(({ source, file, line, text }) => ({ source, file, line, text })),
    };
  }

  function readDfu(file, startLine = 1, endLine = startLine + 119) {
    const target = toPosix(String(file ?? '').trim()).replace(/^\/+/, '');
    if (!target || target.includes('..')) throw new Error('Invalid C# file path.');
    const files = getDfuFiles();
    const targetLow = target.toLowerCase();
    const exact = files.find((f) => f.relPath.toLowerCase() === targetLow);
    const suffix = exact
      ? [exact]
      : files.filter(
          (f) =>
            f.relPath.toLowerCase().endsWith(`/${targetLow}`) || posix.basename(f.relPath).toLowerCase() === targetLow,
        );
    if (!suffix.length) return null;
    const chosen = suffix[0];

    if (!insideReal(chosen.realBase, chosen.absPath, true)) {
      throw new Error('Path outside allowed C# reference roots.');
    }

    const lines = readFileSync(chosen.absPath, 'utf8').replace(/\r\n/g, '\n').split('\n');
    const sLine = Math.max(1, Math.min(lines.length, Math.trunc(Number(startLine) || 1)));
    const rawEnd = endLine == null ? sLine + 119 : Math.trunc(Number(endLine) || sLine);
    const eLine = Math.max(sLine, Math.min(lines.length, Math.min(sLine + 399, rawEnd)));
    const slice = [];
    for (let ln = sLine; ln <= eLine; ln++) {
      slice.push({ line: ln, text: lines[ln - 1] });
    }
    const width = String(eLine).length;
    const excerpt = slice.map((r) => `${String(r.line).padStart(width, ' ')}: ${r.text}`).join('\n');
    return {
      source: chosen.source,
      file: chosen.relPath,
      totalLines: lines.length,
      startLine: sLine,
      endLine: eLine,
      lines: slice,
      excerpt,
    };
  }

  /**
   * The one entry for a DFU request. No argument searches; only action 'fetch' may clone.
   * @param {{ action?: string, query?: string, file?: string, startLine?: number, endLine?: number, limit?: number }} [args]
   */
  function dfu(args = {}) {
    const action = args.action ?? (args.file ? 'read' : 'search');
    if (action === 'fetch') return fetchDfu({ download: true });
    if (action === 'search') return searchDfu(args.query ?? '', args.limit ?? 25);
    if (action === 'read') {
      if (!args.file) throw new Error('dfu read requires "file".');
      const res = readDfu(args.file, args.startLine ?? 1, args.endLine);
      if (!res) throw new Error(`C# file not found: ${args.file}`);
      return res;
    }
    throw new Error(`Unsupported dfu action: ${action}`);
  }

  return {
    root,
    queryModule,
    queryRoutes,
    querySchema,
    queryDiff,
    fetchDfu,
    searchDfu,
    readDfu,
    dfu,
  };
}
