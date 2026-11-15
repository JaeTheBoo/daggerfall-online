// ROAD-B (b2-hostility-model) - THE EXTERIOR STATIC-DOOR BASH.
//
// R1 flagged this precisely: "what is missing is not the two rolls but
// the INPUT that would reach them... the day that input lands the arms
// drop in beside it." The input is PlayerActivate
// .AttemptExteriorDoorBash (:1056-1079), offered every exterior weapon
// swing by WeaponManager.WeaponEnvDamage (:474-477), and it runs the
// WHOLE of ActivateStaticDoor with isBash true - which is a different
// ladder, not just two extra rolls: the readied Open spell is not
// spent, the interaction mode is not read, Lockpicking is not trained,
// and isBrokenIn starts true.
import { test } from 'node:test';
import assert from 'node:assert/strict';
import { readFileSync } from 'node:fs';
import { join, dirname } from 'node:path';
import { fileURLToPath } from 'node:url';
import { dice100 } from '../../src/combat/formulas.js';
import { buildingLockValue } from '../../src/systems/buildingLocks.js';
import { CRIMES } from '../../src/systems/court.js';
import { WEAPON_REACH } from '../../src/combat/playerWeapon.js';
import { DEFAULT_ACTIVATION_DISTANCE } from '../../src/player/activate.js';
import { hostText } from '../hostText.mjs';   // HOST-SPLIT 2 (AUDIT, the second read): its negatives read the host whole

const root = join(dirname(fileURLToPath(import.meta.url)), '..', '..');
const read = (rel) => hostText(rel);
const WM = read('src/scenes/worldModes.js');
/** ActivateStaticDoor's building block, matched not counted. */
const ARM = WM.slice(WM.indexOf('let isBrokenIn = isBash;'), WM.indexOf('return enterBuildingDoor(hit, entries);'));   // PIN MOVED (INSTANCES' audit): the arm ends at the door's own entry, which asks then enters

// ---------------------------------------------------------------
// The rolls themselves (:570-583, :621-627)
// ---------------------------------------------------------------

test('ROAD-B: the bash chance is 25 - buildingLockValue, and a rich door can never be bashed', () => {
  // GetBuildingLockValue is quality / 2 (PlayerActivate.cs:653-660), so
  // the bash chance is 25 - quality/2: a hovel (quality 0) opens one
  // time in four, and anything of quality 50 or better never opens at
  // all - `Dice100.FailedRoll(0)` is always true.
  assert.equal(buildingLockValue(0), 0);
  assert.equal(25 - buildingLockValue(0), 25);
  assert.equal(25 - buildingLockValue(50), 0);
  // Dice100.SuccessRoll(chance) is Range(0,100) < chance, which is what
  // the port's dice100 answers - so chance 0 never succeeds and the
  // FailedRoll DFU tests is therefore always true.
  assert.equal(dice100(0, 0), false);
  assert.equal(dice100(25, 0.24), true);
  assert.equal(dice100(25, 0.25), false, 'the edge is exclusive');
});

test('ROAD-B: the two crimes are the ATTEMPT and the deed, and they are different rows', () => {
  assert.equal(CRIMES.Attempted_Breaking_And_Entering, 1);
  assert.equal(CRIMES.Breaking_And_Entering, 3);
});

test('ROAD-B: the swing\'s reach is the WEAPON\'s, which is inside the door activation distance', () => {
  // DFU's bash `hit` comes from WeaponManager's own SphereCast at
  // weapon.Reach (:1064), not from the activation ray - so
  // ActivateStaticDoor's "you are too far away" refusal (:500-504) is
  // unreachable on this path, which is why it is not re-tested there.
  assert.ok(WEAPON_REACH < DEFAULT_ACTIVATION_DISTANCE);
});

// ---------------------------------------------------------------
// ActivateStaticDoor's isBash ladder
// ---------------------------------------------------------------

test('ROAD-B: ActivateStaticDoor is one member with two callers, as C# has it', () => {
  assert.match(WM, /async function activateStaticDoor\(hit, entries, isBash = false, \{ homeAsked = false, verb = null, listed = plaqueListing\(\) && worldPlaqueOn\(\), picked = false \} = \{\}\) \{/);   // PIN MOVED (LOCKPICK): and `picked` - the door activated again once the lock's tumblers opened it   // PIN MOVED (AUDIT HOME-VOTE II B4, D1): and whether the plaque listed - and drew - rows, read as the press lands; HOME1 re-aim: the press that comes back from a home's box is the click's own, going on past the box (home1.test.js); HOME2: and the verb the door's plaque lit (home2.test.js)
  assert.match(WM, /return activateStaticDoor\(entries\[key\], entries, false, \{ verb: plaqueActionFor\(key\) \}\);/, 'the click, isBash false');   // HOME2 re-aim: carrying the plaque's lit verb
  assert.match(WM, /activateStaticDoor\(hit, entries, true\)\.catch/, 'the swing, isBash true');
  // :507-509 - the bash sound, before the type routing, every door but
  // a dungeon exit, from the PLAYER (PlayerActivate's own source).
  const sound = WM.indexOf("if (isBash && hit.door.doorType !== DOOR_TYPE.DUNGEON_EXIT) audio.playOneShot(SOUND.PlayerDoorBash, 1);");
  const route = WM.indexOf('if (hit.door.doorType === DOOR_TYPE.DUNGEON_ENTRANCE) return enterDungeonDoor(');   // PIN MOVED (INSTANCES' audit): the door's own entry
  assert.ok(sound > 0 && route > sound, 'the sound precedes the type routing');
});

test('ROAD-B: a bash skips the Open spell, the mode ladder and the Lockpicking tally', () => {
  // :519-520 `!buildingUnlocked && !isBash && HandleOpenEffect...`
  // AUDIT 63 F41: the exterior arm reads Open DIRECTLY now -
  // HandleOpenEffectOnExteriorDoor (PlayerActivate.cs:1036-1043) runs its
  // own FindIncumbentEffect<Open> and never asks about Lock, so an armed
  // Lock must not mask it here (doorSpellFor answers the ACTION door,
  // where :693-696 tests Lock first).
  assert.match(ARM, /if \(!opened && !isBash\) \{\n\s*const spell = exteriorOpenSpellFor\(playerEntity\);/,
    'a swing never spends the readied Open spell');
  // :523-524 `if (!buildingUnlocked && !isBash)` wraps the WHOLE
  // refusal / steal-pick ladder, so a swing trains nothing and never
  // touches the anti-grind record.
  assert.match(ARM, /if \(!opened && !isBash\) \{\n\s*const lockpick = skillValue\(playerEntity, SKILLS\.Lockpicking\);/);
  // PIN MOVED (LOCKPICK, bible/06-Systems/Lockpicking.md): the tally is the lock's window's now (scenes/lockpickHost.js -
  // a snap or an open), and the window is opened only from inside the ladder the bash skips
  // PIN MOVED (AUDIT LOCKPICK A1, bible/01-Overview/audits/Audit-Lockpick.md): the host is `lockHost` - the ladder's own
  // `lockpick` (the skill) shadowed it, and every front-door pick threw
  const pick = ARM.indexOf('if (!picked) return lockHost.frontDoor({');
  const ladder = ARM.indexOf('if (!opened && !isBash) {\n          const lockpick');
  assert.ok(ladder > 0 && pick > ladder, 'the pick is inside the ladder the bash skips');
  assert.equal(ARM.includes('tallySkill(playerEntity, SKILLS.Lockpicking'), false, 'no roll\'s tally is left beside the window\'s');
});

// The two arms are scenes/doorBash.js's, their rolls gsBashLaw.js bashRolled - the page's own,
// and the server's where it holds the law (test/server/doorbash.test.js plays both)
const LAW = read('src/net/gsBashLaw.js');
test('ROAD-B: the failed bash consumes the swing and only 10% of them are noticed', () => {
  const i = ARM.indexOf('if (isBash && !(await doorBash({ lock: lockValue, opened,');
  assert.ok(i > 0);
  // the nested roll: the crime is levied only when someone notices
  const outer = LAW.indexOf('if (!opened && !dice100(BASH_LOCK_BASE - lock, rand())) {');
  const inner = LAW.indexOf('crime: dice100(BASH_NOTICE_CHANCE, rand()) ? CRIMES.Attempted_Breaking_And_Entering');
  assert.ok(outer >= 0 && inner > outer, 'the 10% notice is INSIDE the failed roll');
  assert.match(ARM.slice(i), /noticed: \(c\) => \{ setCrimeCommitted\(playerEntity, c\); host\.spawnCityGuards\?\.\(true\); \}/, 'and the watch is called immediately');
  // :582 - the failure RETURNS; the player does not get in.
  assert.match(ARM.slice(i), /^if \(isBash && !\(await doorBash\([^\n]*\)\)\) return true;/, 'a failed bash does not enter the building');
  // ...and the arm is ahead of the greeting, where C# has it.
  assert.ok(i < ARM.indexOf('// BG1: the greeting (:585-628)'));
});

test('ROAD-B: the second arm is rolled with the first, and a shop whose quality box defers skips it', () => {
  // DFU makes it inside the greeting block AFTER the deferring box's return, so a bash that raised the box never
  // rolls it: the box is a shop's quality in a popup (a broken-in house greets nothing, buildingGreeting.js)
  assert.match(LAW, /if \(deferred\) return \{ open: true, crime: 0 \};\n\s*return \{ open: true, crime: dice100\(BASH_NOTICE_CHANCE, rand\(\)\) \? CRIMES\.Breaking_And_Entering : 0 \};/);
  assert.match(read('src/scenes/doorBash.js'), /const deferred = shop && shopQualityPresentation\(\) === 'popup';/);
  assert.equal(ARM.includes('dice100(10, Math.random())'), false, 'no roll of its own is left in the host');
});

// ---------------------------------------------------------------
// THE INPUT
// ---------------------------------------------------------------

test('ROAD-B: attemptExteriorDoorBash is a DOOR-only ray at weapon reach, exterior only', () => {
  const fn = WM.slice(WM.indexOf('function attemptExteriorDoorBash(eye, dir) {'),
    WM.indexOf('/** IS1: TransitionInterior\'s shared core'));
  assert.match(fn, /if \(mode !== 'exterior'\) return false;/);
  assert.match(fn, /distance: WEAPON_REACH/, 'the SWING\'s reach, not the click\'s');
  assert.ok(!fn.includes('npcTargets'), 'street NPCs are in the activation ray, not the weapon\'s');
  assert.ok(!fn.includes('boardTargets'), 'and so are the bulletin boards');
  // AttemptExteriorDoorBash returns `door.doorType != DungeonExit`
  assert.match(fn, /return hit\.door\.doorType !== DOOR_TYPE\.DUNGEON_EXIT;/);
  assert.match(WM, /^ {4}attemptExteriorDoorBash,/m, 'and the host can reach it');
});

test('ROAD-B: both exterior hosts offer a missed swing to the doors before ringing the miss', () => {
  for (const [host, ray] of [['src/scenes/world.js', 'cam.pos, lookFwd'], ['src/scenes/exterior.js', 'eye, fwd']]) {
    const s = read(host);
    // AUDIT 29g: a swing STOPPED on a spared body ({spared: true}) met someone - it whooshes and no door is offered it
    assert.ok(s.includes(`else if (r?.spared || !modes?.attemptExteriorDoorBash?.(${ray})) audio.playOneShot(swingSoundFor(weaponRig.playerWeapon.weapon), 1.1);`),
      `${host}: the door arm runs on the no-enemy swing, and a consumed swing rings nothing`);
    // ...and the old unconditional miss sound is gone
    assert.ok(!s.includes('else audio.playOneShot(swingSoundFor(weaponRig.playerWeapon.weapon), 1.1);'),
      `${host}: the miss sound is no longer unconditional`);
  }
});
