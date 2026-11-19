// The body's own moves (tools/sprite-forge/agility.py): the run, the crouch, still and walking, the jump, and the
// climbing - the hang, the shimmy, the climb, the mantle and the vault - drawn on both grown bodies.
//
//   - each move drawn on both bodies with its frames, the bare body in all of them
//   - the climbing's hands are on the wall: no weapon, staff or instrument held in it; the run, the crouch and the
//     jump hold every weapon a walk holds
//   - what is worn rides every move: each garment, armour piece and hair a walk draws, the sheaths, the quiver and a
//     slung shield; an empty sheath where the blade is in the fist
//   - no class look's own moves name them but the run, last, which a pursuing foe plays: the rest are the player's
//   - both fists close in the held moves: a pair's second blade and a torch are held in the left; a torch is drawn in
//     its own moves alone (torch3p.py), never on the wall, and the blades' sheaths beside it at rest
// FORGE_LOOKS reads a trial render's index (layers.py --out <dir>) in place of the game's.
import '../../modsOff.js';
import { test } from 'node:test';
import assert from 'node:assert/strict';
import { readFileSync } from 'node:fs';
import { join, dirname } from 'node:path';
import { fileURLToPath } from 'node:url';
import { onTheMove } from '../../../src/systems/studioArt/forgeOnTheMove.js';

const root = join(dirname(fileURLToPath(import.meta.url)), '..', '..', '..');
const LOOKS = JSON.parse(readFileSync(process.env.FORGE_LOOKS || join(root, 'src/systems/studioArt/forgeLooks.json'), 'utf8'));
const AGILITY = readFileSync(join(root, 'tools/sprite-forge/agility.py'), 'utf8');
const TORCH = readFileSync(join(root, 'tools/sprite-forge/torch3p.py'), 'utf8');
const BODIES = ['male', 'female'];
/** agility.py's MOVES, in order: [move, frames]. */
const MOVES = [...AGILITY.match(/^MOVES = \{([^}]*)\}/m)[1].matchAll(/'(\w+)': (\d+)/g)].map((m) => [m[1], Number(m[2])]);
const tuple = (name) => [...AGILITY.match(new RegExp(`^${name} = \\(([^)]*)\\)`, 'm'))[1].matchAll(/'(\w+)'/g)].map((m) => m[1]);
const HELD = tuple('HELD');
const BARE = tuple('BARE');
/** What a hand holds: a weapon, a staff, a bow, an instrument, a shield on the arm, the spell's spark. */
const IN_HAND = /^(axe|sword|bow|staff|spark|lute|flute|recorder|tambourine)$|^(sword|axe|bow|staff|crossbow|dagger|mace|flail|warhammer|shield|thunderlock|pistolet|torch)_/;
/** Worn on the body, put away: drawn through every move. */
const PUT_AWAY = /^(sheath_|slung_shield_)|^quiver$/;
/** An empty sheath, while its blade is in the fist. */
const EMPTY = /^scabbard_(?!pistolet)/;
/** Never part of a person's walk on foot: the horse, a placed person's prop; nor in a body's move, the right hip's empty
 *  Pistolet holster, worn only while the Pistolet is in hand, which no body move draws (sheaths.py `anims_of`). */
const NOT_WORN = /^(horse|prop_)|^scabbard_pistolet$/;

test('AG1: each move is drawn on both grown bodies with its frames, the bare body in every one', () => {
  assert.deepEqual(MOVES.map(([m]) => m).sort(), [...HELD, ...BARE].sort(), 'every move is held or bare');
  for (const body of BODIES) {
    const own = LOOKS.bodies[body];
    for (const [move, frames] of MOVES) {
      assert.equal(own.anims[move]?.frames, frames, `${body} ${move}: ${frames} frames`);
      assert.ok(own.layers.body.includes(move), `${body}: the bare body in ${move}`);
    }
  }
});

test('AG2: nothing is held in the climbing; the crouch and the jump hold every weapon a walk holds', () => {
  for (const body of BODIES) {
    for (const [layer, anims] of Object.entries(LOOKS.bodies[body].layers)) {
      if (!IN_HAND.test(layer)) continue;
      for (const move of BARE) assert.ok(!anims.includes(move), `${body} ${layer}: not held in ${move}`);
      if (!anims.includes('walk') || /^(lute|flute|recorder|tambourine|spark|bow)$|^(bow|crossbow|shield|thunderlock|pistolet)_/.test(layer)) continue;
      for (const move of HELD) assert.ok(anims.includes(move), `${body} ${layer}: held in ${move} as in the walk`);
    }
  }
});

test('AG3: what is worn rides every move, and an empty sheath rides the crouch and the jump', () => {
  for (const body of BODIES) {
    for (const [layer, anims] of Object.entries(LOOKS.bodies[body].layers)) {
      if (PUT_AWAY.test(layer)) {
        for (const [move] of MOVES) assert.ok(anims.includes(move), `${body} ${layer}: worn in ${move}`);
      } else if (EMPTY.test(layer)) {
        for (const move of HELD) assert.ok(anims.includes(move), `${body} ${layer}: empty in ${move}`);
      } else if (!IN_HAND.test(layer) && !NOT_WORN.test(layer) && anims.includes('walk') && anims.includes('idle')) {
        for (const [move] of MOVES) assert.ok(anims.includes(move), `${body} ${layer}: worn in ${move}`);
      }
    }
  }
});

test('AG4: no class look\'s own moves name the body\'s own moves but the run, last, which a pursuing foe plays', () => {
  const ours = new Set(MOVES.map(([m]) => m).filter((m) => m !== 'run'));
  for (const [archive, look] of Object.entries(LOOKS.looks ?? {})) {
    for (const rec of look.own ?? []) assert.ok(!ours.has(rec.anim), `${archive}: ${rec.anim} is the player's`);
    for (const rec of look.records ?? []) assert.ok(rec.anim !== 'run' && !ours.has(rec.anim), `${archive}: ${rec.anim} is the player's`);
    const runs = (look.own ?? []).map((rec) => rec.anim === 'run');
    if (runs.includes(true)) assert.deepEqual(runs.slice(-5), [true, true, true, true, true], `${archive}: the run last, five views`);
    assert.equal(runs.filter(Boolean).length % 5, 0, archive);
  }
});

test('AG5: both fists close in the held moves, where a pair\'s second blade and a torch are held; a torch in its own moves alone, its blade\'s sheath beside it at rest', () => {
  assert.match(AGILITY, /^poses\.FISTS\.update\(\{\*\*dict\.fromkeys\(HELD, 'LR'\)/m, 'both fists in the held moves');
  const torch = [...TORCH.match(/^ANIMS = \(([^)]*)\)/m)[1].matchAll(/'(\w+)'/g)].map((m) => m[1]);
  for (const move of HELD) assert.ok(torch.includes(move), `a torch in ${move}`);
  for (const move of BARE) assert.ok(!torch.includes(move), `never on the wall: ${move}`);
  for (const body of BODIES) {
    const drawn = LOOKS.bodies[body].layers;
    for (const move of HELD) assert.ok(drawn.sword_l?.includes(move), `${body}: the second blade in ${move}`);
    // a pair's left weapon is its own: each metal's sword, short sword, dagger and mace, as the right holds it
    for (const layer of Object.keys(drawn).filter((l) => /^(sword|dagger|mace)_[a-z]+(_short)?$/.test(l) && !l.endsWith('_l'))) {
      for (const move of [...HELD, 'twinguard', 'twinmarch', 'twinslash']) assert.ok(drawn[`${layer}_l`]?.includes(move), `${body}: ${layer} in the left fist, ${move}`);
    }
    // and each one's own on the move, as every held layer is (layers.py `weapon_anims`): the cast's
    const moves = [...torch, ...torch.map(onTheMove)].filter((a) => LOOKS.bodies[body].anims[a]);
    assert.deepEqual([...(drawn.torch_l ?? [])].sort(), moves.sort(), `${body}: the torch in its moves`);
    for (const layer of ['sheath_sword', 'sheath_greatsword', 'sheath_dagger_iron']) {
      for (const move of ['idle_bow', 'walk_bow', 'hurt_bow']) assert.ok(drawn[layer]?.includes(move), `${body} ${layer}: beside a torch at rest, ${move}`);
    }
  }
});
