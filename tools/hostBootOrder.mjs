// The boot-order guard for tools/hostMove.mjs. A moved function declaration is no longer hoisted: code before the
// group (at boot, or while the host waits at an await) would read it before it is set. Names match by spelling with
// parameters shadowing, which over-counts and never under-counts. A refusal is cleared by the rule (a read only in a
// const or let function declared after the last await, unreachable before the group), by position, or by --accept.

const SYNC_CALLBACK = new Set([
  'forEach',
  'map',
  'filter',
  'reduce',
  'some',
  'every',
  'find',
  'findIndex',
  'flatMap',
  'sort',
]);
const isFn = (n) =>
  n.type === 'FunctionDeclaration' || n.type === 'FunctionExpression' || n.type === 'ArrowFunctionExpression';
const childKeys = (n) => Object.keys(n).filter((k) => k !== 'loc' && k !== 'start' && k !== 'end' && k !== 'type');

function bound(p, out = []) {
  if (!p) return out;
  if (p.type === 'Identifier') out.push(p.name);
  else if (p.type === 'ObjectPattern')
    for (const q of p.properties) bound(q.type === 'RestElement' ? q.argument : q.value, out);
  else if (p.type === 'ArrayPattern') for (const q of p.elements) bound(q, out);
  else if (p.type === 'RestElement') bound(p.argument, out);
  else if (p.type === 'AssignmentPattern') bound(p.left, out);
  return out;
}

/** Names a statement list declares at its own block level. */
function blockNames(stmts) {
  const out = new Set();
  for (const s of stmts) {
    if (s.type === 'VariableDeclaration') for (const d of s.declarations) bound(d.id).forEach((n) => out.add(n));
    else if ((s.type === 'FunctionDeclaration' || s.type === 'ClassDeclaration') && s.id) out.add(s.id.name);
  }
  return out;
}

/**
 * Every name a member uses, with where it sits: { name, line, pos, fns } where `fns` is the chain of functions around
 * it inside the member. Also the awaits at the host's own level, and the functions that run when they are made (an
 * immediately called function, a callback to forEach and the like).
 */
function scan(stmt, i, out) {
  const walk = (n, parent, key, shadow, fns) => {
    if (!n || typeof n.type !== 'string') return;
    if (n.type === 'Identifier') {
      // a name handed over as a value (an argument, an object's field, an array's element) is kept, not called
      const esc =
        ((parent?.type === 'CallExpression' || parent?.type === 'NewExpression') && key === 'arguments') ||
        (parent?.type === 'Property' && key === 'value') ||
        parent?.type === 'ArrayExpression' ||
        parent?.type === 'SpreadElement';
      if (!shadow.some((s) => s.has(n.name)))
        out.occ.push({ name: n.name, line: n.loc.start.line, pos: n.start, fns, i, esc });
      return;
    }
    if (n.type === 'MetaProperty' || n.type === 'Literal' || n.type === 'TemplateElement') return;
    if (n.type === 'MemberExpression') {
      walk(n.object, n, 'object', shadow, fns);
      if (n.computed) walk(n.property, n, 'property', shadow, fns);
      return;
    }
    if (n.type === 'Property' || n.type === 'MethodDefinition' || n.type === 'PropertyDefinition') {
      if (n.computed) walk(n.key, n, 'key', shadow, fns);
      if (n.value) walk(n.value, n, 'value', shadow, fns);
      return;
    }
    if (n.type === 'LabeledStatement') return walk(n.body, n, 'body', shadow, fns);
    if (n.type === 'BreakStatement' || n.type === 'ContinueStatement') return;
    if (n.type === 'AwaitExpression' || (n.type === 'ForOfStatement' && n.await)) {
      if (!fns.length) out.awaits.push({ pos: n.start, line: n.loc.start.line, i });
    }
    if (n.type === 'CallExpression') {
      const c = n.callee;
      if (isFn(c)) out.now.add(c);
      if (c.type === 'MemberExpression' && !c.computed && SYNC_CALLBACK.has(c.property.name))
        for (const a of n.arguments) if (isFn(a)) out.now.add(a);
    }
    if (isFn(n)) {
      const ps = new Set(n.params.flatMap((p) => bound(p)));
      if (n.id && n.type === 'FunctionExpression') ps.add(n.id.name);
      const inner = [...shadow, ps];
      const chain = [...fns, n];
      for (const p of n.params) walkPattern(p, inner, chain);
      const body = n.body;
      walk(body, n, 'body', body.type === 'BlockStatement' ? [...inner, blockNames(body.body)] : inner, chain);
      return;
    }
    if (n.type === 'VariableDeclarator') {
      walkPattern(n.id, shadow, fns);
      walk(n.init, n, 'init', shadow, fns);
      return;
    }
    if ((n.type === 'ClassDeclaration' || n.type === 'ClassExpression') && n.id) {
      walk(n.superClass, n, 'superClass', shadow, fns);
      walk(n.body, n, 'body', n.type === 'ClassExpression' ? [...shadow, new Set([n.id.name])] : shadow, fns);
      return;
    }
    let inner = shadow;
    if (n.type === 'BlockStatement' || n.type === 'StaticBlock') inner = [...shadow, blockNames(n.body)];
    else if (n.type === 'SwitchStatement') inner = [...shadow, blockNames(n.cases.flatMap((c) => c.consequent))];
    else if (n.type === 'ForStatement' || n.type === 'ForInStatement' || n.type === 'ForOfStatement') {
      const head = n.type === 'ForStatement' ? n.init : n.left;
      if (head?.type === 'VariableDeclaration')
        inner = [...shadow, new Set(head.declarations.flatMap((d) => bound(d.id)))];
    } else if (n.type === 'CatchClause' && n.param) inner = [...shadow, new Set(bound(n.param))];
    for (const k of childKeys(n)) {
      const v = n[k];
      if (Array.isArray(v)) for (const c of v) walk(c, n, k, inner, fns);
      else walk(v, n, k, inner, fns);
    }
  };
  const walkPattern = (p, shadow, fns) => {
    if (!p) return;
    if (p.type === 'AssignmentPattern') {
      walkPattern(p.left, shadow, fns);
      walk(p.right, p, 'right', shadow, fns);
    } else if (p.type === 'ObjectPattern')
      for (const q of p.properties) {
        if (q.type === 'RestElement') walkPattern(q.argument, shadow, fns);
        else {
          if (q.computed) walk(q.key, q, 'key', shadow, fns);
          walkPattern(q.value, shadow, fns);
        }
      }
    else if (p.type === 'ArrayPattern') for (const q of p.elements) walkPattern(q, shadow, fns);
    else if (p.type === 'RestElement') walkPattern(p.argument, shadow, fns);
    else if (p.type === 'MemberExpression') walk(p, null, null, shadow, fns);
  };
  if (stmt.type === 'FunctionDeclaration') {
    const ps = new Set(stmt.params.flatMap((p) => bound(p)));
    const inner = [ps, blockNames(stmt.body.body)];
    for (const p of stmt.params) walkPattern(p, [ps], [stmt]);
    walk(stmt.body, stmt, 'body', inner, [stmt]);
  } else if (stmt.type === 'ClassDeclaration') {
    walk(stmt.superClass, stmt, 'superClass', [], []);
    walk(stmt.body, stmt, 'body', [], [stmt]);
  } else walk(stmt, null, null, [], []);
}

/**
 * The boot-order guard for one planned move. `members` and `group` are hostScope's; `site` is the group's first member.
 * Returns { refuse: [string], ruled: [{ name, reason }] } - the refusals the rule could not clear, and those it did.
 */
export function bootOrder({ members, group }) {
  const site = group[0];
  const siteIdx = site.i,
    siteStart = site.stmt.start,
    siteLine = site.stmt.loc.start.line;
  const inGroup = new Set(group.map((m) => m.i));
  const own = new Set(group.flatMap((m) => m.names));
  const scanned = { occ: [], awaits: [], now: new Set() };
  for (const m of members) scan(m.stmt, m.i, scanned);
  const { occ, awaits, now } = scanned;
  const byMember = members.map(() => []);
  for (const o of occ) byMember[o.i].push(o);

  // the binding each host name has: its member, its kind, and the function it holds
  const bind = new Map();
  for (const m of members) {
    const s = m.stmt;
    if (s.type === 'FunctionDeclaration') bind.set(s.id.name, { name: s.id.name, kind: 'function', m, fn: s });
    else if (s.type === 'ClassDeclaration') bind.set(s.id.name, { name: s.id.name, kind: 'class', m, fn: null });
    else if (s.type === 'VariableDeclaration')
      for (const d of s.declarations)
        for (const n of bound(d.id))
          bind.set(n, {
            name: n,
            kind: s.kind,
            m,
            fn: d.id.type === 'Identifier' && d.init && isFn(d.init) ? d.init : null,
          });
    else for (const n of m.names) bind.set(n, { name: n, kind: 'var', m, fn: null });
  }
  const mBind = (name) => {
    const b = bind.get(name);
    return b && !inGroup.has(b.m.i) ? b : null;
  };
  // an occurrence that runs when its member does: no function around it, or only ones that run as they are made
  const nowIn = (o, fn) => o.fns.slice(fn ? o.fns.indexOf(fn) + 1 : 0).every((f) => now.has(f));
  const fnOcc = (b) => (b.fn ? byMember[b.m.i].filter((o) => o.fns.includes(b.fn)) : byMember[b.m.i]);

  /** Name of the outermost function around an occurrence when a const, let, or function declaration binds it. */
  const ownerOf = (o) => {
    const f = o.fns.find((x) => !now.has(x));
    if (!f) return { fn: null, b: null };
    const s = members[o.i].stmt;
    if (s === f && s.type === 'FunctionDeclaration') return { fn: f, b: bind.get(s.id.name) };
    if (s.type === 'VariableDeclaration')
      for (const d of s.declarations)
        if (d.init === f && d.id.type === 'Identifier') return { fn: f, b: bind.get(d.id.name) };
    return { fn: f, b: null };
  };

  const R = [];
  const hits = new Set();
  const addHit = (name, text, late = false) => {
    if (hits.has(text)) return;
    hits.add(text);
    R.push({ name, text, late });
  };

  // code that stays and runs before the group must not reach its names
  const before = (o) => o.i < siteIdx && !inGroup.has(o.i);
  const reached = new Set();
  {
    const seen = new Set();
    const queue = [];
    const visit = (o, via, from, deep) => {
      if (own.has(o.name)) {
        reached.add(o.name);
        return addHit(
          o.name,
          `boot-order: ${o.name} is reached at boot from line ${from}${via.length ? ` through ${via.join(' -> ')}` : ''}, before the group is constructed at line ${siteLine}`,
        );
      }
      const b = mBind(o.name);
      if (!b || seen.has(b) || (o.esc && !deep)) return;
      seen.add(b);
      queue.push({ b, via: [...via, o.name], from });
    };
    for (const o of occ) if (before(o) && nowIn(o)) visit(o, [], o.line, false);
    while (queue.length) {
      const { b, via, from } = queue.shift();
      for (const o of fnOcc(b)) if (nowIn(o, b.fn)) visit(o, via, from, !b.fn);
    }
  }

  // the group's own boot-time code must not reach its names through code that stays: they are set after it
  {
    const seen = new Set();
    const roots = occ.filter((o) => inGroup.has(o.i) && nowIn(o));
    const queue = roots.map((o) => ({ o, via: [], stay: false, from: o.line }));
    while (queue.length) {
      const { o, via, stay, from } = queue.shift();
      if (own.has(o.name) && stay) {
        addHit(
          o.name,
          `boot-order: ${o.name} is reached while the group is constructed, from line ${from} through ${via.join(' -> ')}`,
        );
        continue;
      }
      const b = bind.get(o.name);
      if (!b) continue;
      const stays = stay || !inGroup.has(b.m.i);
      if (seen.has(`${b.name}:${stays}`)) continue;
      seen.add(`${b.name}:${stays}`);
      for (const x of fnOcc(b))
        if (!b.fn || nowIn(x, b.fn)) queue.push({ o: x, via: [...via, o.name], stay: stays, from });
    }
  }

  // a hoisted group function is set later than before: code that can run while the host waits must not name it
  const widened = new Set(group.filter((m) => m.stmt.type === 'FunctionDeclaration').flatMap((m) => m.names));
  const wait = awaits.filter((a) => a.i < siteIdx && !inGroup.has(a.i)).sort((a, b) => a.pos - b.pos);
  if (widened.size && wait.length) {
    const wline = wait[0].line;
    const seen = new Set();
    const queue = [];
    // made after boot's last await, and no hoisted function between: nothing made yet can run at a wait
    const lateAt = (pos, hoisted) => !hoisted && !wait.some((a) => a.pos >= pos);
    const visit = (o, via, from, at, hoisted) => {
      if (widened.has(o.name))
        return (
          reached.has(o.name) ||
          addHit(
            o.name,
            `boot-order: ${o.name} may run while boot waits at line ${wline}, before the group is constructed at line ${siteLine}; named at line ${o.line}${via.length ? ` through ${via.join(' -> ')} from the statement at line ${from}` : ` in the statement at line ${from}`}`,
            lateAt(at, hoisted),
          )
        );
      const b = mBind(o.name);
      const hz = hoisted || b?.kind === 'function';
      if (!b || seen.has(`${b.name}:${lateAt(at, hz)}`)) return;
      seen.add(`${b.name}:${lateAt(at, hz)}`);
      queue.push({ b, via: [...via, o.name], from, at, hoisted: hz });
    };
    for (const o of occ) {
      if (!before(o) || members[o.i].stmt.type === 'FunctionDeclaration') continue;
      visit(o, [], members[o.i].stmt.loc.start.line, o.pos, false);
    }
    while (queue.length) {
      const { b, via, from, at, hoisted } = queue.shift();
      for (const o of fnOcc(b)) visit(o, via, from, at, hoisted);
    }
  }

  // the rule
  const kinds = (b) => (b.kind === 'function' ? 'a hoisted function' : `a ${b.kind}`);
  const rule = (name) => {
    const users = occ.filter((o) => o.name === name && !inGroup.has(o.i));
    if (!users.length) return { ok: false, why: `no read of ${name} outside the group` };
    const readers = [];
    for (const o of users) {
      const w = ownerOf(o);
      if (!w.b)
        return {
          ok: false,
          why: `${name} is named at line ${o.line} ${w.fn ? 'in a function no const or let binds' : 'at boot, outside any function'}`,
        };
      if (w.b.kind !== 'const' && w.b.kind !== 'let')
        return { ok: false, why: `${w.b.name}, which names ${name} at line ${o.line}, is ${kinds(w.b)}` };
      if (!readers.includes(w.b)) readers.push(w.b);
    }
    for (const rv of readers) {
      const aw = awaits.find((a) => a.pos >= rv.m.stmt.start && a.pos < siteStart);
      if (aw)
        return {
          ok: false,
          why: `${rv.name} (line ${rv.m.stmt.loc.start.line}) is declared before boot's await at line ${aw.line}`,
        };
    }
    const seen = new Set(readers);
    const queue = readers.map((x) => ({ x, via: [x.name] }));
    while (queue.length) {
      const { x, via } = queue.shift();
      for (const o of occ.filter((q) => q.name === x.name)) {
        const w = ownerOf(o);
        if (w.b) {
          if (!seen.has(w.b)) {
            seen.add(w.b);
            queue.push({ x: w.b, via: [...via, w.b.name] });
          }
          continue;
        }
        if (o.i > siteIdx && !inGroup.has(o.i)) continue;
        return {
          ok: false,
          why: `${via.join(' <- ')} is named at line ${o.line} ${w.fn ? 'in a callback made' : 'at boot'} ${inGroup.has(o.i) ? 'in group code' : `before the group is constructed at line ${siteLine}`}`,
        };
      }
    }
    const last = awaits.filter((a) => a.pos < siteStart).pop();
    const decl = readers.map((rv) => `${rv.name} (${rv.kind}, line ${rv.m.stmt.loc.start.line})`).join(', ');
    return {
      ok: true,
      why: `read only inside ${decl}, declared after boot's last await before the group (${last ? `line ${last.line}` : 'none'}); following ${seen.size} name${seen.size === 1 ? '' : 's'}, nothing before the group at line ${siteLine} reaches ${readers.length > 1 ? 'them' : 'it'}`,
    };
  };
  const verdicts = new Map();
  const lastWait = awaits.filter((a) => a.pos < siteStart).pop();
  const refuse = [],
    ruled = [];
  for (const { name, text, late } of R) {
    if (!verdicts.has(name)) verdicts.set(name, rule(name));
    let v = verdicts.get(name);
    if (!v.ok && late)
      v = {
        ok: true,
        why: `named only in code made after boot's last await before the group (line ${lastWait.line}), so none of it runs while boot waits`,
      };
    if (v.ok) {
      if (!ruled.some((r) => r.name === name && r.reason === v.why)) ruled.push({ name, reason: v.why });
    } else refuse.push(`${text} (boot-order rule: ${v.why})`);
  }
  return { refuse, ruled };
}

/** The name a boot-order refusal is about. */
export const refusedName = (text) => /^boot-order: (\S+) /.exec(text)?.[1];
