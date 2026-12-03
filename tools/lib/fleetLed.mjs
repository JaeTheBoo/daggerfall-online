// What a bot fleet's law says of the foes the game server holds and of the open world's cells: which bots lead such
// foes, where a bot of the open world stands and which walk over a cell's edge, and how a step's figures from each
// thread are put together. Pure, so the law is held without a fleet; tools/loadFleet.mjs runs it.
import { metresOfPixel, nearestEdge } from './fieldBot.mjs';
import { percentile } from '../loadHarness.mjs';

/** How far inside its cell a runner starts from the edge it walks over, in metres. */
export const RUNNER_START_M = 15;
/** How far round a place's middle its bots are spread, in metres: a town's streets, a camp in the country. */
export const SPREAD_M = { crowd: 120, town: 160, country: 300 };
/** One dungeon fighter in this many leads foes of its own; the rest fight the layout's. */
export const DUNGEON_LED_EVERY = 3;

/** Whether `bot` leads foes for the server to hold: with `--led`, a fighter with a body on the game server. */
export function ledOf(bot, o) {
  if (!o.led || !bot.fighter) return false;
  if (bot.kind === 'dungeon') return bot.n % DUNGEON_LED_EVERY === 0;
  return bot.kind === 'interior' || !!bot.field;
}

/** Bot `n`'s own share of a round number, spread evenly over a fleet: a Weyl sequence, as the fleet's roles are. */
const share = (n, a) => (n * a + 0.5) % 1;

/**
 * Where a bot of the open world stands, in the world's metres, and the edge it walks over if it is a runner. A
 * runner is a fighter of the open country, `--runners` of them: it starts just inside its cell at the nearest edge.
 * Every other bot stands at its own spot round its place's middle, so a town's bots fill its streets.
 */
export function fieldHome(bot, o) {
  const mid = metresOfPixel(bot.px, bot.py);
  const r = SPREAD_M[bot.kind] ?? SPREAD_M.town;
  const a = share(bot.n, 0.7548776662466927) * Math.PI * 2;
  const d = Math.sqrt(share(bot.n, 0.5698402909980532)) * r;
  const home = [mid[0] + Math.sin(a) * d, 0, mid[2] + Math.cos(a) * d];
  const runner = bot.kind === 'country' && bot.fighter && share(bot.n, 0.324717957244746) < (o.runners ?? 0);
  if (!runner) return { home, edge: null };
  const edge = nearestEdge(home);
  // inside its own cell, a few strides from the edge: the side its place's middle is on
  home[edge.axis] = edge.at + (mid[edge.axis] < edge.at ? -RUNNER_START_M : RUNNER_START_M);
  return { home, edge };
}

/** A list of waits as its count and its spread: the harness's percentile takes a share, 0 to 1. */
function spread(list) {
  if (!list.length) return { n: 0, p50: null, p99: null, max: null };
  return {
    n: list.length,
    p50: Math.round(percentile(list, 0.5)),
    p99: Math.round(percentile(list, 0.99)),
    max: Math.round(Math.max(...list)),
  };
}

/** The threads' led figures as one: every count summed, each wait's spread in milliseconds. */
export function mergeLed(parts) {
  const live = parts.filter(Boolean);
  if (!live.length) return null;
  const out = {};
  const waits = { verdict: [], stood: [], claim: [] };
  for (const p of live) {
    for (const [k, v] of Object.entries(p)) if (typeof v === 'number') out[k] = (out[k] ?? 0) + v;
    for (const k of Object.keys(waits)) waits[k].push(...(p.waits?.[k] ?? []));
  }
  return { ...out, waits: Object.fromEntries(Object.entries(waits).map(([k, v]) => [k, spread(v)])) };
}

/** A step's led figures in a line. */
export function ledLine(m) {
  if (!m) return '';
  const w = m.waits;
  const ms = (s) => (s.n ? `${s.p50}/${s.p99} ms` : 'none');
  return (
    `${m.field} bodies in cells, ${m.crossings} crossings; ${m.fighters} lead foes: ${m.asks} asked, ${m.stood} stood, ${m.refused} refused; ` +
    `${m.swings} swings, ${m.verdicts} verdicts (${ms(w.verdict)}): ${m.landed} landed, ${m.blowsRefused} refused; ${m.foeSwings} foe swings, ${m.harms} blows taken; ${m.kills} kills, ${m.lists} lists, ` +
    `${m.claims} claims, ${m.granted} granted (${ms(w.claim)}); carried ${m.carried}: kept ${m.carryKept}, lost ${m.carryLost}; ${m.deaths} deaths, ${m.rises} rises`
  );
}
