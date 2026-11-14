// The guns' default first-person strips, laid from the forge's layers exactly as the game lays them
// (src/combat/gun/gunForge.js): the plain gun in the bare glove, written where the loaders read a strip when the
// studio's layers are not in. The shot's (record 0: public/art/thunderlock-forge-frames.png, pistol-forge-frames.png) and the
// carry at a run's (record 1: thunderlock-sprint.png, pistol-sprint.png, src/combat/gun/gunSprint.js), and the
// crossbow's carry, one strip a metal (art/crossbow/crossbow-<metal>-sprint.png, src/combat/crossbowSprint.js).
//   node tools/gunStrips.mjs [--held <dir>]   (the studio's held layers by default)
import { readFileSync, writeFileSync } from 'node:fs';
import { join } from 'node:path';
import { fileURLToPath } from 'node:url';
import { readPng, writePng } from './pngIO.mjs';
import { forgeGunStrip, forgeHeldStrip } from '../src/combat/gun/gunForge.js';
import { CROSSBOW_SPRINT, crossbowSprintLayer, crossbowSprintFile } from '../src/combat/crossbowSprint.js';
import { FORGE_THUNDERLOCK_STRIP } from '../src/combat/gun/thunderlockStrip.js';
import { FORGE_PISTOL_STRIP } from '../src/combat/gun/pistolStrip.js';
import { SPRINT_STRIPS } from '../src/combat/gun/gunSprint.js';

const ART = fileURLToPath(new URL('../public/art/', import.meta.url));
const at = process.argv.indexOf('--held');
const HELD = at > 0 ? process.argv[at + 1] : join(ART, 'studio/forge/held');

/** A held layer off the disk, as the studio hands it over (rows top first, RGBA), or null. */
function ask(archive, record, frame, layer) {
  try {
    return readPng(readFileSync(join(HELD, `${archive}_${record}-${frame}_${layer}.png`)));
  } catch {
    return null;
  }
}

for (const [kind, strip, record] of [['thunderlock', FORGE_THUNDERLOCK_STRIP, 0], ['pistolet', FORGE_PISTOL_STRIP, 0],
  ['thunderlock', SPRINT_STRIPS.thunderlock, 1], ['pistolet', SPRINT_STRIPS.pistolet, 1]]) {
  const laid = await forgeGunStrip(kind, strip, { ask, record });
  if (!laid) throw new Error(`${kind} record ${record}: the forge's layers are not all in ${HELD}`);
  writeFileSync(join(ART, strip.file), writePng(laid));
  console.log(`${strip.file}: ${laid.width} x ${laid.height}`);
}
for (let material = 0; material < 6; material++) {
  const { archive, record } = CROSSBOW_SPRINT;
  const laid = await forgeHeldStrip(archive, crossbowSprintLayer(material), CROSSBOW_SPRINT, { ask, record });
  const file = crossbowSprintFile(material).replace(/^art\//, '');
  if (!laid) throw new Error(`${file}: the forge's layers are not all in ${HELD}`);
  writeFileSync(join(ART, file), writePng(laid));
  console.log(`${file}: ${laid.width} x ${laid.height}`);
}
