// Writes crates/dfo-net/src/account_routes.rs (a builder for every route in fixtures/account/routes.json) and
// crates/dfo-net/src/account/refusals.rs (the English refusal table), off the JS itself: each route's JS function is
// found by its name, its body expression parsed (acorn) and written as Rust over account/jsops.rs, one JS operation
// for one call there. A shape this cannot read stops the run, so nothing is guessed. The few routes whose JS does
// work the writer cannot (a save's slot read off storage, a hash, a timer's beat) are written by hand below (MANUAL).
// net.account2.mjs imports `analyze` to drive the same functions with the same parameter lists.
import { readFileSync, writeFileSync } from 'node:fs';
import { fileURLToPath, pathToFileURL } from 'node:url';
import { dirname, join, resolve } from 'node:path';
import * as acorn from 'acorn';
import { spawnSync } from 'node:child_process';

const here = dirname(fileURLToPath(import.meta.url));
const root = join(here, '..', '..');
const CRATE = join(here, '..', 'crates', 'dfo-net', 'src');

// ── THE SOURCES: each file the routes' JS functions live in, parsed once ──
const parsed = new Map();
function parseFile(rel) {
  if (parsed.has(rel)) return parsed.get(rel);
  const text = readFileSync(join(root, rel), 'utf8');
  const ast = acorn.parse(text, { ecmaVersion: 'latest', sourceType: 'module', locations: true });
  const tops = new Map();   // a top-level function or const by name
  const imports = new Map();   // an imported name -> its module's path
  for (const st of ast.body) {
    const d = st.type === 'ExportNamedDeclaration' ? st.declaration : st;
    if (st.type === 'ImportDeclaration') for (const s of st.specifiers) imports.set(s.local.name, resolve(dirname(join(root, rel)), st.source.value));
    if (!d) continue;
    if (d.type === 'FunctionDeclaration') tops.set(d.id.name, d);
    if (d.type === 'VariableDeclaration') for (const v of d.declarations) if (v.id.type === 'Identifier' && v.init) tops.set(v.id.name, v.init);
  }
  const f = { rel, text, ast, tops, imports };
  parsed.set(rel, f);
  return f;
}

const fail = (msg, node, file) => { throw new Error(`net.account2.gen: ${msg}${node ? ` at ${file?.rel ?? '?'}:${node.loc?.start.line}` : ''}`); };
const src = (file, node) => file.text.slice(node.start, node.end);

// ── CONSTANTS: a free name the body reads is the module's own constant, evaluated in Node ──
const modCache = new Map();
async function constOf(file, name) {
  const where = file.imports.get(name) ?? join(root, file.rel);
  if (!modCache.has(where)) modCache.set(where, await import(pathToFileURL(where).href));
  const v = modCache.get(where)[name];
  if (v === undefined) fail(`constant ${name} is not exported by ${where}`);
  return v;
}

const RUST_KEYWORDS = new Set(['as', 'type', 'ref', 'move', 'in', 'loop', 'match', 'use', 'where', 'box', 'final', 'fn', 'mod', 'self', 'struct', 'trait', 'impl', 'pub', 'let', 'mut', 'const', 'static', 'crate', 'super', 'enum', 'extern', 'priv', 'macro', 'yield', 'async', 'await', 'dyn', 'abstract', 'become', 'do', 'override', 'typeof', 'unsized', 'virtual', 'try', 'gen', 'break', 'continue', 'else', 'false', 'true', 'for', 'if', 'return', 'while', 'unsafe']);
const snake = (s) => {
  const out = s.replace(/[.]/g, '_').replace(/([a-z0-9])([A-Z])/g, '$1_$2').replace(/([A-Z])([A-Z][a-z])/g, '$1_$2').toLowerCase();
  return RUST_KEYWORDS.has(out) ? `${out}_` : out;
};
const rstr = (s) => JSON.stringify(s);   // a Rust string literal: JSON's escapes are Rust's for these
const jsonLit = (v) => `lit(serde_json::json!(${JSON.stringify(v)}))`;

// ── THE WRITER: one JS expression to one Rust expression of type J (Option<Value>), `?` where the JS throws ──
class Writer {
  constructor(file) { this.file = file; this.n = 0; this.consts = []; }
  fresh(base = 't') { this.n += 1; return `${base}${this.n}`; }
  async ex(node, env) {
    const f = this.file;
    switch (node.type) {
      case 'Identifier': {
        if (node.name === 'undefined') return 'None';
        if (env.has(node.name)) { const b = env.get(node.name); if (b === IO) fail(`the session's io read as a value`, node, f); return `${b}.clone()`; }
        const local = f.tops.get(node.name);
        if (local && (local.type === 'ArrowFunctionExpression' || local.type === 'FunctionDeclaration')) fail(`function ${node.name} read as a value`, node, f);
        return jsonLit(await constOf(f, node.name));
      }
      case 'Literal':
        if (node.regex) fail('a regex', node, f);
        return jsonLit(node.value);
      case 'TemplateLiteral': {
        const v = this.fresh('s');
        let out = `{ let mut ${v} = String::new();`;
        for (let i = 0; i < node.quasis.length; i++) {
          if (node.quasis[i].value.cooked) out += ` ${v}.push_str(${rstr(node.quasis[i].value.cooked)});`;
          if (i < node.expressions.length) out += ` ${v}.push_str(&js_string(&${await this.ex(node.expressions[i], env)}));`;
        }
        return `${out} lit(Value::String(${v})) }`;
      }
      case 'ObjectExpression': {
        if (!node.properties.length) return 'Obj::new().done()';
        const o = this.fresh('o');
        let out = `{ let mut ${o} = Obj::new();`;
        for (const p of node.properties) {
          if (p.type === 'SpreadElement') { out += ` ${o}.spread(&${await this.ex(p.argument, env)});`; continue; }
          if (p.computed || p.kind !== 'init' || p.method) fail('an object property this writer cannot read', p, f);
          const key = p.key.type === 'Identifier' ? p.key.name : String(p.key.value);
          out += ` ${o}.put(${rstr(key)}, ${await this.ex(p.value, env)});`;
        }
        return `${out} ${o}.done() }`;
      }
      case 'ArrayExpression': {
        const a = this.fresh('a');
        let out = `{ let mut ${a}: Vec<Value> = Vec::new();`;
        for (const e of node.elements) {
          if (!e) fail('an array hole', node, f);
          if (e.type === 'SpreadElement') out += ` ${a}.extend(spread_arr(&${await this.ex(e.argument, env)})?);`;
          else out += ` ${a}.push(${await this.ex(e, env)}.unwrap_or(Value::Null));`;
        }
        return `${out} arr(${a}) }`;
      }
      case 'ConditionalExpression':
        return `if ${await this.test(node.test, env)} { ${await this.ex(node.consequent, env)} } else { ${await this.ex(node.alternate, env)} }`;
      case 'LogicalExpression': {
        const a = await this.ex(node.left, env), b = await this.ex(node.right, env);
        if (node.operator === '??') return `coalesce(${a}, ${b})`;
        if (node.operator === '||') return `or(${a}, ${b})`;
        const l = this.fresh('l');
        return `{ let ${l} = ${a}; if truthy(&${l}) { ${b} } else { ${l} } }`;
      }
      case 'UnaryExpression':
        if (node.operator === '!') return `bool_of(${await this.test(node, env)})`;
        if (node.operator === '-' && node.argument.type === 'Literal') return jsonLit(-node.argument.value);
        return fail(`unary ${node.operator}`, node, f);
      case 'BinaryExpression':
        return `bool_of(${await this.test(node, env)})`;
      case 'ChainExpression':
        return this.ex(node.expression, env);
      case 'AwaitExpression':
        return this.ex(node.argument, env);
      case 'MemberExpression': {
        if (node.computed && node.property.type !== 'Literal') fail('a computed member', node, f);
        const key = node.computed ? String(node.property.value) : node.property.name;
        const o = await this.ex(node.object, env);
        return node.optional ? `opt_member(&${o}, ${rstr(key)})` : `member(&${o}, ${rstr(key)})?`;
      }
      case 'CallExpression': {
        const c = node.callee;
        const name = c.type === 'Identifier' ? c.name : c.type === 'MemberExpression' && !c.computed && c.object.type === 'Identifier' ? `${c.object.name}.${c.property.name}` : null;
        if (name === 'String') return `lit(Value::String(js_string(&${await this.ex(node.arguments[0], env)})))`;
        if (name === 'encodeURIComponent') return `lit(Value::String(encode_uri_component(&${await this.ex(node.arguments[0], env)})))`;
        if (name === 'headerJson') return `lit(Value::String(header_json(&${await this.ex(node.arguments[0], env)})))`;
        if (name === 'JSON.stringify') return this.ex(node.arguments[0], env);   // a put's body: the JSON it writes
        if (name === 'realmBodyOf') return this.ex(node.arguments[0], env);   // the save's text: no gzip here
        if (name === 'canGunzip') return 'bool_of(false)';   // no gunzip here: a save is asked for as text
        if (name === 'Number.isSafeInteger' || name === 'Array.isArray') return `bool_of(${await this.test(node, env)})`;
        const local = c.type === 'Identifier' ? f.tops.get(c.name) : null;
        if (local && local.type === 'ArrowFunctionExpression' && local.body.type !== 'BlockStatement') return this.inline(local, node.arguments, env, (b, e) => this.ex(b, e));
        return fail(`a call to ${name ?? src(f, c)}`, node, f);
      }
      default:
        return fail(`a ${node.type}`, node, f);
    }
  }
  /** A local arrow's body with its parameters bound to the arguments, each argument evaluated once. */
  async inline(fn, args, env, write) {
    const inner = new Map(env);
    let pre = '';
    for (let i = 0; i < fn.params.length; i++) {
      const p = fn.params[i];
      const id = p.type === 'AssignmentPattern' ? p.left : p;
      if (id.type !== 'Identifier') fail('a destructured helper parameter', p, this.file);
      const v = this.fresh('p');
      const a = args[i] ? await this.ex(args[i], env) : p.type === 'AssignmentPattern' ? await this.ex(p.right, env) : 'None';
      pre += ` let ${v} = ${a};`;
      inner.set(id.name, v);
    }
    return `{${pre} ${await write(fn.body, inner)} }`;
  }
  /** A JS condition as a Rust bool. */
  async test(node, env) {
    const f = this.file;
    if (node.type === 'LogicalExpression' && node.operator !== '??') return `${await this.test(node.left, env)} ${node.operator} ${await this.test(node.right, env)}`;
    if (node.type === 'UnaryExpression' && node.operator === '!') return `!${await this.test(node.argument, env)}`;
    if (node.type === 'ChainExpression') return this.test(node.expression, env);
    if (node.type === 'BinaryExpression') {
      const { left: a, right: b, operator: op } = node;
      if (a.type === 'UnaryExpression' && a.operator === 'typeof' && b.type === 'Literal' && (op === '===' || op === '!==')) return `${op === '!==' ? '!' : ''}type_is(&${await this.ex(a.argument, env)}, ${rstr(b.value)})`;
      if ((op === '==' || op === '!=') && b.type === 'Literal' && b.value === null) return `${op === '!=' ? '!' : ''}nullish(&${await this.ex(a, env)})`;
      if (op === '===' || op === '!==') return `${op === '!==' ? '!' : ''}strict_eq(&${await this.ex(a, env)}, &${await this.ex(b, env)})`;
      if (['>', '<', '>=', '<='].includes(op)) return `to_number(&${await this.ex(a, env)}) ${op} to_number(&${await this.ex(b, env)})`;
      return fail(`binary ${op}`, node, f);
    }
    if (node.type === 'CallExpression' && node.callee.type === 'MemberExpression') {
      const n = `${node.callee.object.name}.${node.callee.property.name}`;
      if (n === 'Number.isSafeInteger') return `is_safe_integer(&${await this.ex(node.arguments[0], env)})`;
      if (n === 'Array.isArray') return `is_array(&${await this.ex(node.arguments[0], env)})`;
    }
    return `truthy(&${await this.ex(node, env)})`;
  }
}
const IO = Symbol('io');

// ── PARAMETERS: each JS parameter a `&Value`; a destructured one read field by field, its defaults applied ──
function paramsOf(fn, skipIo) {
  const ps = fn.params.slice(skipIo ? 1 : 0);
  return ps.map((p, i) => {
    let pat = p, dflt = null;
    if (p.type === 'AssignmentPattern') { pat = p.left; dflt = p.right; }
    if (pat.type === 'Identifier') return { kind: 'id', name: pat.name, rust: snake(pat.name), dflt };
    if (pat.type === 'ObjectPattern') {
      const fields = pat.properties.map((q) => {
        if (q.type !== 'Property' || q.computed) fail('a rest or computed field');
        let v = q.value, fd = null;
        if (v.type === 'AssignmentPattern') { fd = v.right; v = v.left; }
        if (v.type !== 'Identifier') fail('a nested pattern');
        return { key: q.key.name, name: v.name, rust: snake(v.name), dflt: fd };
      });
      return { kind: 'obj', name: `opts${i ? i + 1 : ''}`, rust: `opts${i ? i + 1 : ''}`, fields, dflt };
    }
    return fail(`a ${pat.type} parameter`);
  });
}
async function bindParams(w, params, env) {
  let out = '';
  for (const p of params) {
    if (p.kind === 'id') { out += `    let ${p.rust} = arg(${p.rust});\n`; env.set(p.name, p.rust); continue; }
    out += `    let ${p.rust} = arg(${p.rust});\n    if nullish(&${p.rust}) { return Err(Thrown); }\n`;
    for (const fl of p.fields) {
      const read = `opt_member(&${p.rust}, ${rstr(fl.key)})`;
      out += fl.dflt ? `    let ${fl.rust} = { let v = ${read}; if v.is_none() { ${await w.ex(fl.dflt, env)} } else { v } };\n` : `    let ${fl.rust} = ${read};\n`;
      env.set(fl.name, fl.rust);
    }
  }
  return out;
}
const sampleOf = async (file, node) => {
  if (!node) return undefined;
  const v = new Function(`return (${src(file, node)});`);
  try { return v(); } catch { return constOf(file, node.name); }
};

// ── THE SITE: where in a route's function the request leaves, and through which door ──
const DOORS = { call: 'call', post: 'post', waited: 'post', realmAsk: 'realm', ask: 'cloud', put: 'poiput' };
/** Walk `node` (in `file`, under `env`) to the door call for `path`: through awaits, a `.then`, an `io ? x : y`, a block's
 *  statements, and into another top-level function the route calls with the session's io. */
async function siteIn(w, node, env, path, file) {
  if (!node) return null;
  switch (node.type) {
    case 'AwaitExpression': return siteIn(w, node.argument, env, path, file);
    case 'ConditionalExpression': return (await siteIn(w, node.consequent, env, path, file)) ?? siteIn(w, node.alternate, env, path, file);
    case 'BlockStatement': for (const s of node.body) { const r = await siteIn(w, s, env, path, file); if (r) return r; } return null;
    case 'ReturnStatement': case 'ExpressionStatement': return siteIn(w, node.argument ?? node.expression, env, path, file);
    case 'VariableDeclaration': for (const d of node.declarations) { const r = await siteIn(w, d.init, env, path, file); if (r) return r; } return null;
    case 'IfStatement': return siteIn(w, node.consequent, env, path, file);
    case 'CallExpression': {
      const c = node.callee;
      if (c.type === 'MemberExpression' && c.property.name === 'then') return siteIn(w, c.object, env, path, file);
      if (c.type !== 'Identifier') return null;
      if (DOORS[c.name]) {
        // `post(path, body, as)`; every other door `(io, path, ...)`
        const p = node.arguments[DOORS[c.name] === 'post' ? 0 : 1];
        if (!p) return null;
        if (p.type === 'Literal' && p.value !== path) return null;
        if (p.type === 'TemplateLiteral' && p.quasis[0].value.cooked.startsWith('/v1')) {
          const shape = p.quasis.map((q) => q.value.cooked).join('x').replace(/\?.*$/, '');
          const tpl = new RegExp(`^${path.replace(/[.*+?^${}()|[\]\\]/g, '\\$&').replace(/:[a-z]+/g, '[^/]+')}$`);
          if (!tpl.test(shape)) return null;
        }
        return { door: DOORS[c.name], call: node, env, file, anonymous: c.name === 'call' && node.arguments[0].type === 'ObjectExpression' };
      }
      const fn = file.tops.get(c.name);
      if (!fn || !(fn.type === 'ArrowFunctionExpression' || fn.type === 'FunctionDeclaration')) return null;
      if (!node.arguments.some((a) => a.type === 'Identifier' && env.get(a.name) === IO)) return null;
      // another route function, called with the session's io: its parameters bound to this call's arguments
      const inner = new Map();
      let pre = '';
      for (let i = 0; i < fn.params.length; i++) {
        const p = fn.params[i];
        const id = p.type === 'AssignmentPattern' ? p.left : p;
        const a = node.arguments[i];
        if (a && a.type === 'Identifier' && env.get(a.name) === IO) { inner.set(id.name, IO); continue; }
        if (id.type !== 'Identifier') fail('a destructured parameter in a called route function', p, file);
        const v = w.fresh('p');
        pre += `    let ${v} = ${a ? await w.ex(a, env) : p.type === 'AssignmentPattern' ? await w.ex(p.right, env) : 'None'};\n`;
        inner.set(id.name, v);
      }
      const r = await siteIn(w, fn.body, inner, path, file);
      if (r) r.pre = pre + (r.pre ?? '');
      return r;
    }
    default: return null;
  }
}

// ── A ROUTE'S FUNCTION, by its name ──
const FILES = {
  'src/net/accountClient.js': 'call', 'src/net/mail.js': 'call', 'src/net/serverPost.js': 'call', 'src/net/privateReport.js': 'call',
  'src/net/lostSpoils.js': 'call', 'src/poi/poiService.js': 'call', 'src/systems/realmSaves.js': 'realm', 'src/systems/cloudSaves.js': 'cloud',
};
const WAIT_CONSTS = { waitMs: 'ACCOUNT_ACT_WAIT_MS', listWaitMs: 'DECOR_LIST_WAIT_MS' };
function factoryOf(file, name) {
  const fn = file.tops.get(name);
  if (!fn || fn.type !== 'FunctionDeclaration') return null;
  const ret = fn.body.body.find((s) => s.type === 'ReturnStatement');
  const locals = new Map();
  for (const s of fn.body.body) if (s.type === 'VariableDeclaration') for (const d of s.declarations) locals.set(d.id.name, d.init);
  return { fn, ret: ret?.argument, locals };
}
async function resolveRoute(r) {
  const rel = r.js.split(':')[0];
  const file = parseFile(rel);
  const [head, method] = r.name.split('.');
  if (method && file.tops.get(head)?.type === 'FunctionDeclaration') {
    const fac = factoryOf(file, head);
    const prop = fac.ret?.properties?.find((p) => p.key?.name === method);
    if (!prop) fail(`no ${r.name}`);
    let fn = prop.value, args = null;
    if (fn.type === 'CallExpression' && fn.callee.name === 'on') {   // accountWild's `on(ask)`: (body) => ask(io, body)
      const target = file.tops.get(fn.arguments[0].name);
      return { file, factory: head, fac, fn: target, params: paramsOf(target, true), via: 'on' };
    }
    if (fn.type !== 'ArrowFunctionExpression') fail(`${r.name} is not an arrow`);
    return { file, factory: head, fac, fn, params: paramsOf(fn, false), args };
  }
  const fn = file.tops.get(head);
  if (!fn) fail(`no ${r.name} in ${rel}`);
  return { file, fn, params: paramsOf(fn, true) };
}

/** The door's wait, from the factory's own `post`. */
async function waitOf(res, door) {
  if (!res.factory) return null;
  const poster = res.fac.locals.get(door === 'post' ? res.postName : 'x');
  if (!poster) return null;
  if (poster.callee?.name === 'sessionPost') return null;
  if (poster.callee?.name !== 'waitedPost') fail(`${res.factory}'s post is neither sessionPost nor waitedPost`);
  const ms = poster.arguments[1].name;
  return constOf(res.file, WAIT_CONSTS[ms] ?? fail(`wait ${ms}`));
}

// ── MANUAL: routes whose JS does what the writer does not read, written by hand from the cited lines ──
const MANUAL = {
  // heartbeat.js createHeartbeat: the beat's parts, built by its own timers, sent through `call`
  createHeartbeat: { params: ['body'], rust: `    let mut a = Ask::new("createHeartbeat", "POST", "/v1/heartbeat".into(), Door::Call);\n    a.set_call_body(arg(body));\n    Ok(a)` },
  'createStaffMessages.ask': { params: [], rust: `    let mut a = Ask::new("createStaffMessages.ask", "POST", "/v1/safety/staff-messages".into(), Door::Call);\n    a.set_call_body(lit(serde_json::json!({})));\n    Ok(a)` },
  'createStaffMessages.ok': { params: ['id'], rust: `    let mut a = Ask::new("createStaffMessages.ok", "POST", "/v1/safety/staff-message-ok".into(), Door::Call);\n    let mut o = Obj::new();\n    o.put("id", arg(id));\n    a.set_call_body(o.done());\n    Ok(a)` },
  // guildLogoLaw.js guildLogoUrl: a picture fetched bare; an id not of the logo's shape is no URL at all
  guildLogoUrl: { params: ['id'], rust: `    let id = id.as_str().filter(|s| s.len() == 32 && s.bytes().all(|b| b.is_ascii_digit() || (b'a'..=b'f').contains(&b))).ok_or(Thrown)?;\n    Ok(Ask::new("guildLogoUrl", "GET", format!("/v1/guilds/logo/{id}"), Door::Plain))` },
  // cloudSaves.js pushSlot: the card from the slot's info, then its data (the shot is a third PUT of the data's shape)
  pushSlot: { params: ['characterId', 'saveName', 'info'], rust: `    let info = arg(info);\n    let dt = opt_member(&info, "dateAndTime");\n    let mut o = Obj::new();\n    o.put("characterName", coalesce(opt_member(&info, "characterName"), lit(Value::Null)));\n    o.put("gameTime", coalesce(opt_member(&dt, "gameTime"), lit(Value::Null)));\n    o.put("realTime", coalesce(opt_member(&dt, "realTime"), lit(Value::Null)));\n    o.put("dfuVersion", coalesce(opt_member(&info, "dfuVersion"), lit(Value::Null)));\n    o.put("saveVersion", coalesce(opt_member(&info, "saveVersion"), lit(Value::Null)));\n    let mut a = Ask::new("pushSlot", "PUT", slot_path(character_id, save_name, None), Door::Cloud);\n    a.body = body_of(o.done());\n    Ok(a)` },
  'pushSlot.put': { params: ['characterId', 'saveName', 'data'], rust: `    let mut a = Ask::new("pushSlot.put", "PUT", slot_path(character_id, save_name, Some("data")), Door::Cloud);\n    a.raw = Some(js_string(&arg(data)));\n    Ok(a)` },
  pullSlot: { params: ['characterId', 'saveName'], rust: `    Ok(Ask::new("pullSlot", "GET", slot_path(character_id, save_name, Some("data")), Door::Cloud))` },
  'pullSlot.get': { params: ['characterId', 'saveName'], rust: `    Ok(Ask::new("pullSlot.get", "GET", slot_path(character_id, save_name, Some("shot")), Door::Cloud))` },
  // poiService.js poiPutAsset: its name is the sha256 of the bytes (no hash here: the caller hands it), the bytes raw
  poiPutAsset: { params: ['sha', 'kind'], rust: `    Ok(Ask::new("poiPutAsset", "PUT", format!("/v1/poi/asset/{}?kind={}", js_string(&arg(sha)), js_string(&arg(kind))), Door::PoiPut))` },
};

// ── ONE ROUTE TO RUST ──
async function routeRust(r) {
  const fnName = snake(r.name);
  const doc = `/// \`${r.name}\` (${r.js}): ${r.method} ${r.path}.`;
  if (MANUAL[r.name]) {
    const m = MANUAL[r.name];
    return { name: r.name, fnName, params: m.params.map((p) => ({ kind: 'id', name: p, rust: snake(p) })), manual: true, door: r.js.includes('cloudSaves') ? 'cloud' : r.js.includes('poiService') ? 'poiput' : r.name === 'guildLogoUrl' ? 'plain' : 'call',
      code: `${doc} Written by hand from the JS.\n#[allow(unused_variables)]\npub fn ${fnName}(${m.params.map((p) => `${snake(p)}: &Value`).join(', ')}) -> Result<Ask, Thrown> {\n${m.rust}\n}\n` };
  }
  const res = await resolveRoute(r);
  const w = new Writer(res.file);
  const env = new Map();
  if (!res.factory || res.via === 'on') { const io = res.fn.params[0]; if (io && !res.factory) env.set(io.name, IO); }
  if (res.via === 'on') env.set(res.fn.params[0].name, IO);
  let pre = await bindParams(w, res.params, env);
  // a factory's own names: `io()`'s session, `i`
  for (const k of ['i', 'io', 's']) if (res.factory && !env.has(k)) env.set(k, IO);
  const site = await siteIn(w, res.fn.body, env, r.path, res.file);
  if (!site) fail(`no door call for ${r.path} in ${r.name}`);
  const a = site.call.arguments;
  const senv = site.env;
  if (site.pre) pre += site.pre;
  let door = site.door;
  if (door === 'post') res.postName = site.call.callee.name;
  const wait = await waitOf(res, door);
  const isPost = door === 'post';
  const pathNode = a[isPost ? 0 : 1];
  const pathRs = pathNode.type === 'Literal' ? `${rstr(pathNode.value)}.into()` : `js_string(&${await w.ex(pathNode, senv)})`;
  let out = '';
  let method = null, body = 'None', extra = '';
  if (door === 'call' || isPost) {
    const bodyNode = a[isPost ? 1 : 2];
    body = bodyNode ? await w.ex(bodyNode, senv) : 'None';
    if (isPost && a[2]) extra += `    a.as_account = ${await w.ex(a[2], senv)};\n`;
    // a factory's door reads the kept session at the ask: `no-session` without one
    if (res.factory && door === 'call') door = 'session';
  } else {
    const opts = a[2];
    const get = (k) => opts?.properties?.find((p) => p.key?.name === k);
    const m = get('method');
    method = m ? m.value.value : 'GET';
    if (door === 'poiput') { method = 'PUT'; body = await w.ex(a[2], senv); }
    else if (get('json')) body = await w.ex(get('json').value, senv);
    if (get('raw')) extra += `    a.raw = Some(js_string(&${await w.ex(get('raw').value, senv)}));\n`;
    if (get('headers')) {
      const h = get('headers').value;
      extra += `    if let Some(Value::Object(h)) = ${await w.ex(h, senv)} { for (k, v) in h { if let Some(k) = header_name(&k) { a.headers.push((k, js_string(&Some(v)))); } } }\n`;
    }
    if (get('keepalive')) extra += `    a.keepalive = truthy(&${await w.ex(get('keepalive').value, senv)});\n`;
  }
  const doorRs = { call: 'Door::Call', session: 'Door::Session { wait_ms: None }', post: `Door::Session { wait_ms: ${wait == null ? 'None' : `Some(${wait})`} }`, realm: 'Door::Realm', cloud: 'Door::Cloud', poiput: 'Door::PoiPut' }[door];
  out += `${doc}\n`;
  const ps = res.params;
  const defaults = [];
  for (const p of ps) {
    if (p.dflt) defaults.push(`\`${p.name}\` = \`${src(res.file, p.dflt)}\``);
    if (p.kind === 'obj') for (const fl of p.fields) if (fl.dflt) defaults.push(`\`${p.rust}.${fl.key}\` = \`${src(res.file, fl.dflt)}\``);
  }
  if (defaults.length) out += `/// The JS's defaults: ${defaults.join(', ')}.\n`;
  if (ps.some((p) => p.kind === 'obj')) out += `/// \`opts\`: the object the JS destructures (null throws, as there).\n`;
  out += `#[allow(unused_variables, clippy::all)]\npub fn ${fnName}(${ps.map((p) => `${p.rust}: &Value`).join(', ')}) -> Result<Ask, Thrown> {\n${pre}`;
  out += `    let mut a = Ask::new(${rstr(r.name)}, ${rstr(method ?? 'POST')}, ${pathRs}, ${doorRs});\n`;
  if (method == null) out += `    a.set_call_body(${body});\n`;
  else if (body !== 'None') out += `    a.body = body_of(${body});\n`;
  if (site.anonymous) out += `    a.anonymous = true;\n`;
  if (res.factory && /forgetSession\(storage\)/.test(src(res.file, res.fn))) out += `    a.forget_on_auth = true;\n`;
  out += extra;
  out += `    Ok(a)\n}\n`;
  return { name: r.name, fnName, params: ps, door, factory: res.factory ?? null, via: res.via ?? null, wait, code: out, method: method ?? null,
    ioIndex: res.factory ? null : 0, file: res.file.rel };
}

export async function analyze() {
  const doc = JSON.parse(readFileSync(join(here, 'fixtures', 'account', 'routes.json'), 'utf8'));
  const out = [];
  for (const r of doc.routes) {
    const g = await routeRust(r);
    out.push({ ...g, route: r });
  }
  return out;
}

/** Each parameter's default as a value (the fixture passes it explicitly, so Rust sees what the JS saw). */
export async function defaultsOf(r) {
  if (MANUAL[r.name]) return MANUAL[r.name].params.map(() => ({ kind: 'id', dflt: undefined }));
  const res = await resolveRoute(r);
  const ev = async (node) => {
    if (!node) return undefined;
    if (node.type === 'Identifier') return node.name === 'undefined' ? null : constOf(res.file, node.name);
    return sampleOf(res.file, node);
  };
  const out = [];
  for (const p of res.params) {
    if (p.kind === 'id') out.push({ kind: 'id', name: p.name, dflt: await ev(p.dflt), has: !!p.dflt });
    else out.push({ kind: 'obj', name: p.name, has: !!p.dflt, fields: await Promise.all(p.fields.map(async (fl) => ({ key: fl.key, dflt: await ev(fl.dflt), has: !!fl.dflt }))) });
  }
  return out;
}

export { resolveRoute, MANUAL };

// ── THE REFUSALS: the English table as Node reads it (no locale loaded: `t` answers its English) ──
async function refusalsRust() {
  const ac = await import(pathToFileURL(join(root, 'src/net/accountClient.js')).href);
  // a `banned` answer with no end clears the ban the table would otherwise say
  await ac.call({ fetch: async () => ({ ok: false, status: 403, headers: { get: () => null }, json: async () => ({ error: 'banned', until: 0 }) }), base: 'https://x.invalid', secret: null }, '/v1/x', { a: 1 });
  const table = Object.entries(ac.REFUSALS);
  let out = '//! The account service\'s refusals in English (`accountClient.js` REFUSALS, read through `localizedTable` with no\n';
  out += '//! locale loaded, so each is its English) and NAME_WHY_TEXT. Generated by conformance/net.account2.gen.mjs.\n\n';
  out += '/// `REFUSALS`, in its order: each machine word and its sentence.\n#[rustfmt::skip]\npub const REFUSALS: &[(&str, &str)] = &[\n';
  for (const [k, v] of table) out += `    (${rstr(k)}, ${rstr(v)}),\n`;
  out += '];\n\n/// `NAME_WHY_TEXT`: why a character\'s name stood aside, by the mint\'s reason.\n#[rustfmt::skip]\npub const NAME_WHY_TEXT: &[(&str, &str)] = &[\n';
  for (const [k, v] of Object.entries(ac.NAME_WHY_TEXT)) out += `    (${rstr(k)}, ${rstr(v)}),\n`;
  return `${out}];\n`;
}

async function main() {
  const routes = await analyze();
  let rs = `//! A builder for every account route the game calls (dfo-wire account ROUTES): one function a route, named for the JS\n`;
  rs += `//! function that calls it, building the method, path and body that function sends for the same arguments - its\n`;
  rs += `//! parameters filled, its body's keys in the JS's order, each optional field spread as the JS spreads it. Each answers\n`;
  rs += `//! an [\`Ask\`]; [\`Ask::send\`] puts it through its door (\`Account::call\`, or a factory's session post). Arguments are\n`;
  rs += `//! JSON values, as the JS's are: a parameter's JS default is the value to pass for it. \`Thrown\` is a request the JS\n`;
  rs += `//! throws building. Generated by conformance/net.account2.gen.mjs from the JS itself; edit the generator, not this.\n\n`;
  rs += `#![allow(clippy::all, clippy::pedantic, unused_mut)]\n\n`;
  rs += `pub use crate::account::door::{Ask, Door, Who};\nuse crate::account::jsops::*;\nuse serde_json::Value;\n\n`;
  rs += `/// cloudSaves.js slotPath.\nfn slot_path(character_id: &Value, save_name: &Value, part: Option<&str>) -> String {\n    let mut p = format!("/v1/saves/{}/{}", encode_uri_component(&arg(character_id)), encode_uri_component(&arg(save_name)));\n    if let Some(part) = part {\n        p.push('/');\n        p.push_str(part);\n    }\n    p\n}\n\n`;
  rs += `/// A door's own header, by the names the JS sends.\nfn header_name(k: &str) -> Option<&'static str> {\n    ["x-realm-lease", "x-realm-seq", "x-realm-summary"].into_iter().find(|h| *h == k)\n}\n\n`;
  for (const g of routes) rs += `${g.code}\n`;
  rs += `/// Every route's builder by its JS name, its arguments by position (a missing one is null); None for a name not a\n/// route.\npub fn ask_by_name(name: &str, args: &[Value]) -> Option<Result<Ask, Thrown>> {\n    let null = Value::Null;\n    let a = |i: usize| args.get(i).unwrap_or(&null);\n    let _ = a(0);\n    Some(match name {\n`;
  for (const g of routes) rs += `        ${rstr(g.name)} => ${g.fnName}(${g.params.map((_, i) => `a(${i})`).join(', ')}),\n`;
  rs += `        _ => return None,\n    })\n}\n`;
  writeFileSync(join(CRATE, 'account_routes.rs'), rs);
  writeFileSync(join(CRATE, 'account', 'refusals.rs'), await refusalsRust());
  for (const f of [join(CRATE, 'account_routes.rs'), join(CRATE, 'account', 'refusals.rs')]) {
    const r = spawnSync('rustfmt', ['--edition', '2021', f], { stdio: 'inherit' });
    if (r.status !== 0) throw new Error(`rustfmt ${f} failed`);
  }
  console.log(`net.account2.gen: ${routes.length} routes, ${routes.filter((g) => g.manual).length} by hand`);
}

if (process.argv[1] && resolve(process.argv[1]) === fileURLToPath(import.meta.url)) await main();
