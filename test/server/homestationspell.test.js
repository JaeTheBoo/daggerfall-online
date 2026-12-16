// The Spell Maker at a home's or a caravan's spellmaking station, played under `claims on` over the real vault, account
// service, judge and home (tools/lib/redHome.mjs openRealm). A private house and a caravan are rooms the relay never
// seats, so the spell is asked with no seat, and the home prices it plain (homeActs.js actArgs): a page that names the
// Ascendant band or a hall pays what an honest station's page pays. From a dungeon the spell is refused.
import { test } from 'node:test';
import assert from 'node:assert/strict';
import { existsSync } from 'node:fs';
import { openRealm } from '../../tools/lib/redHome.mjs';
import { SPELLBOOK_TEMPLATE_INDEX, blankEffectSettings } from '../../src/systems/spell/spellMaker.js';

const ARENA2 = process.env.ARENA2_PATH;
const skip = !ARENA2 || !existsSync(ARENA2) ? 'ARENA2_PATH not set (sh tools/fetch-data.sh)' : false;
/** The starting dungeon (tools/lib/redDoors.mjs). */
const DUNGEON = 'dungeon:m187853213';
/** A one-effect spell as the maker's window asks it (ui/spell/spellMakerWindow.js _buy). */
const SPELL = { e: [[4, 0, ...Object.values(blankEffectSettings())]], r: 2, l: 0, m: 'Spark', c: 1 };

/** A spell maker with a spellbook and gold, sitting in `seat` (null: nowhere). */
async function maker(/** @type {any} */ realm, seat = /** @type {string | null} */ (null)) {
  const x = await realm.character({ kind: null, gold: 50_000, items: [{ group: 'MiscItems', templateIndex: SPELLBOOK_TEMPLATE_INDEX }] });
  if (seat) await x.seat(seat);
  /** The spell asked with `a`: its answer and the gold it took. */
  const make = async (/** @type {any} */ a = {}) => {
    const g = x.gold();
    const r = await x.act('spellMake', { ...SPELL, f: 1, ...a });
    return { r, paid: g - x.gold(), made: (x.H.home.held ? JSON.parse(x.H.home.held.save).spells ?? [] : []).some((/** @type {any} */ sp) => sp?.name === SPELL.m) };
  };
  return { x, make };
}

test("the spell maker at a station: a private house or a caravan is no seat the relay tells, and the spell is made at the plain price; a page naming the Ascendant band or a hall pays the same; from a dungeon it is refused and nothing taken (mutants: a station's act asked again; the page's band kept at a station)", { skip }, async (t) => {
  const realm = await openRealm({ arena2: /** @type {string} */ (ARENA2) });
  t.after(() => realm.release());
  const honest = await (await maker(realm)).make();
  assert.equal(honest.r?.ok, true, JSON.stringify(honest.r));
  assert.ok(honest.paid > 0, 'the plain price taken');
  assert.ok(honest.made, 'the spell is in the book');
  const forged = await (await maker(realm)).make({ f: 0.8, g: 'MagesGuild' });
  assert.equal(forged.r?.ok, true, JSON.stringify(forged.r));
  assert.equal(forged.paid, honest.paid, "the plain price, not the page's Ascendant band");
  const away = await (await maker(realm, DUNGEON)).make();
  assert.deepEqual([away.r?.ok, away.r?.why, away.paid, away.made], [false, 'seat', 0, false], JSON.stringify(away.r));
});
