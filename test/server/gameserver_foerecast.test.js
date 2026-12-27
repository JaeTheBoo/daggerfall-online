// A foe's choice of spell against a seat the server already holds (game-server/src/spells.js decide). The chooser's
// veto reads what stands on its target (effects.js effectsAlreadyOnTarget). Where the server lands a foe's spell,
// that is the seat's live list, so a foe casts no Paralysis, Sleep or Silence at a seat that has it: the hold is
// not put back to full, and the player reads no "Save versus spell made." while still held.
import { test } from 'node:test';
import assert from 'node:assert/strict';
import { openRoom, skip, CEMETERY } from './spellSeats.mjs';
import { setEnemySpells } from '../../src/systems/enemySpells.js';
import { EnemyCaster } from '../../src/characters/enemy/enemyCasting.js';
import { effectsAlreadyOnTarget } from '../../src/systems/effects.js';
import { GS_LINGER } from '../../src/net/gsWire.js';

const SILENCE = 23;
const PARALYSIS = 50;
const SLEEP = 51;

function seeded(seed = 11) {
  let s = seed >>> 0;
  return () => {
    s = (Math.imul(s, 1664525) + 1013904223) >>> 0;
    return s / 2 ** 32;
  };
}

/** A seat in the cemetery and one foe beside it that casts `spell` alone, as the room's own brain decides. */
async function hunted(t, spell, { foeSpells = 'server' } = {}) {
  const R = await openRoom(CEMETERY, { foeSpells });
  t.after(() => R.close());
  const ana = await R.enter('Ana', { character: { health: 5000 } });
  ana.stand(R.spot(0));
  R.step();
  const foes = R.foes;
  foes.rolls = seeded();
  const f = foes.foes.find((x) => !x.dead);
  for (const x of foes.foes) if (x !== f) x.dead = true;
  const at = ana.seat.shadow.motor.pos;
  f.ai.feet[0] = at[0] + 1.2;
  f.ai.feet[1] = at[1];
  f.ai.feet[2] = at[2];
  f.trailN = 0;
  f.entity.health = f.entity.maxHealth = 5000;
  f.entity.spells = [];
  setEnemySpells(f.entity, [spell], foes.spells.book);
  f.entity.magicka = f.entity.maxMagicka = 100_000;
  f.caster = new EnemyCaster(f.entity, foes.rolls);
  /**
   * One tick in which the foe's turn to strike has come, as its tactics hand it one: in reach, in sight, its melee
   * timer run out. The room's own decision is asked, and then the room steps.
   */
  const turn = () => {
    Object.assign(f.ai, { _tacStrike: true, inSight: true, detected: true, giveUpTimer: 200, _dist: 1.2 });
    f.attack.meleeTimer = 0;
    foes.spells.decide(f, { seat: ana.seat, feet: ana.seat.shadow.motor.pos, height: 1.8 }, 0.05);
    R.step();
  };
  return { R, ana, f, foes, magic: foes.spells.magic, turn };
}

for (const [spell, name, code] of [[PARALYSIS, 'Paralysis', GS_LINGER.paralyze], [SILENCE, 'Silence', GS_LINGER.silenced]]) {
  test(`a foe that cast ${name} on a seat casts it again only once the server’s hold has ended`, { skip }, async (t) => {
    const { R, ana, f, magic, turn } = await hunted(t, spell);
    const lingers = () => magic.lingering(magic.of(ana.seat, R.clock.now)).some((r) => r[0] === code);
    // until one takes: a cast the seat saved against leaves nothing, and the foe is free to try again
    for (let k = 0; k < 4000 && !lingers(); k++) turn();
    assert.ok(lingers(), `the ${name} took after ${f.castN} casts`);
    const casts = f.castN;
    const told = ana.heard.filter((x) => x.t === 'harm' && x.sp === spell).length;
    let ticks = 0;
    for (; ticks < 4000 && lingers(); ticks++) {
      turn();
      assert.equal(f.castN, casts, `no cast while the seat is held (tick ${ticks})`);
    }
    assert.ok(ticks > 40, `it held for a while (${ticks} ticks)`);
    assert.equal(ana.heard.filter((x) => x.t === 'harm' && x.sp === spell).length, told, 'and the seat was sent no second landing');
    // free again, the foe casts it again
    for (let k = 0; k < 4000 && f.castN === casts; k++) turn();
    assert.ok(f.castN > casts, 'once the hold ended the foe cast again');
  });
}

test('the chooser is handed the seat’s live target where the server lands a foe’s spell, and its sheet where the page does', { skip }, async (t) => {
  const served = await hunted(t, SLEEP);
  const seen = [];
  const watch = (P) => (P.f.caster = { update: (_dt, _ai, _attack, _feet, target) => (seen.push(target), null), canCastRangedSpell: () => false });
  watch(served);
  for (let k = 0; k < 4 && !seen.length; k++) served.R.step();
  const live = served.magic.of(served.ana.seat, served.R.clock.now).target;
  assert.equal(seen[0], live, 'the target a foe’s spell lands on');
  const sleep = served.foes.spells.book.get(SLEEP);
  assert.equal(effectsAlreadyOnTarget(sleep, seen[0]), false);
  live.activeEffects.push({ kind: 'continuousDamageFatigue', roundsRemaining: 3 });
  assert.equal(effectsAlreadyOnTarget(sleep, seen[0]), true, 'what the server holds is what the veto reads');
  assert.equal(effectsAlreadyOnTarget(sleep, served.ana.seat.sheet), false, 'the record’s saved list knows nothing of it');
  // a room whose pages land a foe's spell: the server hears nothing of what one left, and the chooser reads the sheet
  const paged = await hunted(t, SLEEP, { foeSpells: 'page' });
  seen.length = 0;
  watch(paged);
  for (let k = 0; k < 4 && !seen.length; k++) paged.R.step();
  assert.deepEqual([paged.foes.spells.landsFoes, seen[0] === paged.ana.seat.sheet], [false, true]);
});
