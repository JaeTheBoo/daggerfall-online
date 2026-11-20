// A sigil's and a set's words and card model (client-rs/crates/dfo-items sigils) against the JS: the stages and the
// sets' records as data (sigils.json, each tier's words at each of the five stages), and the JS's answers (cases.json)
// on sigil records under every Renown, and on set pieces worn in made-up equip tables under every session state.
// Display only: the blow, the drink and the rolls are not here. Nothing from ARENA2, nothing from lootLevelGate.js.
import { mkdirSync, writeFileSync } from 'node:fs';
import { fileURLToPath } from 'node:url';
import { dirname, join } from 'node:path';

await import('./items/boot.mjs');
const src = '../../src/';
const sigil = await import(`${src}systems/sigil/sigil.js`);
const sets = await import(`${src}systems/sigil/sigilSets.js`);
const reach = await import(`${src}systems/sigil/setReach.js`);
const { createEquipTable } = await import(`${src}characters/equipTable.js`);

const out = join(dirname(fileURLToPath(import.meta.url)), 'fixtures', 'sigils');
mkdirSync(out, { recursive: true });

const STAGES = [0, 1, 2, 3, 4];
const data = {
  stages: sigil.SIGIL_STAGES,
  setIds: sigil.SIGIL_SET_IDS,
  sets: Object.values(sets.SIGIL_SETS).map((s) => ({
    id: s.id,
    name: s.name,
    prince: s.prince,
    colour: s.colour,
    aetheric: s.aetheric,
    raid: 'raid' in s ? s.raid : null,
    role: s.role,
    tiers: s.tiers.map((t) => ({
      at: t.at,
      key: t.key,
      name: t.name,
      stages: STAGES.map((st) => {
        const values = sets.tierValues(t, st);
        return { values: Object.entries(values), text: t.text(values), brief: t.brief(values) };
      }),
    })),
  })),
};
writeFileSync(join(out, 'sigils.json'), JSON.stringify(data));

let seed = 0x51617;
const rnd = () => {
  seed = (seed + 0x6d2b79f5) >>> 0;
  let t = seed;
  t = Math.imul(t ^ (t >>> 15), t | 1);
  t ^= t + Math.imul(t ^ (t >>> 7), t | 61);
  return ((t ^ (t >>> 14)) >>> 0) / 4294967296;
};
const pick = (a) => a[Math.floor(rnd() * a.length)];
const xps = [0, 1, 4999, 5000, 7420, 12500, 22499, 22500, 37499, 37500, 37501, -1, 2.5, '5000'];

// ---- the session: offline, online with no Renown yet, online at a Renown, in a duel -------------------------------
const RENOWNS = [null, 1, 5, 10, 19, 20, 29, 30, 40, 100];
const session = (renown, dueling = false) => {
  sigil.setSigilOnline(renown !== 'offline');
  sigil.setSigilRenown(typeof renown === 'number' ? renown : 0);
  sigil.setSigilDueling(dueling);
};

// ---- a sigil's words ------------------------------------------------------------------------------------------------
const records = [null, 5, {}, { power: 5, party: 1, xp: 0 }, { set: 'dagon', party: 1, xp: 0 }, { power: 13, party: 1, xp: 0 }];
for (let i = 0; i < 120; i++) {
  const s = { party: pick([1, 2, 3, 7, 8, 0, 1.5]), xp: pick(xps) };
  if (rnd() < 0.8) s.power = pick([1, 2, 5, 7, 12, 3, 0, 13, 2.5]);
  if (rnd() < 0.4) s.set = pick([...sigil.SIGIL_SET_IDS, 'nope']);
  records.push(s);
}
const sigilCases = [];
for (const s of records)
  for (const r of RENOWNS) {
    session(r);
    const item = { group: 'Weapons', templateIndex: 120, sigil: s };
    const view = sigil.sigilView(item);
    sigilCases.push({
      sigil: JSON.stringify(s),
      renown: r,
      lines: sigil.sigilLines(item),
      view: view && { ...view, stages: view.stages.map((st) => [st.grown, st.awake]) },
      progress: sigil.sigilProgressText(view),
    });
  }

const rises = RENOWNS.map((r) => {
  session(r);
  return [r, [0, 1, 2, 3, 4, 5].map((k) => sigil.sigilRiseLine('Longsword', k))];
});

// ---- a set's words, worn ---------------------------------------------------------------------------------------------
const BODY = [
  [12, 107],
  [13, 105],
  [15, 104],
  [18, 102],
  [20, 106],
  [23, 103],
  [26, 108],
];
const piece = (group, templateIndex, ids) => {
  const it = { group, templateIndex, sigil: { set: pick(ids), party: pick([1, 1, 4]), xp: pick(xps.slice(0, 11)) } };
  if (group === 'Weapons' && rnd() < 0.5) it.sigil.power = pick([3, 7, 12]);
  return it;
};
const setCases = [];
for (let n = 0; n < 120; n++) {
  const ids = [pick(sigil.SIGIL_SET_IDS), pick(sigil.SIGIL_SET_IDS)];
  const slots = new Array(27).fill(null);
  for (const [slot, tpl] of BODY) if (rnd() < 0.7) slots[slot] = rnd() < 0.85 ? piece('Armor', tpl, ids) : { group: 'Armor', templateIndex: tpl };
  if (rnd() < 0.5) slots[21] = rnd() < 0.6 ? piece('Armor', pick([109, 110, 111, 112]), ids) : piece('Weapons', 120, ids);
  if (rnd() < 0.7) slots[19] = piece('Weapons', pick([113, 120, 131]), ids);
  if (rnd() < 0.1) slots[4] = piece('Jewellery', 133, ids);
  const wearer = { equip: createEquipTable() };
  slots.forEach((it, i) => (wearer.equip.slots[i] = it));
  const renown = pick(['offline', ...RENOWNS]);
  const dueling = rnd() < 0.15;
  session(renown, dueling);
  reach._resetSetReachForTests();
  const recorded = Object.fromEntries(ids.filter(() => rnd() < 0.4).map((id) => [id, pick([0, 1, 2, 3, 4])]));
  reach.validReachRecord({ reach: recorded });
  if (Object.keys(recorded).length) reach.noteReach(new Map(Object.entries(recorded).map(([id, r]) => [id, [r, r]])));
  // a card asked of each worn piece, and of one carried in the pack
  const carried = piece('Armor', 102, ids);
  const asked = [...slots.map((it, i) => [i, it]).filter(([, it]) => it), [-1, carried]];
  setCases.push({
    slots: slots.map((it) => (it ? JSON.stringify(it) : null)),
    carried: JSON.stringify(carried),
    online: renown !== 'offline',
    renown: typeof renown === 'number' ? renown : null,
    dueling,
    recorded,
    asks: asked.map(([slot, item]) => {
      const v = sets.setCardView(item, wearer);
      const card = v && {
        ...v,
        heldPiece: v.heldPiece ? slots.indexOf(v.heldPiece) : null,
        tiers: v.tiers.map((t) => [t.awake, t.text, t.full, t.brief, t.recover]),
        pieces: (sets.wornSetPieces(wearer).get(v.id) ?? []).map((p) => slots.indexOf(p)),
      };
      return { slot, card, lines: sets.setLines(item, wearer), sigilLines: sets.setSigilLines(item) };
    }),
    rises: ids.map((id) => [id, [0, 1, 2, 3, 4, 5].map((k) => sets.setRiseLine(id, k))]),
  });
}
session('offline');
reach._resetSetReachForTests();

writeFileSync(join(out, 'cases.json'), JSON.stringify({ sigils: sigilCases, rises, sets: setCases }));
