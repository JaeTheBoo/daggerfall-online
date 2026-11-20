// The system windows' progress screens (crate dfo-ui-systems, tests/prog.rs), run through the JS that owns each rule:
// the bounty board's words and the hunter's rank (src/ui/bounty), the questline journal's words (src/ui/questlines),
// the revenant page's words (src/ui/revenant), the bars of the fallen star, the Sky-Ketch's Warden and the Abyss
// Dungeon (src/ui/starfall, src/ui/ketch, src/ui/superDungeon), the Growth guide's words (src/ui/growth) and the
// founding question's options (src/ui/legacy). Words and numbers over sample inputs; no game data is read.
import { register } from 'node:module';
import { existsSync } from 'node:fs';

if (!existsSync(new URL('../../../src/firstVisitPins.js', import.meta.url))) {
  register(
    'data:text/javascript,' +
      encodeURIComponent(
        `export async function resolve(s, c, next) {
          if (s.endsWith('/firstVisitPins.js')) return { url: 'data:text/javascript,export const FIRST_VISIT_PINS = {};', shortCircuit: true };
          return next(s, c);
        }`,
      ),
  );
}

const src = (p) => import(new URL(`../../../src/${p}`, import.meta.url).href);

export default async function () {
  const bw = await src('ui/bounty/bountyWindow.js');
  const hr = await src('ui/bounty/huntRank.js');
  const bm = await src('ui/bounty/bountyMapMark.js');
  const bb = await src('systems/bounty/bountyBoard.js');
  const ql = await src('ui/questlines/qlJournal.js');
  const rv = await src('ui/revenant/revenantPage.js');
  const sb = await src('ui/starfall/starBar.js');
  const kh = await src('ui/ketch/ketchHud.js');
  const kw = await src('net/ketch/ketchWarden.js');
  const kn = await src('systems/ketch/ketchWords.js');
  const sd = await src('ui/superDungeon/sdRemnantBar.js');
  const gl = await src('net/gate/gateLaw.js');
  const sg = await src('ui/growth/specGuide.js');
  const lg = await src('ui/legacy/legacyModelChoice.js');

  const bounty = {
    itemHint: [1, 0.75, 0.5].flatMap((condition) =>
      [0, 0.3].map((magicChance) => ({ condition, magic: magicChance > 0, out: bw.itemHint({ condition, magicChance }) })),
    ),
    stateWord: [
      { state: 'held', killed: 3, count: 6, mates: [] },
      { state: 'paid', killed: 0, count: 6, mates: [] },
      { state: 'full', killed: 0, count: 6, mates: [] },
      { state: 'open', killed: 0, count: 6, mates: [] },
      { state: 'open', killed: 0, count: 6, mates: ['Ysolda', 'Brand'] },
    ].map((c) => ({
      ...c,
      out: bw.stateWord({ state: c.state, held: { killed: c.killed }, posting: { count: c.count }, mates: c.mates }),
    })),
    nextOpen: [
      [['open', 'held', 'paid', 'open'], 3],
      [['held', 'held'], 1],
      [['held', 'open', 'held'], 2],
    ].map(([states, from]) => ({ states, from, out: bw.nextOpenNotice(states.map((state) => ({ state })), from) })),
    timeText: [0, 0.2, 59, 60, 125, 1439.5].map((m) => [m, bb.bountyTimeText(m)]),
    rank: [
      { rung: 'stalker', clears: 52, region: 7, next: { id: 'slayer', at: 100 }, from: 40 },
      { rung: 'tracker', clears: 1, region: null, next: { id: 'hunter', at: 15 }, from: 5 },
      { rung: 'huntmaster', clears: 300, region: 0, next: null, from: 250 },
      { closed: true },
      { reading: true },
    ].map((r) => ({ rank: r, words: hr.rankWords(r), share: r.closed || r.reading ? null : hr.rankShare(r) })),
    marks: (() => {
      const list = [
        { cx: 5, cy: 5, r: 1.5, label: 'x'.repeat(50) },
        { cx: NaN, cy: 5, r: 1.5, label: 'nan' },
        { cx: -3, cy: 5, r: 1.5, label: 'off' },
        { cx: 10, cy: 10, r: 0, label: 'flat' },
        { cx: 101, cy: 50, r: 1.5, label: 'edge' },
      ];
      return { list, out: bm.readBountyMarks(() => list, { width: 100, height: 100 }) };
    })(),
  };

  const questlines = {
    floor: [0, 1, 2, 3, 4, 9].map((t) => [t, ql.floorWords(t)]),
    reward: [1, 3].map((t) => [t, ql.rewardWords(t)]),
    lineState: ['running', 'waiting', 'retry', 'shelved', 'done', 'offered', 'odd'].map((s) => [s, ql.lineStateWords(s)]),
    linePost: ['board', 'magery', 'temple', 'tavern', 'x'].map((s) => [s, ql.linePostWords(s)]),
    offerRow: ql.offerRowWords({ title: 'The Rusty Relic' }),
  };

  const now = 1440 * 40;
  const revenant = {
    ago: [now, now - 100, now - 1440, now - 1440 * 3.5, now + 50].map((m) => [m, rv.agoWords(m, now)]),
    deeds: [
      [0, 0, 0],
      [1, 0, 0],
      [2, 1, 3],
    ].map(([kills, escapes, returns]) => ({ kills, escapes, returns, out: rv.deedWords({ kills, escapes, returns }) })),
    history: [
      ['slew', null, false],
      ['felled', 'Lys', false],
      ['felled', '', false],
      ['fled', null, true],
      ['fled', null, false],
      ['ascended', null, false],
      ['odd', null, false],
    ].map(([deed, ally, unbroken]) => ({ deed, ally, unbroken, out: rv.historyWords({ deed, ally, unbroken }) })),
    scars: [[], ['fire', 'blade', 'fire'], ['night', 'zzz', 'h2h']].map((ks) => ({
      keys: ks,
      out: rv.scarWords({ scars: ks.map((k) => ({ k })) }),
    })),
    learned: [[], ['mailed', 'arrowWise', 'nope']].map((l) => ({ ids: l, out: rv.learnedWords({ learned: l }) })),
    plural: [
      ['Orc', 1],
      ['Imp', 1],
      ['Orc', 2],
      ['Thief', 3],
      ['Harpy', 2],
      ['Witch', 2],
      ['Slaughterfish', 2],
      ['Ghost', 4],
      ['Day', 2],
    ].map(([name, n]) => ({ name, n, out: rv.pluralKind(name, n) })),
    fester: [-1, 0, 2, 7].map((w) => ({ wrath: w, out: rv.festerPips({ wrath: w }) })),
    lair: [
      [null, false, false],
      ['Grimhold', true, true],
      ['Grimhold', false, true],
      ['Grimhold', true, false],
      ['Grimhold', false, false],
    ].map(([name, known, held]) => ({
      name,
      known,
      held,
      out: rv.lairWords({ lair: name ? { name } : null, lairKnown: known }, held),
    })),
  };

  const bars = {
    star: [
      { name: 'Vexis', heart: false, hp: 50, max: 100, circle: 2, her: true, defenders: 1, fellAt: null, now: 0 },
      { name: 'Mother', heart: true, hp: 10, max: 100, circle: 0, her: false, defenders: 3, fellAt: null, now: 0 },
      { name: 'Vexis', heart: false, hp: 50, max: 100, circle: 2, her: true, defenders: 1, fellAt: 0, now: 2900 },
    ].map((b) => ({ b, out: sb.starBarModel(b, b.now) })),
    warden: (() => {
      const now = 50_000;
      const song = kw.KW_BLOWS.song,
        keel = kw.KW_BLOWS.keel;
      const cases = [
        { fi: 1, h: 50, m: 100, ph: 3, op: 0, fk: { at: now + 9000, c: [[0, 0, 1], [0, 0, 1], [0, 0, 0], [0, 0, 0]] }, bl: [{ a: song.a, at: now + 9000, wu: 18000 }], ends: now + 200_000, n: 2, endAt: Infinity },
        { fi: 1, h: 90, m: 100, ph: 1, op: now + 4200, bl: [], ends: 0, n: 1, endAt: now + 30_000 },
        { fi: 1, h: 5, m: 100, ph: 1, op: 0, su: now + 2100, bl: [{ a: keel.a, at: now - 900, wu: 1900 }], ends: 0, n: 1, endAt: Infinity },
        { fi: 1, h: 60, m: 100, ph: 2, op: 0, ward: true, rs: [1, 0, 1, 0], bl: [{ a: keel.a, at: now + 950, wu: 1900 }], ends: now + 50_000, n: 4, endAt: Infinity },
      ];
      return {
        now,
        forksCloseMs: kw.KW_FORKS_CLOSE_MS,
        cases: cases.map((ws) => ({
          ws: { ...ws, endAt: Number.isFinite(ws.endAt) ? ws.endAt : null },
          blows: ws.bl.map((b) => {
            const B = kw.KW_BLOW_BY_A[b.a];
            return { key: B.key, name: kn.ketchBlowName(B.key), all: B.sh === 'all', done: false };
          }),
          name: kh.KT_BAR_TEXT.name,
          phase: kn.ketchPhaseName(ws.ph),
          out: kh.wardenBarModel(ws, now, ws.endAt),
        })),
      };
    })(),
    sdText: {
      stirs: sd.SD_BAR_TEXT.stirs(5),
      rises: [sd.SD_BAR_TEXT.rises(0, 7), sd.SD_BAR_TEXT.rises(1, 3)],
      reset: [sd.SD_BAR_TEXT.reset(2, 3, 9), sd.SD_BAR_TEXT.reset(1, 1, 2)],
      echoLeft: [sd.SD_BAR_TEXT.echoLeft(40, 100), sd.SD_BAR_TEXT.echoLeft(0.1, 100), sd.SD_BAR_TEXT.echoLeft(0, 100)],
      fighters: [sd.SD_BAR_TEXT.fighters(1), sd.SD_BAR_TEXT.fighters(3)],
      countdown: [0, 999, 61_001, 3_600_000].map((ms) => [ms, gl.countdownText(ms)]),
    },
  };

  const sk = (name, value, state, group = 'major') => ({ name, value, state, group, mastered: state === 'mastered' });
  const growth = {
    tags: sg.SPEC_STATES.map((s) => [s, sg.stateTag(s)]),
    skill: ['mastered', 'ready', 'climb', 'full', 'misc'].map((st) => {
      const s = sk('Destruction', 80, st, 'primary');
      return { s, out: sg.skillStandText(s) };
    }),
    family: [
      { id: 'arcane', held: { id: 'x', name: 'Pyromancer' }, open: 0, possible: true, classPossible: true },
      { id: 'martial', held: null, open: 1, possible: true, classPossible: true },
      { id: 'martial', held: null, open: 3, possible: true, classPossible: true },
      { id: 'arcane', held: null, open: 0, possible: false, classPossible: false },
      { id: 'martial', held: null, open: 0, possible: false, classPossible: true },
      { id: 'arcane', held: null, open: 0, possible: true, classPossible: true },
    ].map((f) => ({ f, out: sg.familyLine(f) })),
    lines: [
      ['reach', [sk('Destruction', 100, 'ready'), sk('Alteration', 70, 'climb')], true],
      ['reach', [sk('Destruction', 40, 'climb'), sk('Alteration', 70, 'climb')], true],
      ['reach', [sk('Destruction', 100, 'mastered'), sk('Alteration', 70, 'climb')], true],
      ['reach', [sk('Destruction', 100, 'ready'), sk('Alteration', 100, 'ready')], false],
      ['ready', [sk('Destruction', 100, 'mastered'), sk('Alteration', 100, 'ready')], true],
      ['ready', [sk('Destruction', 100, 'ready'), sk('Alteration', 100, 'ready')], true],
      ['open', [], true],
      ['closed', [], true],
      ['slots', [sk('Destruction', 100, 'ready'), sk('Alteration', 90, 'climb')], true],
      ['never', [], true],
    ].map(([state, pair, on]) => {
      const p = { state, pair };
      const fam = { held: { name: 'Pyromancer' }, asleep: null, share: 1 };
      return { state, pair, on, line: sg.stateLine(fam, p, on), steps: sg.pathSteps(p) };
    }),
  };

  const legacy = [
    [true, 0.2],
    [false, 0.25],
  ].map(([online, tollShare]) => ({
    online,
    tollShare,
    out: lg.legacyModelOptions({ online, tollShare }).map((o) => ({ id: o.id, title: o.title, lines: [...o.lines] })),
  }));

  return { bounty, questlines, revenant, bars, growth, legacy };
}
