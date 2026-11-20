// siteServed.js (chestServed, remainsServed) and questData.js's quest pack against the Rust (crates/dfo-rulesg
// site_served, quest_pack).
//
// siteServed runs on the real spoilHome.js with a stubbed home session: no home, a home still asked (undefined), one
// that refuses (null), one that holds no rules (OWN: the page's own), and rolls with items and gold, with and without
// a slot key. Each case records the stub's request, so the Rust checks the receipt and the terms too.
//
// questData.js reads its folders through Vite's import.meta.glob, which Node has no part of: the pack below mirrors
// loadQuestPack line for line with node:fs in place of the glob (each folder's *.txt sorted by name, Vite's order),
// and runs the same patch functions. Per quest it keeps a hash of the lines (FNV-1a 64 over their UTF-8, joined by
// '\n') with the questlines on and off; the lines live in vendor/ and src/, never in the fixture.
await import('../items/boot.mjs');
import { readdirSync, readFileSync, statSync } from 'node:fs';
import { fileURLToPath } from 'node:url';
import { dirname, join } from 'node:path';
const src = '../../../src/';
const { chestServed, remainsServed } = await import(`${src}scenes/livingWorld/siteServed.js`);
const { setSpoilHome } = await import(`${src}systems/spoilHome.js`);
const { coinOriginOf } = await import(`${src}systems/coinOrigin.js`);
const { applyForageFix } = await import(`${src}systems/foraging/foragingLaw.js`);
const { applyQuestPatches, QUEST_PATCHES } = await import(`${src}systems/quest/questPatches.js`);
const { questlineLines } = await import(`${src}systems/questlines/qlPatches.js`);
const { t } = await import(`${src}systems/textManager.js`);
const { rulesgCases } = await import('./cases.mjs');

const { add, write } = rulesgCases();

// ── siteServed ──
const shown = (out) => (out === undefined ? 'asking' : out === null ? null : JSON.parse(JSON.stringify(out.map((it) => [it, coinOriginOf(it)]))));
const settle = async () => {
  for (let i = 0; i < 5; i++) await new Promise((r) => setImmediate(r));
};
const LS = [
  { kind: 'item', item: { name: 'Ring', n: 1 } },
  { kind: 'gold', gold: 25, key: 's1' },
  { kind: 'gold', gold: 7 },
  { kind: 'gold', gold: 0 },
  { kind: 'gold', gold: 1.5 },
  { kind: 'gold', gold: '3' },
  { kind: 'gold', gold: 9, key: 4 },
  { kind: 'item', item: null },
  { kind: 'item', item: 'sword' },
  { kind: 'thing' },
  null,
  { kind: 'item', item: [1, 2] },
];
const ANSWERS = { none: null, refused: { ok: false, why: 'sign' }, own: { why: 'off' }, roll: { ok: true, ls: LS }, empty: { ok: true, ls: [] } };
add('stubAnswers', [], ANSWERS);
const OWN_ITEMS = [{ name: 'own', n: 2 }, { group: 'Currency', templateIndex: 0, stackCount: 3 }];
const trips = (n) => Array.from({ length: n }, (_, i) => ({ q: 1 + i * 3, kind: ['merchant', 'carter', 'pedlar', 'guard', undefined][i % 5] }));
const residents = [
  { id: 'lw:1', name: 'Aldo', cls: 128, sex: 'male', town: 1234, home: 3 },
  { name: 'X'.repeat(70), cls: 3.7, sex: 'female', town: -1, home: 2.5 },
  { id: 'i'.repeat(60) + '\u{1F600}' + 'j'.repeat(9), cls: -2, town: 2 ** 33 + 5, home: -1 },
];
async function site(kind, answer, args, run) {
  let req = null;
  setSpoilHome(answer === 'off' ? null : { spoil: async (r) => ((req = r), ANSWERS[answer]) });
  const first = shown(run());
  await settle();
  const second = shown(run());
  setSpoilHome(null);
  add(kind, [answer, ...args], [first, req, second]);
}
for (const answer of ['off', 'refused', 'own', 'roll', 'empty']) {
  for (const n of [0, 1, 3, 10]) {
    const robbed = trips(n);
    // CARAVAN_QUALITY(tr) is its own function (dfo-society caravan_quality): the trips carry it as `q`
    const take = { items: OWN_ITEMS, robbed: robbed.map((tr) => ({ ...tr, from: { blocks: (tr.q - 6) * 4 } })) };
    await site('chestServed', answer, [`band:${n}`, OWN_ITEMS, robbed.map((tr) => [Math.max(1, Math.min(20, tr.q)), tr.kind ?? null])], () => chestServed(`band:${n}`, take));
  }
  for (const [i, res] of residents.entries()) {
    const key = i === 2 ? 'k'.repeat(1030) : `remains:${i}`;
    await site('remainsServed', answer, [{ ...res }, key, OWN_ITEMS], () => remainsServed(res, key, () => OWN_ITEMS.map((it) => ({ ...it }))));
  }
}

// ── the quest pack ──
const root = join(dirname(fileURLToPath(import.meta.url)), '..', '..', '..');
const folder = (dir) => {
  let names = [];
  try {
    names = readdirSync(join(root, dir));
  } catch {
    return [];
  }
  return names
    .filter((n) => n.endsWith('.txt') && !n.startsWith('.') && statSync(join(root, dir, n)).isFile())
    .sort()
    .map((n) => [`/${dir}/${n}`, readFileSync(join(root, dir, n), 'utf8')]);
};
const stripBom = (s) => s.replace(/^﻿/, '');
const baseName = (path) => path.split('/').pop().replace(/\.txt$/, '');
const tableFiles = folder('vendor/dfu-quests/Tables');
const questFiles = folder('vendor/dfu-quests/Quests');
const modQuestFiles = ['vendor/roleplay-realism/Quests', 'vendor/warm-ashes-ships/Quests', 'vendor/foraging/Quests', 'src/systems/questlines/quests', 'src/systems/starts/quests'].flatMap(folder);
// loadQuestPack, with each `await load()` read as the file's text
const tables = new Map();
for (const [path, text] of tableFiles) tables.set(baseName(path), stripBom(text));
const quests = new Map();
const patchable = new Map();
for (const [path, raw] of questFiles) {
  const name = baseName(path);
  const text = stripBom(raw);
  if (QUEST_PATCHES[name]) patchable.set(name, text);
  quests.set(name, text.split(/\r?\n/));
}
for (const [path, raw] of modQuestFiles) {
  const name = baseName(path);
  const text = stripBom(raw);
  let patched = text;
  if (path.includes('/vendor/foraging/')) {
    try {
      patched = applyForageFix(name, text);
    } catch (e) {
      console.warn(`[questData] ${e.message} - loaded as shipped`);
    }
  }
  if (name.startsWith('QuestList-')) tables.set(name, patched);
  else {
    quests.set(name, patched.split(/\r?\n/));
    patchable.delete(name);
  }
}
const patchedLines = (name, text) => {
  try {
    return applyQuestPatches(name, text).split(/\r?\n/);
  } catch {
    return null;
  }
};
const getQuestSourceLines = (name, questlines) =>
  questlineLines(name, (patchable.has(name) ? patchedLines(name, patchable.get(name)) : null) ?? quests.get(name) ?? null, questlines);

const enc = new TextEncoder();
const fnv = (s) => {
  let h = 0xcbf29ce484222325n;
  for (const b of enc.encode(s)) h = ((h ^ BigInt(b)) * 0x100000001b3n) & 0xffffffffffffffffn;
  return h.toString(16).padStart(16, '0');
};
const linesHash = (lines) => (lines === null ? null : [lines.length, fnv(lines.join('\n'))]);

// the possessed child's entry as the player's language words it; null: the language has no words of its own and the
// patch's English is read (SHAM_TRAIL_EN, not exported: the C0B00Y02 hashes prove the Rust holds the same words)
const said = t('quest.possessedChild.shamTrail', '\u0000');
const sham = said === '\u0000' ? null : said;
const names = [...quests.keys()].sort();
add('questPack', [sham], {
  count: quests.size,
  tables: [...tables].map(([n, text]) => [n, fnv(text)]),
  lists: [...tables.keys()].filter((n) => n.startsWith('QuestList-')).map((n) => n.slice('QuestList-'.length)),
});
for (const name of [...names, 'NO_SUCH_QUEST']) add('questLines', [name, sham], [linesHash(getQuestSourceLines(name, true)), linesHash(getQuestSourceLines(name, false))]);

console.log(`rulesg e_site_pack: ${write('e_site_pack.json')} cases`);
