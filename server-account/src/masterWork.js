// @ts-check
// MASTER-ART (2026-10-27; bible/06-Systems/Professions-Arc.md section 57): A MASTER'S WORK, AS THE SERVICE DECIDES IT.
// The client says what it asks - the recipe, its three Perfect gems, an affix of each, the dye; the service decides the rest in one batch, as
// craftAtAnvil does: the character's Master rank, the day's one work, the recipe's goods and the catalysts (a station's,
// any origin - src/net/masterLaw.js MASTER_CATALYSTS), the roll's seed and the signed record (net/productRecord.js), a craft with gems' own. EVERY CLOCK IS AN ARGUMENT, as in accounts.js.
import { mintId, overRate } from './accounts.js';
import { claimBatch } from './stationVouchers.js';
import { dice } from './unitRoll.js';
import { signingKey } from './signing.js';
import { chainArmourOpen, gemCraftingOpen, newAffixesOpenTo } from './gemHarvest.js';
import {
  profAsks,
  profShut,
  trackRow,
  trackView,
  storeOf,
  workableSql,
  workStatements,
  silverClothOut,
  provenanceId,
  workHeld,
} from './professions.js';
import { rankOfXp, PROF_OPS_MAX, PROF_OPS_WINDOW_S } from '../../src/net/professionLaw.js';
import {
  recipeById,
  recipeInputs,
  recipeOpen,
  isChainArmour,
  makerMark,
  dyeOk,
  MASTERWORK,
  JUDGED_CLOTH,
} from '../../src/net/recipeLaw.js';
import { mintProductRecord, MINT_V_GEMCRAFT } from '../../src/net/productRecord.js';
import { affixesOfGemLines, gemLinesOf } from '../../src/net/gemCraftLaw.js';
import {
  MASTER_RANK,
  MASTER_CATALYSTS,
  masterChoiceRefusal,
  masterTrackOf,
  masterDayOf,
  rollMasterLines,
  masterLinesOfRecord,
  masterKeysOf,
} from '../../src/net/masterLaw.js';

/** Every key a Master's work of `r` spends, and how many of each: `{ key, in, cat }` - the recipe's goods and its gems
 *  (`in`) and the catalysts (`cat`), a key both ask in one row. @param {any} r @param {readonly string[]} gems */
export function masterSpends(r, gems) {
  /** @type {Map<string, { key: string, in: number, cat: number }>} */
  const by = new Map();
  for (const i of recipeInputs(r, { gems })) by.set(i.key, { key: i.key, in: (by.get(i.key)?.in ?? 0) + i.n, cat: 0 });
  for (const c of MASTER_CATALYSTS) {
    const was = by.get(c.key);
    by.set(c.key, { key: c.key, in: was?.in ?? 0, cat: (was?.cat ?? 0) + c.n });
  }
  return [...by.values()];
}

/** A row's JSON text read, or null for none. @param {string|null} text */
function readJson(text) {
  try {
    return JSON.parse(String(text));
  } catch {
    return null;
  }
}

/** The affixes a row keeps, as its record signs them: a craft with gems' form, or an older work's. @param {string|null} text */
const affixesOfRow = (text) => {
  const lines = readJson(text);
  return affixesOfGemLines(lines) ?? masterLinesOfRecord(lines);
};

/** A Master's work's answer, read back from its row: the piece (none where it is gone - disenchanted since), its affixes
 *  at the values the service rolled, and the Stores of what it spent. */
async function masterAnswer(db, player, row, nowS, extra = {}) {
  const r = recipeById(row.recipe);
  const piece = await db
    .prepare('SELECT provenance, record, maker, marked, dye FROM products WHERE provenance = ?1')
    .bind(row.provenance)
    .first();
  const lines = affixesOfRow(row.lines);
  const gems = readJson(row.gems) ?? []; // a work from before gems were asked has none
  const craft = masterTrackOf(r);
  return {
    ok: true,
    ...extra,
    master: true,
    recipe: row.recipe,
    quality: MASTERWORK,
    count: 1,
    seed: Number(row.seed),
    day: Number(row.day),
    maker: piece?.maker ?? null,
    marked: Number(piece?.marked ?? 0) === 1,
    dye: piece?.dye == null ? null : Number(piece.dye),
    xp: 0,
    first: false,
    chosen: lines ? masterKeysOf(lines) : null,
    lines,
    gems,
    pieces: piece ? [{ provenance: piece.provenance, record: piece.record }] : [],
    track: trackView(await trackRow(db, player.id, row.char_id, craft), craft, nowS),
    stores: r ? await Promise.all(masterSpends(r, gems).map((s) => storeOf(db, player.id, row.char_id, s.key))) : [],
  };
}

/** A Master's work: a Rare Masterwork of `recipe` with the three `lines` chosen, one from each of three Perfect `gems` in
 *  their order (masterLaw.js: `kind` or `kind:param`), the values the service's roll, and the maker's mark.
 *  Refused: a piece that does not hold three gems (`prof-master`), gems that are not three Perfect ones
 *  (`prof-master-gems`), lines the gems or the piece do not take (`prof-master-lines`), any while gems are closed to
 *  crafting (`prof-gems-closed`), a dye on no garment (`prof-dye`), a craft not at Master (`prof-rank`), a second work in a
 *  day (`prof-master-day`), and goods short (`stores-short`). No XP: the track is at its top. A work already made is
 *  answered whatever the switches say. */
export async function masterWork(
  ctx,
  player,
  env,
  { character, recipe: id, gems, lines, name = null, dye = null, rid } = {},
  claim = null,
) {
  const { db, nowS, rand, subtle } = ctx;
  const refused = profAsks(player, { character, rid });
  if (refused) return refused;
  const prior = await db
    .prepare('SELECT * FROM prof_masters WHERE player = ?1 AND rid = ?2')
    .bind(player.id, rid)
    .first();
  if (prior) return masterAnswer(db, player, prior, nowS, { repeat: true });
  const closed = profShut(player, env);
  if (closed) return closed;
  const r = recipeById(id);
  if (!r) return { error: 'bad-recipe' };
  const newAffixes = await newAffixesOpenTo(ctx, player, env);
  const why = masterChoiceRefusal(r, gems, lines, newAffixes);
  if (why === 'recipe') return { error: 'prof-master' };
  if (why === 'gems') return { error: 'prof-master-gems' };
  if (why) return { error: 'prof-master-lines' };
  if (!dyeOk(r, dye)) return { error: 'prof-dye' };
  if (!(await gemCraftingOpen(ctx, player, env))) return { error: 'prof-gems-closed' };
  if (isChainArmour(r) && !(await chainArmourOpen(ctx, player, env))) return { error: 'prof-chain-closed' };
  if (await overRate(ctx, `prof:${player.id}`, PROF_OPS_MAX, PROF_OPS_WINDOW_S)) return { error: 'prof-rate' };
  const craft = masterTrackOf(r);
  const track = await trackRow(db, player.id, character, craft);
  const rank = rankOfXp(Number(track?.xp ?? 0));
  if (rank < MASTER_RANK || !recipeOpen(r, rank)) return { error: 'prof-rank' };
  const day = masterDayOf(nowS);
  const maker = makerMark(name);
  const seed = Math.floor(dice(rand) * 4294967296);
  const provenance = provenanceId(rand);
  // rolled once: the record and the row keep the values, so no reader rolls today's ranges again
  const affixes = rollMasterLines(r, gems, lines, seed, newAffixes);
  if (!affixes) return { error: 'prof-master-lines' };
  const record = await mintProductRecord(
    {
      p: provenance,
      s: player.id,
      h: character,
      r: r.id,
      q: MASTERWORK,
      m: maker,
      c: seed,
      a: maker !== null,
      u: dye ?? null,
      v: MINT_V_GEMCRAFT,
      gemCraft: { affixes, marks: [], curse: null },
    },
    await signingKey(env, subtle),
    { subtle, nowS },
  );
  const nonce = mintId(rand);
  const spends = masterSpends(r, gems);
  const decided = 'EXISTS (SELECT 1 FROM prof_masters WHERE player = ?1 AND rid = ?5 AND n = ?6)';
  // ?1 player ?2 character ?3 rid ?4 day ?5 recipe ?6 provenance ?7 the affixes, as signed ?8 seed ?9 now ?10 nonce ?11 the gems; from ?12 each
  // key and its units, goods and catalysts together - a station's, any origin
  const binds = [
    player.id,
    character,
    rid,
    day,
    r.id,
    provenance,
    JSON.stringify(gemLinesOf(affixes)),
    seed,
    nowS,
    nonce,
    JSON.stringify(gems),
  ];
  const held = spends.map((s, i) => {
    const [k, n] = [`?${12 + 2 * i}`, `?${13 + 2 * i}`];
    binds.push(s.key, s.in + s.cat);
    return `${workableSql('?1', '?2', k)} >= ${n}`;
  });
  const marked = maker !== null ? 1 : 0;
  const sv = claimBatch(db, claim, { rid, n: nonce, table: 'prof_masters', at: nowS }); // a held character's fee (stationVouchers.js)
  await db.batch([
    ...sv.first,
    // THE DECISION: one a character a day (the row's UNIQUE day), every good and catalyst held as it is spent
    db
      .prepare(
        `INSERT OR IGNORE INTO prof_masters (player, rid, char_id, day, recipe, provenance, lines, seed, at, n, gems)
      SELECT ?1, ?3, ?2, ?4, ?5, ?6, ?7, ?8, ?9, ?10, ?11 WHERE ${held.join(' AND ')}${sv.held}`,
      )
      .bind(...binds),
    // the piece: its provenance, this account's, its signed record and its mark. Unlike a craft's piece it is never
    // walled (`bought_with` NULL, `loose` 0): a Master's work sells for gold or silver, whatever its goods and catalysts were
    db
      .prepare(
        `INSERT INTO products (provenance, owner, char_id, maker, recipe, template, material, quality, seed, record, made_at, marked, dye, hand, bought_with, loose)
      SELECT ?5, ?1, ?2, ?6, ?7, ?8, ?9, ?10, seed, ?11, at, ?12, ?13, NULL, NULL, 0
      FROM prof_masters WHERE player = ?1 AND rid = ?3 AND n = ?4`,
      )
      .bind(
        player.id,
        character,
        rid,
        nonce,
        provenance,
        maker,
        r.id,
        r.templateIndex,
        r.material,
        MASTERWORK,
        record,
        marked,
        dye ?? null,
      ),
    // the goods and the catalysts out, a station's way (loose, gold's, bought, then own)
    ...spends.flatMap((s) =>
      workStatements(db, {
        player: player.id,
        character,
        materialSql: '?3',
        qtySql: '?4',
        guard: decided,
        binds: [s.key, s.in + s.cat, rid, nonce],
      }),
    ),
    // WOVEN-PAYS: a cloth's bolts used, off its silver count
    ...spends
      .filter((s) => s.in > 0 && JUDGED_CLOTH.includes(s.key))
      .flatMap((s) =>
        silverClothOut(db, {
          player: player.id,
          character,
          materialSql: '?3',
          qtySql: '?4',
          guard: decided,
          binds: [s.key, s.in, rid, nonce],
        }),
      ),
    ...sv.last,
  ]);
  const made = await db
    .prepare('SELECT * FROM prof_masters WHERE player = ?1 AND rid = ?2')
    .bind(player.id, rid)
    .first();
  if (made?.n === nonce) return masterAnswer(db, player, made, nowS);
  if (made) return masterAnswer(db, player, made, nowS, { repeat: true });
  if (
    await db
      .prepare('SELECT 1 FROM prof_masters WHERE player = ?1 AND char_id = ?2 AND day = ?3')
      .bind(player.id, character, day)
      .first()
  )
    return { error: 'prof-master-day' };
  for (const s of spends) {
    const st = await storeOf(db, player.id, character, s.key);
    if (workHeld(st) < s.in + s.cat) return { error: 'stores-short', material: s.key };
  }
  return { error: 'stores-short' };
}
