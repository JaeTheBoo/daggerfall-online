// The play tour, a page's own number on a foe the server holds in a cell (game-server/src/ledFoes.js ledDeclared). The
// server rolls the seat's own shafts and spells itself, so under GS_DECLARED=refuse a number the page tells stands
// only where the server backs it: a fall stands as the drop the server saw, and a bare reason is refused.
import { test } from 'node:test';
import assert from 'node:assert/strict';
import { CELL, CELL_HOME } from '../../tools/lib/playStage.mjs';
import { staged, skip, honest, heldFoe, refusedBlowsFor, NAMES } from '../../tools/lib/playTour.mjs';
import { BLOW_REFUSALS } from '../../game-server/src/refusalTally.js';
import { GS_TOLD_WHY } from '../../src/net/gsWire.js';

const ORC = 7;

/** The page tells `dmg` on its held foe `h`, with `why` where it names one and its proof: the health the server's foe lost. */
async function tells(stage, bot, h, dmg, why = null, proof = {}) {
  const theirs = stage.serverFoe(CELL, `x${h.i}`);
  const was = theirs.entity.health;
  bot._say({ t: 'hit', i: h.i, xs: 1, kind: 'spell', dmg, ...(why ? { wy: GS_TOLD_WHY.indexOf(why) } : {}), ...proof }, stage.clock.now);
  await stage.tick(6);
  return was - theirs.entity.health;
}

for (const declared of ['log', 'refuse']) {
  const refuse = declared === 'refuse';
  test(`play tour: under GS_DECLARED=${declared} a page’s own spell number and a bare reason on a held orc ${refuse ? 'are refused' : 'stand, logged'}, and a fall the server saw stands`, { skip, timeout: 120_000 }, async (t) => {
    const stage = await staged(t, { declared });
    const mage = await stage.enter({ name: NAMES.mage, room: CELL, character: { kind: 'mage', health: 2000 }, home: CELL_HOME });
    const at = mage.at();
    const orc = await heldFoe(stage, mage, { m: ORC, at: [at[0] + 6, at[1], at[2]], leads: 'stay', asks: false });
    stage.serverFoe(CELL, `x${orc.i}`).entity.maxHealth = stage.serverFoe(CELL, `x${orc.i}`).entity.health = 10_000;
    await stage.tick(10);
    const own = await tells(stage, mage, orc, 25);
    const bare = await tells(stage, mage, orc, 7, 'world');
    // the page lifts its orc and lets it fall, reporting it as it goes
    orc.at[1] = at[1] + 12;
    await stage.tick(4);
    orc.at[1] = at[1];
    await stage.tick(4);
    const fall = await tells(stage, mage, orc, 20, 'world', { fl: 1 });
    t.diagnostic(`its own number took ${own}, a bare reason's ${bare}, a fall's ${fall}`);
    assert.deepEqual([own, bare, fall], refuse ? [0, 0, 20] : [25, 7, 20]);
    const said = stage.lines.map((l) => l.line).filter((l) => l.startsWith('declared: '));
    const head = `declared: ${NAMES.mage} in ${CELL} told`;
    assert.deepEqual(said, [
      `${head} 25 on led foe ${orc.i} as its own spell: ${refuse ? 'refused' : 'stands'}`,
      `${head} 7 on led foe ${orc.i} as spell (world): ${refuse ? 'refused' : 'stands'}`,
      `${head} 20 on led foe ${orc.i} as spell (world): ${refuse ? 'stands as the fall it saw, 20' : 'stands'}`,
    ]);
    honest(t, stage, { allow: [/^declared: /, ...refusedBlowsFor(BLOW_REFUSALS.unbackedNumber), /damage on led foes as its page said/] });
  });
}
