// systems/item/craftAsk.js against the Rust (crates/dfo-rulese files::craft_ask): the presses the Reforge's window and
// the pack ask of the realm where acts go through a home. A fake home records each act sent (the money act's random id
// `i` left out) and refuses it; a salvage's parts are answered with the pieces the home broke. Each case's inputs are
// what the press reads off the page: its own refusal (reforge.js and the curse and codex laws, called as the press
// calls them), the piece's uid, the cook's stage and the enchant's minute.
import { ruleseCases, mulberry32 } from './cases.mjs';
await import('../items/boot.mjs');
const src = '../../../src/';
const F = await import(`${src}systems/reforge.js`);
const R = await import(`${src}systems/loot/lootRarity.js`);
const A = await import(`${src}systems/item/craftAsk.js`);
const acts = await import(`${src}systems/realmActs.js`);
const { setPref } = await import(`${src}systems/uiPrefs.js`);
const { setItemFields } = await import(`${src}systems/item/itemTemplates.js`);
const { liftRefusal } = await import(`${src}systems/loot/lootCurse.js`);
const { imprintRefusal } = await import(`${src}systems/loot/lootCodex.js`);
const { foodStage } = await import(`${src}systems/survival/food.js`);
const { stacks, stackKeyOf } = await import(`${src}net/realm/pieceBook.js`);
const { welkyndShards } = await import(`${src}systems/gate/gateSpoils.js`);
const { mintGem } = await import(`${src}systems/gems.js`);

setPref(R.LOOT_RARITY_KEY, true);
const { add, write } = ruleseCases();
const r = mulberry32(53);
const pick = (a) => a[Math.floor(r() * a.length)];
const range = (a, b) => Array.from({ length: b - a + 1 }, (_, i) => a + i);
const hex = () => Array.from({ length: 16 }, () => '0123456789abcdef'[Math.floor(r() * 16)]).join('');
const corpus = [];
for (const ti of range(113, 130)) corpus.push({ group: 'Weapons', templateIndex: ti, material: pick([0, 3, 6]) });
for (const ti of range(102, 112)) corpus.push({ group: 'Armor', templateIndex: ti, material: pick([0, 256, 515]) });
let seed = 1;
function piece() {
  const it = setItemFields(structuredClone(pick(corpus)));
  const tier = pick(['magic', 'rare', 'rare', 'legendary', null]);
  if (tier) R.applyRarity(it, tier, mulberry32(seed++));
  it.isIdentified = r() < 0.9;
  if (r() < 0.6) it.sockets = Array.from({ length: 1 + Math.floor(r() * 3) }, () => (r() < 0.5 ? 'empty' : pick(R.ALL_GEM_IDS)));
  if (r() < 0.1) it.cursed = { type: 'ItemDeteriorates', param: 1 };
  const u = r();
  if (u < 0.75) it.uid = hex();
  else if (u < 0.85) it.uid = pick(['ABCDEF0123456789', 'abc', 5]);
  return it;
}

const sent = [];
let answer = () => ({ ok: false, why: 'nope' });
const home = { act: (k, a, tracked) => { const { i: _i, ...rest } = a; sent.push([k, rest]); return tracked(answer(k, a), false); } };
const payer = { items: [], goldPieces: 90000, chargenDone: true, skills: [] };
acts.setActHome(home, payer);
const presses = A.craftPresses({ payer: () => payer, lift: () => {}, imprint: () => {} });
const uidOk = (it) => typeof it?.uid === 'string' && /^[0-9a-f]{16}$/.test(it.uid);

const seen = {};
for (let n = 0; n < 4000; n++) {
  const gem = pick(R.ALL_GEM_IDS);
  payer.items = [...Array.from({ length: 3 }, piece), ...(r() < 0.8 ? [welkyndShards(99), mintGem(gem)] : [])];
  const it = payer.items[0];
  const line = it.affixes?.length && r() < 0.8 ? Math.floor(r() * it.affixes.length) : pick([0, 1, 3]);
  const at = pick([null, null, 0, 1]);
  const kind = pick(['reforge', 'hone', 'imbue', 'setGem', 'unsetGem', 'extractGem', 'lift', 'imprint']);
  const why = {
    reforge: () => F.reforgeRefusal(it, line, payer), hone: () => F.honeRefusal(it, line, payer), imbue: () => F.imbueRefusal(it, payer),
    setGem: () => F.setGemRefusal(it, gem, payer, at), unsetGem: () => F.unsetGemRefusal(it, at), extractGem: () => F.extractGemRefusal(it, payer, at),
    lift: () => liftRefusal(it, payer), imprint: () => imprintRefusal(it, 'the-codex-1', payer),
  }[kind]();
  const call = {
    reforge: () => presses.reforge(it, line), hone: () => presses.hone(it, line), imbue: () => presses.imbue(it),
    setGem: () => presses.setGem(it, gem, at), unsetGem: () => presses.unsetGem(it, at), extractGem: () => presses.extractGem(it, at),
    lift: () => presses.lift(it), imprint: () => presses.imprint(it, 'the-codex-1'),
  }[kind];
  sent.length = 0;
  const out = await call();
  if (!out || typeof out.ok !== 'boolean') throw new Error(`${kind}: no answer`);
  const gated = !!why || !uidOk(it);
  // each press kept until it has a few of each answer: most random pieces are refused by the page's own law
  const tally = (seen[`${kind}:${gated}`] = (seen[`${kind}:${gated}`] ?? 0) + 1);
  if (tally > (gated ? 12 : 6)) continue;
  add('press', [kind, why ?? null, it.uid ?? null, line, at, gem, 'the-codex-1', !gated && sent.length === 0],
    { gate: gated ? out : null, sent: sent[0] ?? null });
}

// the salvage: parts of SERVICE_PIECES_MOST, the home breaking all but each part's first piece, or refusing a part
for (let n = 0; n < 30; n++) {
  const list = Array.from({ length: 1 + Math.floor(r() * 40) }, piece);
  if (r() < 0.3) list.push(list[0], list[1] ?? list[0]);
  const refuseAt = r() < 0.3 ? 1 : -1;
  let part = 0;
  answer = (k, a) => (k !== 'salvage' ? { ok: false, why: 'nope' } : part++ === refuseAt ? { ok: false, why: 'nope' } : { ok: true });
  payer.items = [...new Set(list)];
  const ins = [...new Set(list)].map((it) => [it.uid ?? null, F.salvageRefusal(it) ?? null, F.salvageShards(it)]);
  const idx = list.map((it) => [...new Set(list)].indexOf(it));
  // the home's answer names the pieces it broke: every uid of the part but its first
  let asked = 0;
  home.act = (k, a, tracked) => {
    const { i: _i, ...rest } = a;
    sent.push([k, rest]);
    const ans = answer(k, a);
    if (ans.ok) ans.pc = { x: a.u.slice(1) };
    asked++;
    return tracked(ans, false);
  };
  sent.length = 0;
  const one = n % 5 === 0;
  const out = one ? await presses.salvage(list[0]) : await presses.salvageAll(list);
  const shown = one ? out : { ...out, refused: out.refused.map((x) => ({ item: [...new Set(list)].indexOf(x.item), reason: x.reason })) };
  add(one ? 'salvageOne' : 'salvageAll', [one ? [ins[0]] : ins, one ? [0] : idx, refuseAt], { out: shown, sent: sent.map((s) => s[1]) });
  void asked;
}
home.act = (k, a, tracked) => { const { i: _i, ...rest } = a; sent.push([k, rest]); return tracked({ ok: false, why: 'nope' }, false); };
answer = () => ({ ok: false, why: 'nope' });

// the potion maker's mix, a cook at a fire, the Item Maker's enchant
for (const c of [[], [{ templateIndex: 3, group: 'Ingredients' }, { templateIndex: 9, group: 'PlantIngredients1' }]]) {
  sent.length = 0;
  const m = presses.mix(c);
  await m.answer;
  add('mix', [c.map((it) => [it.templateIndex, it.group])], { wait: m.wait, sent: sent[0] ?? null });
}
for (const raw of [{ templateIndex: 22, group: 'Food', foodStage: 0 }, { templateIndex: 23, group: 'Food', spoilage: 3 }]) for (const w of ['i', 'b']) {
  sent.length = 0;
  await presses.cook(raw, w);
  add('cook', [raw.templateIndex, raw.group, foodStage(raw), w], sent[0] ?? null);
}
const picks = [[{ type: 'ExtraSpellPts', param: 3 }], []];
for (const it of [piece(), piece(), { group: 'Ingredients', templateIndex: 3, stackCount: 4 }, { group: 'Weapons', templateIndex: 113 }])
  for (const o of [{}, { name: 'Edge', discount: 0.2 }, { name: '', discount: 0 }]) {
    sent.length = 0;
    const out = await presses.enchant(it, picks[0], o);
    const ref = uidOk(it) ? 'u' : stacks(it) ? 'k' : null;
    add('enchant', [ref, uidOk(it) ? it.uid : ref === 'k' ? stackKeyOf(it) : null, picks[0], o.name ?? null, o.discount ?? 0, sent[0]?.[1]?.m ?? null],
      { gate: ref ? null : out, sent: sent[0] ?? null });
  }
acts.setActHome(null);
console.log(`rulese files_craft_ask: ${write('files_craft_ask.json')} cases`);
