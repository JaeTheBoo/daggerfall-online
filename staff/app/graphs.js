// Which graphs the Metrics tab draws and what each holds. A graph names a family (or part of one) and draws
// whatever keys the servers told under it, so a teller's new key needs no change here. Keys no graph names are
// gathered into one more graph a family, so nothing told goes unseen. Pure.
import { rowsOf, rowsOfKeys, largestRows, netOf, TICK_BUDGET_MS } from './model.js';

/**
 * `draw` is `lines` (one line a key), `stack` (parts piled, the largest eight and the rest) or `net` (`plus` less
 * `minus`). `keys` are named outright, `prefix` takes all under it but `except`, `beside` are read out but not
 * drawn, `limit` is a line the readings should stay under, and `names` gives a key's line its own words.
 */
export const GRAPHS = Object.freeze([
  { id: 'busy', title: 'Main thread busy', unit: '%', draw: 'lines', keys: ['main.busy'], most: true, limit: 85 },
  { id: 'tick', title: 'Tick time', unit: 'ms', draw: 'lines', prefix: 'tick', keys: ['main.loop99'], limit: TICK_BUDGET_MS },
  {
    id: 'people',
    title: 'Players online and in dungeons',
    draw: 'lines',
    keys: ['homes', 'seats', 'rooms'],
    names: { homes: 'players online', seats: 'in dungeons', rooms: 'dungeon rooms' },
  },
  { id: 'gold-in', title: 'Gold in, by source', draw: 'stack', prefix: 'gold.in' },
  { id: 'gold-out', title: 'Gold out, by source', draw: 'stack', prefix: 'gold.out' },
  { id: 'gold-net', title: 'Gold, in less out', draw: 'net', plus: 'gold.in', minus: 'gold.out' },
  { id: 'loot', title: 'Loot taken', draw: 'lines', prefix: 'loot', except: ['loot.gold'] },
  { id: 'loot-gold', title: 'Loot gold', draw: 'stack', keys: ['loot.gold'] },
  { id: 'cheat', title: 'Cheats refused, by why', draw: 'stack', prefix: 'cheat' },
  { id: 'watch', title: 'Watched and bounded, by why', draw: 'stack', prefix: 'watch' },
  { id: 'move', title: 'Movement flags', draw: 'stack', prefix: 'move' },
  { id: 'vitals', title: 'Vitals flags', draw: 'stack', prefix: 'vitals' },
  { id: 'deaths', title: 'Deaths', draw: 'stack', prefix: 'deaths' },
  { id: 'acts', title: 'Acts not done, by how', draw: 'stack', prefix: 'acts', except: ['acts.ok'], beside: ['acts.ok'] },
  { id: 'events', title: 'Slow steps, errors, events dropped', draw: 'lines', prefix: 'events' },
]);

const under = (key, prefix) => !!prefix && (key === prefix || key.startsWith(`${prefix}.`));

/** Whether a graph draws or reads out `key`. */
export function graphClaims(graph, key) {
  if (graph.keys?.includes(key) || graph.beside?.includes(key)) return true;
  if (graph.except?.includes(key)) return false;
  return under(key, graph.prefix) || under(key, graph.plus) || under(key, graph.minus);
}

/** One more graph a family for the keys no named graph holds. */
export function otherGraphs(keys, graphs = GRAPHS) {
  /** @type {Map<string, string[]>} */
  const byFamily = new Map();
  for (const key of Object.keys(keys ?? {}).sort()) {
    if (graphs.some((g) => graphClaims(g, key))) continue;
    const family = key.split('.')[0];
    if (!byFamily.has(family)) byFamily.set(family, []);
    byFamily.get(family).push(key);
  }
  return [...byFamily].map(([family, held]) => ({ id: `more-${family}`, title: `More: ${family}`, draw: keys[held[0]]?.join === 'gauge' ? 'lines' : 'stack', keys: held }));
}

/**
 * What a graph draws for a window: `rows` (each `{ key, label, join, vals, most, total }`) and `beside`, the rows
 * read out without a mark of their own.
 */
export function graphData(graph, keys, win) {
  const count = Math.max(0, Math.round((win.to - win.from) / win.stepMs));
  const named = (rows) => rows.map((r) => ({ ...r, label: graph.names?.[r.key] ?? r.tail }));
  if (graph.draw === 'net') {
    const plus = rowsOf(keys, graph.plus, win);
    const minus = rowsOf(keys, graph.minus, win);
    const vals = netOf(plus, minus, count);
    const sum = (rows) => rows.reduce((a, r) => a + r.total, 0);
    const whole = (rows, label) => ({ key: label, label, join: 'sum', total: sum(rows), vals: Array.from({ length: count }, (_, i) => rows.reduce((a, r) => a + (r.vals[i] ?? 0), 0)) });
    const any = plus.length + minus.length > 0;
    return {
      rows: any ? [{ key: 'net', label: 'net', join: 'sum', vals, most: vals.map(() => null), total: vals.reduce((a, v) => a + v, 0) }] : [],
      beside: any ? [whole(plus, 'in'), whole(minus, 'out')] : [],
    };
  }
  const outright = rowsOfKeys(keys, graph.keys ?? [], win).map((r) => ({ ...r, tail: r.key }));
  const family = graph.prefix ? rowsOf(keys, graph.prefix, win).filter((r) => !graph.except?.includes(r.key) && !graph.keys?.includes(r.key)) : [];
  const all = [...family, ...outright];
  return {
    rows: named(graph.draw === 'stack' ? largestRows(all) : all),
    beside: named(rowsOfKeys(keys, graph.beside ?? [], win).map((r) => ({ ...r, tail: r.key }))),
  };
}

/** Whether a graph has anything to show. */
export const graphEmpty = (data) => !data.rows.some((r) => r.vals.some((v) => v != null && v !== 0));
