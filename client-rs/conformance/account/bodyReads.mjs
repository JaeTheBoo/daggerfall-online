// The keys each account route's handler reads off its JSON body, found in the service's source (server-account/src).
//
// A route's handler is the code its path literal guards in index.js: an `if (path === '/v1/...')` block, or the
// function a dispatch table keys by the path. In it, every `body.key`, `body?.key`, `body['key']` and
// `const { key } = body` is a read; a call that hands `body` on is followed into the function it calls (resolved
// through the calling file's own declarations and imports), at the argument's place. A spread, `Object.keys`, `JSON.stringify` or a computed key
// reads the body whole. The fixture joins this with the reads it watched at run time (account.fixture.mjs).
import { readFileSync, readdirSync, statSync } from 'node:fs';
import { dirname, join } from 'node:path';
import { parse } from 'acorn';

const DEPTH_MAX = 6;
/** The longest list of paths read as one dispatch's (`SET.has(path)`); a longer one is a registry of routes. */
const DISPATCH_LIST_MAX = 16;
const WHOLE_CALLS = new Set(['Object.keys', 'Object.values', 'Object.entries', 'Object.assign', 'JSON.stringify', 'structuredClone']);

const filesOf = (dir) => readdirSync(dir).flatMap((n) => {
  const p = join(dir, n);
  return statSync(p).isDirectory() ? filesOf(p) : p.endsWith('.js') ? [p] : [];
});

/** Every child node of `node`. */
function* children(node) {
  for (const k of Object.keys(node)) {
    if (k === 'type' || k === 'start' || k === 'end' || k === 'loc') continue;
    const v = node[k];
    if (Array.isArray(v)) { for (const c of v) if (c && typeof c.type === 'string') yield c; }
    else if (v && typeof v.type === 'string') yield v;
  }
}
/** `await readBody(...)`: the body itself, read where it is used. */
const freshBody = (n) => n?.type === 'AwaitExpression' && n.argument.type === 'CallExpression' && n.argument.callee.type === 'Identifier'
  && n.argument.callee.name === 'readBody';
/** The text a node stands for: a string literal's, or a string constant's by its name. */
const textOf = (service, n) => n?.type === 'Literal' && typeof n.value === 'string' ? n.value
  : n?.type === 'Identifier' ? service.strings.get(n.name) ?? null : null;
const isFn = (n) => n.type === 'FunctionDeclaration' || n.type === 'FunctionExpression' || n.type === 'ArrowFunctionExpression';
const nameOf = (callee) => callee.type === 'Identifier' ? callee.name
  : callee.type === 'MemberExpression' && !callee.computed ? callee.property.name : null;
const fullName = (callee) => callee.type === 'MemberExpression' && !callee.computed && callee.object.type === 'Identifier'
  ? `${callee.object.name}.${callee.property.name}` : null;

/** The service parsed, with every module it imports (the shared laws in src/): each file's functions by name
 *  (declarations, `const f = () => ...`, object methods), its imports and re-exports, and every string constant's text. */
export function serviceOf(srcDir) {
  const strings = new Map();
  const programs = new Map();
  const queue = filesOf(srcDir);
  while (queue.length) {
    const file = queue.pop();
    if (programs.has(file)) continue;
    let text, ast;
    try { text = readFileSync(file, 'utf8'); ast = parse(text, { ecmaVersion: 'latest', sourceType: 'module' }); } catch { continue; }
    const decls = new Map();
    const imports = new Map();   // local name -> { from, name } ('*' a namespace)
    const reexports = [];        // { from, name, as } ('*' every name)
    const renames = new Map();   // `export { local as name }`: name -> local
    const add = (name, fn) => { fn.file = file; if (!decls.has(name)) decls.set(name, []); decls.get(name).push(fn); };
    programs.set(file, { ast, text, decls, imports, reexports, renames });
    for (const st of ast.body) {
      const src = st.source?.value;
      const from = typeof src === 'string' && src.startsWith('.') && src.endsWith('.js') ? join(dirname(file), src) : null;
      if (from) queue.push(from);
      if (st.type === 'ImportDeclaration' && from) {
        for (const sp of st.specifiers) {
          imports.set(sp.local.name, { from, name: sp.type === 'ImportNamespaceSpecifier' ? '*' : sp.type === 'ImportDefaultSpecifier' ? 'default' : sp.imported.name ?? sp.imported.value });
        }
      }
      if (st.type === 'ExportAllDeclaration' && from) reexports.push({ from, name: '*', as: '*' });
      if (st.type === 'ExportNamedDeclaration' && !st.declaration) {
        for (const sp of st.specifiers) {
          const local = sp.local.name ?? sp.local.value;
          const as = sp.exported.name ?? sp.exported.value;
          if (from) reexports.push({ from, name: local, as });
          else renames.set(as, local);
        }
      }
    }
    (function walk(n) {
      if (n.type === 'FunctionDeclaration' && n.id) add(n.id.name, n);
      if (n.type === 'VariableDeclarator' && n.id.type === 'Identifier' && n.init?.type === 'Literal' && typeof n.init.value === 'string')
        strings.set(n.id.name, n.init.value);
      if (n.type === 'VariableDeclarator' && n.id.type === 'Identifier' && n.init && isFn(n.init)) add(n.id.name, n.init);
      if ((n.type === 'Property' || n.type === 'MethodDefinition') && !n.computed && n.key.type === 'Identifier' && n.value && isFn(n.value)) add(n.key.name, n.value);
      for (const c of children(n)) walk(c);
    })(ast);
  }
  return { programs, strings };
}

/** The functions file `file` exports as `name`, through its renames and re-exports. */
function exported(service, file, name, seen = new Set()) {
  const key = `${file}#${name}`;
  const p = service.programs.get(file);
  if (!p || seen.has(key)) return [];
  seen.add(key);
  const local = p.renames.get(name) ?? name;
  if (p.decls.has(local)) return p.decls.get(local);
  if (p.imports.has(local)) { const im = p.imports.get(local); return im.name === '*' ? [] : exported(service, im.from, im.name, seen); }
  return p.reexports.filter((r) => r.as === name || r.as === '*').flatMap((r) => exported(service, r.from, r.as === '*' ? name : r.name, seen));
}

/** The functions a call in `file` reaches: a name the file declares or imports, or `ns.f` of a namespace import. */
function callees(service, file, callee) {
  const p = service.programs.get(file);
  if (!p) return [];
  if (callee.type === 'Identifier') {
    if (p.decls.has(callee.name)) return p.decls.get(callee.name);
    const im = p.imports.get(callee.name);
    return im && im.name !== '*' ? exported(service, im.from, im.name) : [];
  }
  if (callee.type === 'MemberExpression' && !callee.computed && callee.object.type === 'Identifier') {
    const im = p.imports.get(callee.object.name);
    if (im?.name === '*') return exported(service, im.from, callee.property.name);
  }
  return [];
}

/** Whether `param` comes back out of `fn`, itself or spread into a copy (`({ ...body, deltas: {} })`), on some return. */
function returnsParam(fn, param) {
  const isIt = (e) => !!e && ((e.type === 'Identifier' && e.name === param)
    || (e.type === 'ObjectExpression' && e.properties.some((p) => p.type === 'SpreadElement' && p.argument.type === 'Identifier' && p.argument.name === param))
    || (e.type === 'ConditionalExpression' && (isIt(e.consequent) || isIt(e.alternate)))
    || (e.type === 'LogicalExpression' && (isIt(e.left) || isIt(e.right))));
  if (fn.body.type !== 'BlockStatement') return isIt(fn.body);
  let hit = false;
  (function walk(n) {
    if (n !== fn.body && isFn(n)) return;
    if (n.type === 'ReturnStatement' && isIt(n.argument)) hit = true;
    for (const c of children(n)) walk(c);
  })(fn.body);
  return hit;
}

/** Whether call `n` hands back a body-like argument (`rollClaimOf(env, body)`): its value is the body too. */
function passesOn(service, file, n, bodyLike) {
  return n.arguments.some((a, i) => bodyLike(a) && callees(service, file, n.callee).some((fn) => {
    const p = fn.params[i]?.type === 'AssignmentPattern' ? fn.params[i].left : fn.params[i];
    return p?.type === 'Identifier' && returnsParam(fn, p.name);
  }));
}

/**
 * The reads of the values named `names` inside `node`: `{ keys, whole }`. `memo` holds each function and argument place
 * already followed, so a call that recurs ends.
 */
function readsIn(service, file, node, names, depth, memo, out, route) {
  const named = (n) => (n && n.type === 'Identifier' && names.has(n.name)) || freshBody(n);
  // `body ?? {}`, `body || {}` and `(body)` stand for the body too
  const bodyLike = (n) => named(n) || (n?.type === 'LogicalExpression' && named(n.left)) || (n?.type === 'ChainExpression' && bodyLike(n.expression))
    || (n?.type === 'CallExpression' && passesOn(service, file, n, bodyLike));
  const pattern = (p) => {
    for (const prop of p.properties) {
      if (prop.type === 'RestElement') out.whole = true;
      else if (!prop.computed && prop.key.type === 'Identifier') out.keys.add(prop.key.name);
      else if (prop.key.type === 'Literal') out.keys.add(String(prop.key.value));
      else out.whole = true;
    }
  };
  // a test that names another route's path and not this one guards that route's part, never this one's
  const names_ = (t, v) => testNames(t, (m) => { const x = textOf(service, m); return x !== null && v(x); });
  const otherRoute = (t) => names_(t, (x) => route.others.has(x)) && !names_(t, (x) => x === route.path);
  // `if (path === THIS) { ... return }`: what follows it in its block is not this route's
  const isThis = (t) => (t.type === 'BinaryExpression' && t.operator === '===' && (textOf(service, t.left) === route.path || textOf(service, t.right) === route.path))
    || (t.type === 'LogicalExpression' && t.operator === '||' && (isThis(t.left) || isThis(t.right)));
  const returns = (c) => c.type === 'ReturnStatement' || (c.type === 'BlockStatement' && c.body.at(-1)?.type === 'ReturnStatement');
  (function walk(n, parent) {
    if ((n.type === 'IfStatement' || n.type === 'ConditionalExpression') && otherRoute(n.test)) {
      walk(n.test, n);
      if (n.alternate) walk(n.alternate, n);
      return;
    }
    // `path === THIS ? a : b`: this route never takes `b`
    if ((n.type === 'IfStatement' || n.type === 'ConditionalExpression') && isThis(n.test)) {
      walk(n.test, n);
      walk(n.consequent, n);
      return;
    }
    if (n.type === 'Property' && n.key?.type === 'Literal' && route.others.has(n.key.value)) return;
    if (n.type === 'BlockStatement' || n.type === 'Program') {
      for (const st of n.body) {
        walk(st, n);
        if (st.type === 'IfStatement' && !st.alternate && isThis(st.test) && returns(st.consequent)) break;
      }
      return;
    }
    if (n.type === 'MemberExpression' && bodyLike(n.object)) {
      if (!n.computed) out.keys.add(n.property.name);
      else if (n.property.type === 'Literal') out.keys.add(String(n.property.value));
      else out.whole = true;
    }
    if (n.type === 'VariableDeclarator' && n.init && (bodyLike(n.init) || (n.init.type === 'AwaitExpression' && bodyLike(n.init.argument)))) {
      if (n.id.type === 'ObjectPattern') pattern(n.id);
      else if (n.id.type === 'Identifier') names.add(n.id.name);   // an alias
    }
    if (n.type === 'SpreadElement' && bodyLike(n.argument)) out.whole = true;
    if (n.type === 'ForInStatement' && bodyLike(n.right)) out.whole = true;
    if (n.type === 'CallExpression' || n.type === 'NewExpression') {
      const full = fullName(n.callee);
      // a call handed the body's reader (`{ readBody: () => readBody(request) }`) reads the body where it calls it
      const hands = n.arguments.some((a) => a.type === 'ObjectExpression' && a.properties.some((p) => p.type === 'Property' && !p.computed && p.key.name === 'readBody'));
      if (hands && depth < DEPTH_MAX) {
        for (const fn of callees(service, file, n.callee)) {
          if (memo.has(`${fn.file}:${fn.start}:reader`)) continue;
          memo.add(`${fn.file}:${fn.start}:reader`);
          readsIn(service, fn.file, fn.body, new Set(), depth + 1, memo, out, route);
        }
      }
      n.arguments.forEach((a, i) => {
        if (!bodyLike(a)) return;
        if (full && WHOLE_CALLS.has(full)) { out.whole = true; return; }
        if (depth >= DEPTH_MAX) return;
        for (const fn of callees(service, file, n.callee)) {
          const key = `${fn.file}:${fn.start}:${i}`;
          if (memo.has(key)) continue;
          memo.add(key);
          let p = fn.params[i];
          if (p?.type === 'AssignmentPattern') p = p.left;
          if (!p) continue;
          if (p.type === 'ObjectPattern') pattern(p);
          else if (p.type === 'Identifier') readsIn(service, fn.file, fn.body, new Set([p.name]), depth + 1, memo, out, route);
          else if (p.type === 'RestElement') out.whole = true;
        }
      });
    }
    // a nested function that names its own `body` is another value
    if (n !== node && isFn(n) && n.params.some((p) => p.type === 'Identifier' && names.has(p.name))) return;
    for (const c of children(n)) walk(c, n);
  })(node, null);
  return out;
}

const testNames = (t, lit) => {
  let hit = false;
  (function walk(n) { if (lit(n)) hit = true; for (const c of children(n)) walk(c); })(t);
  return hit;
};

/** The nodes a path literal guards in `root`: each `if` and `?:` whose test names it, and the function a table keys by it. */
function guarded(root, path) {
  const found = [];
  const lit = (n) => n?.type === 'Literal' && n.value === path;
  (function walk(n) {
    if ((n.type === 'IfStatement' || n.type === 'ConditionalExpression') && testNames(n.test, lit)) found.push(n.consequent);
    if (n.type === 'Property' && lit(n.key)) found.push(n.value);
    for (const c of children(n)) walk(c);
  })(root);
  return found;
}

/**
 * The innermost `if` whose test lets `path` in without naming it: `path.startsWith(prefix)`, `SET.has(path)` or
 * `LIST.includes(path)` with a list of literals that holds it (`{ rest: null }`: a path no guard names falls through
 * to its consequent), or `if (p)` with `p` a parse of the path (`rest`: the word its own tests name the path by).
 */
function enclosing(service, file, ast, path) {
  // the service's string constants, and its short lists of them: a dispatch's own, never the registry of every route
  const { strings } = service;
  const lists = new Map();
  for (const { ast: program } of service.programs.values()) {
    (function walk(n) {
      if (n.type === 'VariableDeclarator' && n.id.type === 'Identifier' && n.init) {
        let init = n.init;
        if (init.type === 'CallExpression' && fullName(init.callee) === 'Object.freeze') init = init.arguments[0];
        if (init?.type === 'NewExpression' && init.callee.name === 'Set') init = init.arguments[0];
        if (init?.type === 'ArrayExpression' && init.elements.length <= DISPATCH_LIST_MAX) lists.set(n.id.name, init.elements);
      }
      for (const c of children(n)) walk(c);
    })(program);
  }
  const sets = new Map([...lists].map(([name, els]) => [name, els.map((e) => (e?.type === 'Literal' ? e.value : e?.type === 'Identifier' ? strings.get(e.name) : null))]));
  // `const p = parseOf(path)` where parseOf tests the path's prefix: `if (p)` lets the path in, and its tests name
  // the path's rest (`'submit'` for `/v1/poi/submit`)
  const parsed = new Map();
  (function walk(n) {
    if (n.type === 'VariableDeclarator' && n.id.type === 'Identifier' && n.init?.type === 'CallExpression'
      && n.init.arguments.some((a) => a.type === 'Identifier' && a.name === 'path')) {
      for (const fn of callees(service, file, n.init.callee)) {
        testNames(fn.body, (m) => {
          const prefix = m.type === 'Literal' && typeof m.value === 'string' && m.value.endsWith('/') && m.value.startsWith('/v1/') ? m.value : null;
          if (prefix && path.startsWith(prefix)) parsed.set(n.id.name, path.slice(prefix.length).split('/')[0]);
          return false;
        });
      }
    }
    for (const c of children(n)) walk(c);
  })(ast);
  const lets = (t) => testNames(t, (n) => n.type === 'CallExpression' && n.callee.type === 'MemberExpression' && !n.callee.computed
    && ((n.callee.property.name === 'startsWith' && n.arguments[0]?.type === 'Literal' && typeof n.arguments[0].value === 'string'
      && path.startsWith(n.arguments[0].value))
      || ((n.callee.property.name === 'has' || n.callee.property.name === 'includes') && n.callee.object.type === 'Identifier'
        && sets.get(n.callee.object.name)?.includes(path))));
  let best = null;
  (function walk(n) {
    if (n.type === 'IfStatement') {
      if (lets(n.test)) best = { block: n.consequent, rest: null };   // a later find lies inside the earlier one
      else if (n.test.type === 'Identifier' && parsed.has(n.test.name)) best = { block: n.consequent, rest: parsed.get(n.test.name) };
    }
    for (const c of children(n)) walk(c);
  })(ast);
  return best;
}

/**
 * The keys route `path`'s handler reads off its body, or null where the source names the path in no guard and lets it
 * through none (a path with a parameter, matched by a pattern). `paths` is every route's path: wherever the code it
 * reaches tests the path, the parts other paths guard are not its. The body is `body`, or any name given
 * `await readBody(...)`.
 */
export function bodyReadsOf(service, indexFile, path, paths) {
  const { ast } = service.programs.get(indexFile);
  let guards = guarded(ast, path);
  if (!guards.length) {
    const found = enclosing(service, indexFile, ast, path);
    if (!found) return null;
    guards = found.rest !== null ? guarded(found.block, found.rest) : [found.block];
    if (!guards.length) return null;
  }
  const route = { path, others: new Set(paths.filter((p) => p !== path)) };
  const out = { keys: new Set(), whole: false };
  const memo = new Set();
  for (const at of guards) {
    const names = new Set(['body']);
    (function walk(n) {
      if (n.type === 'VariableDeclarator' && n.id.type === 'Identifier' && n.init?.type === 'AwaitExpression'
        && n.init.argument.type === 'CallExpression' && nameOf(n.init.argument.callee) === 'readBody') names.add(n.id.name);
      for (const c of children(n)) walk(c);
    })(at);
    readsIn(service, indexFile, at, names, 0, memo, out, route);
  }
  return { keys: [...out.keys].sort(), whole: out.whole };
}
