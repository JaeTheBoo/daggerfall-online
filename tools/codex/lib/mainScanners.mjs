// Scanners for HTTP route metadata, monolith WS frames, DO room KV keys, and core save hooks.

const MAIN_SAVE_EXACT = new Set([
  'src/systems/classicSave.js',
  'src/systems/cloudSaves.js',
  'src/systems/realmSaves.js',
  'src/net/realm/realmSaveCodec.js',
]);

/**
 * @param {any} node @param {Map<string, string>} [consts]
 * @param {(name: string) => string[] | undefined} [lists] a named array or Set's strings, for `...NAME`
 * @returns {string[]}
 */
function extractStringLiterals(node, consts, lists) {
  /** @type {string[]} */
  const out = [];
  if (!node || typeof node !== 'object') return out;
  if (node.type === 'Literal' && typeof node.value === 'string') {
    out.push(node.value);
    return out;
  }
  if (node.type === 'ArrayExpression') {
    for (const el of node.elements ?? []) {
      if (el?.type === 'Literal' && typeof el.value === 'string') {
        out.push(el.value);
      } else if (el?.type === 'Identifier' && consts?.has(el.name)) {
        out.push(/** @type {string} */ (consts.get(el.name)));
      } else if (el?.type === 'SpreadElement' && el.argument?.type === 'Identifier') {
        out.push(...(lists?.(el.argument.name) ?? []));
      } else if (
        el?.type === 'ArrayExpression' &&
        el.elements?.[0]?.type === 'Literal' &&
        typeof el.elements[0].value === 'string'
      ) {
        out.push(el.elements[0].value);
      }
    }
    return out;
  }
  if (node.type === 'NewExpression' && node.arguments?.length) {
    for (const arg of node.arguments) out.push(...extractStringLiterals(arg, consts, lists));
  }
  return out;
}

const FN_TYPES = new Set(['FunctionDeclaration', 'FunctionExpression', 'ArrowFunctionExpression']);

/** @param {any} n @param {(c: any) => void} fn */
function eachChild(n, fn) {
  for (const k of Object.keys(n)) {
    if (k === 'loc') continue;
    const v = n[k];
    if (Array.isArray(v)) {
      for (const c of v) if (c && typeof c.type === 'string') fn(c);
    } else if (v && typeof v.type === 'string') fn(v);
  }
}

/** @param {any} root @param {(n: any) => void} fn */
function walkOwn(root, fn) {
  const go = (/** @type {any} */ n) => {
    fn(n);
    eachChild(n, (c) => {
      if (!FN_TYPES.has(c.type)) go(c);
    });
  };
  go(root);
}

/** @param {any} node */
function listInit(node) {
  const frozen =
    node?.type === 'CallExpression' &&
    node.callee?.type === 'MemberExpression' &&
    node.callee.object?.name === 'Object' &&
    node.callee.property?.name === 'freeze';
  const init = frozen ? node.arguments?.[0] : node;
  const isList =
    init?.type === 'ArrayExpression' ||
    (init?.type === 'NewExpression' && init.callee?.name === 'Set' && init.arguments?.[0]?.type === 'ArrayExpression');
  return isList ? init : null;
}

/**
 * @param {Map<string, any>} byFile
 * @returns {(info: any, name: string) => { node: any, info: any } | undefined}
 */
export function moduleBindings(byFile) {
  /** @type {Map<string, { decls: Map<string, any>, imports: Map<string, any>, exported: Map<string, any> }>} */
  const tables = new Map();
  const tableOf = (/** @type {any} */ info) => {
    const known = tables.get(info.file);
    if (known) return known;
    const t = { decls: new Map(), imports: new Map(), exported: new Map() };
    tables.set(info.file, t);
    const target = new Map((info.staticImports ?? []).map((/** @type {any} */ s) => [s.specifier, s.resolved]));
    const nameOf = (/** @type {any} */ id) => id?.name ?? id?.value;
    for (const stmt of info.ast?.body ?? []) {
      const d = stmt.type === 'ExportNamedDeclaration' ? stmt.declaration : stmt;
      if (d?.type === 'VariableDeclaration') {
        for (const v of d.declarations) if (v.id?.type === 'Identifier' && v.init) t.decls.set(v.id.name, v.init);
      } else if (d?.type === 'FunctionDeclaration' && d.id) {
        t.decls.set(d.id.name, d);
      }
      if (stmt.type === 'ImportDeclaration') {
        const file = target.get(String(stmt.source.value));
        for (const sp of stmt.specifiers) {
          if (sp.type === 'ImportSpecifier' && file) t.imports.set(sp.local.name, { file, name: nameOf(sp.imported) });
        }
      } else if (stmt.type === 'ExportNamedDeclaration') {
        const file = stmt.source ? target.get(String(stmt.source.value)) : undefined;
        for (const sp of stmt.specifiers ?? []) {
          const local = nameOf(sp.local);
          t.exported.set(nameOf(sp.exported), stmt.source ? file && { file, name: local } : { local });
        }
      }
    }
    return t;
  };
  /** @type {(info: any, name: string, depth: number) => { node: any, info: any } | undefined} */
  const lookupExport = (info, name, depth) => {
    if (!info || depth > 8) return undefined;
    const t = tableOf(info);
    const e = t.exported.get(name);
    if (e?.local) return lookup(info, e.local, depth);
    if (e) return lookupExport(byFile.get(e.file), e.name, depth + 1);
    if (t.exported.has(name)) return undefined;
    return t.decls.has(name) ? { node: t.decls.get(name), info } : undefined;
  };
  /** @type {(info: any, name: string, depth?: number) => { node: any, info: any } | undefined} */
  const lookup = (info, name, depth = 0) => {
    if (!info?.ast || depth > 8) return undefined;
    const t = tableOf(info);
    if (t.decls.has(name)) return { node: t.decls.get(name), info };
    const imp = t.imports.get(name);
    return imp ? lookupExport(byFile.get(imp.file), imp.name, depth + 1) : undefined;
  };
  return lookup;
}

/**
 * @param {Map<string, any>} byFile
 * @returns {(info: any) => (name: string) => string[] | undefined}
 */
export function collectConstLists(byFile) {
  const bind = moduleBindings(byFile);
  /** @type {Map<any, string[] | undefined>} */
  const done = new Map();
  const stringIn = (/** @type {any} */ info, /** @type {string} */ name) => {
    const node = bind(info, name)?.node;
    return node?.type === 'Literal' && typeof node.value === 'string' ? node.value : undefined;
  };
  const constsIn = (/** @type {any} */ info) => {
    const m = new Map();
    return {
      has: (/** @type {string} */ n) => typeof (m.has(n) ? m.get(n) : m.set(n, stringIn(info, n)).get(n)) === 'string',
      get: (/** @type {string} */ n) => (m.has(n) ? m.get(n) : m.set(n, stringIn(info, n)).get(n)),
    };
  };
  /** @type {(info: any) => (name: string) => string[] | undefined} */
  const listsIn = (info) => (name) => {
    const hit = bind(info, name);
    const init = listInit(hit?.node);
    if (!hit || !init) return undefined;
    if (done.has(init)) return done.get(init);
    done.set(init, undefined);
    const list = extractStringLiterals(init, /** @type {any} */ (constsIn(hit.info)), listsIn(hit.info));
    done.set(init, list);
    return list;
  };
  return listsIn;
}

/** True when the statement leaves on every path through it (a return or throw). @param {any} s */
function exits(s) {
  if (!s) return false;
  if (s.type === 'ReturnStatement' || s.type === 'ThrowStatement') return true;
  if (s.type === 'BlockStatement') return s.body.some(exits);
  if (s.type === 'IfStatement') return exits(s.consequent) && exits(s.alternate);
  if (s.type === 'TryStatement') return exits(s.block) && (!s.handler || exits(s.handler.body));
  return false;
}

const ACCOUNT_SRC = 'server-account/src/';

/**
 * Collects `dispatched` (`/v1/` paths tested in `server-account/src`) and `preSession` paths answered before reading
 * the session. `found` is false when no `index.js` function reads the session.
 * @param {Map<string, any>} byFile @param {Map<string, string>} consts
 * @param {(info: any) => (name: string) => string[] | undefined} listsIn
 * @returns {{ found: boolean, preSession: Set<string>, dispatched: Set<string> }}
 */
export function scanAccountDispatch(byFile, consts, listsIn) {
  const preSession = new Set();
  const dispatched = new Set();
  const bind = moduleBindings(byFile);
  const isV1 = (/** @type {string} */ p) => p.startsWith('/v1/');
  const named = (/** @type {any} */ e) => {
    if (e?.type === 'Literal' && typeof e.value === 'string') return [e.value];
    if (e?.type === 'Identifier' && consts.has(e.name)) return [/** @type {string} */ (consts.get(e.name))];
    return [];
  };
  /** @type {(e: any, info: any, neg?: boolean, out?: string[]) => string[]} */
  const testPaths = (e, info, neg = false, out = []) => {
    if (!e) return out;
    if (e.type === 'UnaryExpression' && e.operator === '!') return testPaths(e.argument, info, !neg, out);
    if (e.type === 'LogicalExpression') {
      testPaths(e.left, info, neg, out);
      testPaths(e.right, info, neg, out);
    } else if (!neg && e.type === 'BinaryExpression' && e.operator === '===') {
      out.push(...[...named(e.left), ...named(e.right)].filter(isV1));
    } else if (
      !neg &&
      e.type === 'CallExpression' &&
      e.callee?.type === 'MemberExpression' &&
      ['has', 'includes'].includes(e.callee.property?.name)
    ) {
      const obj = e.callee.object;
      const list =
        obj?.type === 'Identifier' ? listsIn(info)(obj.name) : extractStringLiterals(obj, consts, listsIn(info));
      out.push(...(list ?? []).filter(isV1));
    }
    return out;
  };
  for (const info of byFile.values()) {
    if (!info.file.startsWith(ACCOUNT_SRC) || !info.ast) continue;
    const go = (/** @type {any} */ n) => {
      if (n.type === 'IfStatement') for (const p of testPaths(n.test, info)) dispatched.add(p);
      eachChild(n, go);
    };
    go(info.ast);
  }

  const fnOf = (/** @type {any} */ call, /** @type {any} */ info) => {
    if (call.callee?.type !== 'Identifier') return null;
    const hit = bind(info, call.callee.name);
    return hit && FN_TYPES.has(hit.node.type) ? { fn: hit.node, info: hit.info } : null;
  };
  const callsOf = (/** @type {any} */ root) => {
    /** @type {any[]} */
    const out = [];
    walkOwn(root, (n) => {
      if (n.type === 'CallExpression') out.push(n);
    });
    return out;
  };
  /** @type {Map<any, boolean>} */
  const reachMemo = new Map();
  /** @type {(call: any, info: any) => boolean} */
  const readsSession = (call, info) => {
    if (call.callee?.type === 'Identifier' && call.callee.name === 'resolveSession') return true;
    const target = fnOf(call, info);
    if (!target) return false;
    if (reachMemo.has(target.fn)) return /** @type {boolean} */ (reachMemo.get(target.fn));
    reachMemo.set(target.fn, false);
    const hit = callsOf(target.fn.body).some((c) => readsSession(c, target.info));
    reachMemo.set(target.fn, hit);
    return hit;
  };
  /** @type {Map<any, Set<string>>} */
  const helperMemo = new Map();
  /** @type {(fn: any, info: any) => Set<string>} */
  const helperPaths = (fn, info) => {
    const known = helperMemo.get(fn);
    if (known) return known;
    const out = new Set();
    helperMemo.set(fn, out);
    walkOwn(fn.body, (n) => {
      if (n.type === 'IfStatement') for (const p of testPaths(n.test, info)) out.add(p);
      if (n.type === 'CallExpression') {
        const target = fnOf(n, info);
        if (target) for (const p of helperPaths(target.fn, target.info)) out.add(p);
      }
    });
    return out;
  };

  const index = byFile.get(`${ACCOUNT_SRC}index.js`);
  const refusal = (/** @type {any} */ s) => {
    const r = s.type === 'BlockStatement' && s.body.length === 1 ? s.body[0] : s;
    return r.type === 'ReturnStatement' && r.argument?.type === 'CallExpression' && r.argument.callee?.name === 'no';
  };
  /** @type {any[]} */
  const fns = [];
  if (index?.ast) {
    const go = (/** @type {any} */ n) => {
      if (FN_TYPES.has(n.type) && n.body?.type === 'BlockStatement') fns.push(n);
      eachChild(n, go);
    };
    go(index.ast);
  }
  let found = false;
  for (const fn of fns) {
    /** @type {any[]} */
    const steps = [];
    const flatten = (/** @type {any} */ s) => {
      if (s.type === 'BlockStatement') s.body.forEach(flatten);
      else if (s.type === 'TryStatement') flatten(s.block);
      else steps.push(s);
    };
    flatten(fn.body);
    const at = steps.findIndex((s) =>
      callsOf(s.type === 'IfStatement' ? s.test : s).some((c) => readsSession(c, index)),
    );
    if (at < 0) continue;
    found = true;
    for (const step of steps.slice(0, at)) {
      walkOwn(step, (n) => {
        if (n.type === 'IfStatement' && exits(n.consequent) && !refusal(n.consequent)) {
          for (const p of testPaths(n.test, index)) preSession.add(p);
        }
        if (n.type === 'CallExpression') {
          const target = fnOf(n, index);
          if (target) for (const p of helperPaths(target.fn, target.info)) preSession.add(p);
        }
      });
    }
  }
  return { found, preSession, dispatched };
}

/**
 * @param {any} serviceInfo @param {Map<string, string>} [consts]
 * @param {(name: string) => string[] | undefined} [lists]
 */
export function classifyAccountRoutes(serviceInfo, consts, lists) {
  const listedRoutes = new Set();
  const openRoutes = new Set();
  const patreonOpenRoutes = new Set();
  const safeOpenRoutes = new Set();
  const staffRoutes = new Set();
  const replicaRoutes = new Set();
  const primaryFirstRoutes = new Set();
  const anyReplicaRoutes = new Set();

  if (!serviceInfo) {
    return {
      listedRoutes,
      openRoutes,
      patreonOpenRoutes,
      safeOpenRoutes,
      staffRoutes,
      replicaRoutes,
      primaryFirstRoutes,
      anyReplicaRoutes,
    };
  }

  /** @type {Record<string, Set<string>>} */
  const targets = {
    ROUTES: listedRoutes,
    METRIC_READ_ROUTES: listedRoutes,
    METRIC_ROUTES: listedRoutes,
    OPEN_ROUTES: openRoutes,
    PATREON_OPEN_ROUTES: patreonOpenRoutes,
    SAFE_OPEN_ROUTES: safeOpenRoutes,
    REPLICA_ROUTES: replicaRoutes,
    PRIMARY_FIRST_ROUTES: primaryFirstRoutes,
    ANY_REPLICA_ROUTES: anyReplicaRoutes,
  };

  if (serviceInfo.ast) {
    for (const stmt of serviceInfo.ast.body) {
      const decl = stmt.type === 'ExportNamedDeclaration' ? stmt.declaration : stmt;
      if (decl?.type !== 'VariableDeclaration') continue;
      for (const d of decl.declarations) {
        if (d.id?.type !== 'Identifier') continue;
        const set = targets[d.id.name];
        if (!set) continue;
        for (const lit of extractStringLiterals(d.init, consts, lists)) {
          if (lit.startsWith('/v1/') && !lit.endsWith('/') && !lit.endsWith('-')) set.add(lit);
        }
      }
    }
  }

  for (const r of listedRoutes) {
    if (r.startsWith('/v1/staff/') && r !== '/v1/staff/net-feed') staffRoutes.add(r);
  }

  return {
    listedRoutes,
    openRoutes,
    patreonOpenRoutes,
    safeOpenRoutes,
    staffRoutes,
    replicaRoutes,
    primaryFirstRoutes,
    anyReplicaRoutes,
  };
}

/**
 * @param {any} graph
 * @param {(info: any, frameType: string) => string[]} findFrameRefs
 */
export function scanMainWsFrames(graph, findFrameRefs) {
  const srvInfo = graph.byFile.get('server/src/index.js');
  if (!srvInfo) return [];

  const seen = new Map();
  const hostFiles = [
    srvInfo,
    ...[...graph.byFile.values()]
      .filter(
        (info) => info !== srvInfo && (info.file.startsWith('server/src/') || info.file.startsWith('game-server/src/')),
      )
      .sort((a, b) => (a.file < b.file ? -1 : 1)),
  ];

  for (const info of hostFiles) {
    const lines = info.src.split('\n');
    for (let i = 0; i < lines.length; i++) {
      const raw = lines[i];
      const trimmed = raw.trim();
      if (!trimmed || trimmed.startsWith('//') || trimmed.startsWith('*') || trimmed.startsWith('/*')) continue;

      for (const match of raw.matchAll(/\bm\.t\s*===\s*'([a-z0-9_]+)'/g)) {
        const frame = match[1];
        const isControlFlow = /^\s*(?:else\s+)?if\s*\(/.test(raw) || /^\s*const\s+posed\s*=/.test(raw);
        if (!isControlFlow) continue;

        const delegated = /return\s+this\.([A-Za-z0-9_]+)\s*\(/.exec(raw);
        const handler = delegated ? delegated[1] : info === srvInfo ? 'inline:_message' : `inline:${info.file}`;
        if (!seen.has(frame)) {
          seen.set(frame, { frame, handler, file: info.file, line: i + 1 });
        }
      }
    }
  }

  const wireInfo = graph.byFile.get('src/net/wire.js');
  if (wireInfo) {
    const wireLines = wireInfo.src.split('\n');
    const pcIdx = wireLines.findIndex((l) => l.includes('export function parseClient'));
    if (pcIdx !== -1) {
      for (let i = pcIdx; i < Math.min(wireLines.length, pcIdx + 500); i++) {
        const line = wireLines[i];
        if (line.trim().startsWith('//') || line.trim().startsWith('*')) continue;
        for (const m of line.matchAll(/\b(?:t|m\.t)\s*===\s*'([a-z0-9_]+)'|\bcase\s*'([a-z0-9_]+)':/g)) {
          const frame = m[1] || m[2];
          if (frame && !seen.has(frame)) {
            seen.set(frame, { frame, handler: 'wire-only', file: null, line: null });
          }
        }
      }
    }
  }

  const onlineInfo = graph.byFile.get('src/net/online.js');
  const onlineWorldInfo = graph.byFile.get('src/net/onlineWorld.js');
  const onlineDirInfos = [];
  for (const info of graph.byFile.values()) {
    if (info.file.startsWith('src/systems/online/') || info.file.startsWith('src/net/onlineFrames/'))
      onlineDirInfos.push(info);
  }

  return [...seen.values()].map(({ frame, handler, file, line }) => {
    const clientRefs = [
      ...findFrameRefs(onlineInfo, frame),
      ...findFrameRefs(onlineWorldInfo, frame),
      ...onlineDirInfos.flatMap((inf) => findFrameRefs(inf, frame)),
    ].slice(0, 8);
    return {
      frame,
      handler,
      server: line ? `${file}:${line}` : null,
      inFramesMap: false,
      wireRefs: findFrameRefs(wireInfo, frame),
      clientRefs,
    };
  });
}

/** @param {any} srvInfo */
export function scanMainRoomKeys(srvInfo) {
  if (!srvInfo) return [];
  const file = srvInfo.file;
  const out = [];
  const seen = new Set();
  const addKey = (name, kind, pattern, line) => {
    const sig = `${name}\0${pattern}`;
    if (seen.has(sig)) return;
    seen.add(sig);
    out.push({ name, kind, pattern, file, line });
  };

  if (srvInfo.ast) {
    for (const stmt of srvInfo.ast.body) {
      const decl = stmt.type === 'ExportNamedDeclaration' ? stmt.declaration : stmt;
      if (decl?.type !== 'VariableDeclaration') continue;
      for (const d of decl.declarations) {
        if (d.id?.type !== 'Identifier') continue;
        const name = d.id.name;
        const line = d.loc?.start.line ?? 1;
        const looksLikeKeyConst = /(?:KEY|META|PREFIX|WORDS)$/.test(name) || /(?:Key|KeyOf)$/.test(name);
        if (!looksLikeKeyConst) continue;
        if (d.init?.type === 'Literal' && typeof d.init.value === 'string') {
          addKey(name, 'constant', d.init.value, line);
        } else if (d.init?.type === 'ArrowFunctionExpression' && d.init.body?.type === 'TemplateLiteral') {
          const pattern = d.init.body.quasis.map((q) => q.value.cooked).join('${id}');
          addKey(name, 'keyBuilder', pattern, line);
        }
      }
    }
  }

  const lines = srvInfo.src.split('\n');
  for (let i = 0; i < lines.length; i++) {
    const lineText = lines[i];
    const trimmed = lineText.trim();
    if (!trimmed || trimmed.startsWith('//') || trimmed.startsWith('*') || trimmed.startsWith('/*')) continue;
    for (const m of lineText.matchAll(
      /(?:this\.state\.storage\.(?:get|put|delete|list)|this\._keysOf)\s*\(([^)]+)\)/g,
    )) {
      const arg = m[1];
      for (const lit of arg.matchAll(/'([a-zA-Z0-9_:.-]+)'/g)) {
        const val = lit[1];
        if (!val || val === 'prefix') continue;
        const kind = val.endsWith(':') ? 'prefixLiteral' : 'storageLiteral';
        addKey(val, kind, val, i + 1);
      }
    }
  }

  return out;
}

/** @param {any} graph */
export function scanCoreSaveHooks(graph) {
  const out = [];
  for (const info of graph.byFile.values()) {
    if (!info.file.startsWith('src/systems/save/') && !MAIN_SAVE_EXACT.has(info.file)) continue;
    for (const exp of info.exports) {
      if (exp.kind === 'function') {
        out.push({
          kind: 'worldOrPlayerSave',
          name: exp.name,
          file: info.file,
          line: exp.line,
        });
      }
    }
  }
  return out;
}
