// questlines/qlLineRunner.js rows and waitingWords, and qlLines.js opensWords, against
// crates/dfo-rulesd/src/systems/questlines/line_rows.rs: the opening words of every line and step over seeded probes;
// and the window's rows of a runner restored from seeded records, looked at once (its claims asked of a stand-in
// service, some refused), over seeded step quests and switches.
import { createLineRunner, NEED_CHECKS } from '../../../src/systems/questlines/qlLineRunner.js';
import { QL_LINES, opensWords } from '../../../src/systems/questlines/qlLines.js';
import { setPref } from '../../../src/systems/uiPrefs.js';
import { rulesdCases, mulberry32 } from './cases.mjs';
import { quiet } from './quest_kit.mjs';

const { add, write } = rulesdCases();
const rnd = mulberry32(7171);
const b = (p) => rnd() < p;
const n = (k) => Math.floor(rnd() * k);
const pick = (a) => a[n(a.length)];
const NEEDS = ['lootRarity', 'kingsGambit', 'naval', 'renown', 'starfall'];

const ids = QL_LINES.map((l) => l.id);
const probeOf = (p) => ({
  level: () => p.level,
  lineDone: (id) => p.done.includes(id),
  online: () => p.online,
  registered: () => p.registered,
  need: (k) => p.needs[k],
});
const randomProbe = () => ({
  level: pick([1, 3, 6, 9, 12, 20]),
  done: ids.filter(() => b(0.4)),
  online: b(0.6),
  registered: b(0.6),
  needs: Object.fromEntries(NEEDS.map((k) => [k, b(0.6)])),
});

for (let k = 0; k < 300; k++) {
  const l = pick(QL_LINES);
  const p = randomProbe();
  const step = n(l.steps.length + 1);
  add('opensWords', [l.id, p, step], opensWords(l, probeOf(p), step));
}

for (let k = 0; k < 100; k++) {
  const prefs = { lootRarity: b(0.5), kingsGambit: b(0.5), naval: b(0.7) };
  for (const [key, v] of Object.entries(prefs)) setPref(key, v);
  setPref('questlines', true);
  const nowMs = pick([Date.UTC(2026, 9, 25), Date.UTC(2026, 9, 31, 20), Date.UTC(2026, 5, 1)]);
  const env = { level: pick([1, 4, 8, 12, 20]), online: b(0.6), guest: b(0.3), service: b(0.85) };
  const data = {};
  for (const l of QL_LINES) {
    if (!b(0.45)) continue;
    const step = n(l.steps.length + 1);
    const done = step >= l.steps.length || b(0.1);
    const outcomes = {};
    const claims = {};
    for (let i = 0; i < l.steps.length; i++) {
      if (i < step && b(0.7)) outcomes[i] = { id: pick(['done', 'good', 'mercy']), text: b(0.2) ? null : `Ended ${i}` };
      if (b(0.5)) claims[i] = pick(['witnessed', 'opened', 'unseen', 'refused:guest', 'refused:unpaid']);
    }
    data[l.id] = {
      step,
      done,
      wait: pick([0, 10, 1e9]),
      stalled: b(0.2),
      retry: b(0.2),
      aside: b(0.15),
      taken: true,
      outcomes,
      claims,
    };
  }
  const quests = new Map();
  const running = [];
  let uid = 1;
  for (const l of QL_LINES)
    for (const s of l.steps)
      if (b(0.25)) {
        const q = { uid: uid++, questName: s.quest, shelvedAt: b(0.3) ? 5 : null, questComplete: false, questTombstoned: false };
        quests.set(q.uid, q);
        running.push([s.quest, q.shelvedAt != null]);
      }
  const asked = [];
  const service = env.service
    ? {
        guest: () => env.guest,
        claim: async (c) => {
          const a = pick([
            { ok: false, error: 'ql-closed' },
            { ok: false, error: 'ql-body' },
            { ok: false, error: 'offline' },
            { ok: true, data: { opened: true, witnessed: true } },
            { ok: true, data: { why: 'guest' } },
          ]);
          asked.push([c.line, c.step, c.phase, a.ok ? null : a.error]);
          return a;
        },
      }
    : null;
  const machine = {
    quests,
    questsToInvoke: [],
    scheduleQuestByName: () => null,
  };
  const runner = createLineRunner({
    machine,
    ctx: { level: () => env.level, online: () => env.online, nowSeconds: () => 100 },
    service,
    nowMs: () => nowMs,
  });
  runner.restore(data);
  const look = b(0.7);
  if (look) quiet(() => runner.look());
  await new Promise((r) => setTimeout(r, 0));
  const needs = Object.fromEntries(
    NEEDS.map((k) => {
      try {
        return [k, !!NEED_CHECKS[k](nowMs)];
      } catch {
        return [k, false];
      }
    }),
  );
  const lines = runner.snapshot();
  const rows = runner.rows();
  add('rows', [{ lines, running, needs, env, asked }], rows);
}

console.log(`quest_line_rows: ${write('quest_line_rows.json')} cases`);
