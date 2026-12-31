# Combat

How a blow, an arrow or a shot is swung, drawn and resolved, for the player and for foes. The core is DFU's
FormulaHelper and weapon state machine, ported; around it sit the port's own swing law, the classic first-person
weapon sprites, the Morrowind arms when Morrowind's data is attached, and the combat mods. The player meets it in
every fight.

## How it works

- **Formulas** (`src/combat/formulas.js`): DFU's `FormulaHelper` with injectable rolls: to-hit (`skillsToHit`,
  `calculateSuccessfulHit`), damage (`calculateAttackDamage`, `handToHandAttackDamage`), backstab
  (`backstabDamage`), material and body-part rules (`WEAPON_MATERIAL_MODIFIER`, `calculateStruckBodyPart`),
  equipment wear (`damageEquipment`) and knockback (`weaponKnockbackSpeed`, `weaponKnockbackApplies`). A mod
  replaces a formula through `registerFormulaOverride`, as DFU's mods do.
- **The swing machine** (`src/characters/weaponStates.js`): DFU's weapon states for the player and foes: strike
  frames, the hit frame, the bow's draw, hold and loose, equip delays.
- **The player's swing law** (`swingFrameSeconds`): a frame's time is DFU's frame at Speed 50
  (`SWING_BASE_FRAME`) times `swingTempo(Speed)` (1.4 at 0, 1 at 50, 0.6 at 100; past 100 Speed quickens through
  the pace, `04-Characters/Attributes.md`) times `swingHeft` (the weapon's base weight as the arm feels it,
  `(150 - Strength)%` of it with Strength read up to 150, 4.5% a kilogram past 2.5 kg, at most 35%) times
  `swingHandling` (per weapon type; every short blade handles as a dagger; two-handers 6% more). A frame is held to
  `SWING_FRAME_MIN`..`SWING_FRAME_MAX` (0.05 to 0.4 s), and to `PVP_SWING_FRAME_MIN` (0.09 s) at the least in a fight
  between players. `src/combat/swingLaw.js` reads the weapon in hand for it. Each other source of attack speed joins as
  a pace modifier (`registerSwingPaceMod`), Flurry's among them (`06-Systems/Damage-Affixes.md`). Foes, peers' walkers
  and viewers keep DFU's line.
- **The player's swing clock** (`src/combat/swingClock.js`): a melee swing takes the time its law gives, at any frame
  rate. A swing step keeps the time a frame leaves over, and a swing begun on the next frame starts with what the last
  one left. A departure from `FPSWeapon.AnimateWeapon`, which drops it and so rounds each step up to whole frames.
  Foes and bows keep DFU's clock. The game server's swing bank refills at the same fastest swing (`SWING_FLOOR_S`).
- **Mods on the swing.** Roleplay & Realism's weapon speed and Items' weapon balance set the Speed the swing is read
  at; Items' weight law replaces the port's heft.
- **First person.** The classic hand is DFU's method with the true art: WEAPON*.CIF frames, the metal's dye and
  FPSWeapon's screen alignment (`src/combat/fpsWeapon.js`), driven by the weapon rig (`src/combat/weapon/weaponRig.js`).
  With Morrowind's data the Morrowind arms stand instead (`src/combat/fpArm.js`); the arm fits each blow's wind-up and
  release to the machine's hit (`swingSchedule`), so a fast swing draws every blow.
- **Player melee** (`src/combat/playerWeapon.js`): drag-to-swing, the direction buttons, the hit's reach and
  resolution. Arrows fly as missiles (`src/combat/arrowFlight.js`). A body the relay runs (a boss, a crystal, a
  tuning-fork, a boss's host, an arena rival) is reached at its surface (`bossReach`). It is in view when that surface
  point is on the screen, or the point on its axis that the look aims at (`bodySight`, `src/world/gate/gateBoss.js`).
  So a short body stays hittable up close, and from inside it.
- **The backstab** (`src/combat/backstabLaw.js`): a player's blow that lands on a foe facing away always adds damage
  from Backstabbing: a flat amount, or a share of the blow's own roll where that is more. The skill is read as the
  sheet shows it, trained points and gear, with no ceiling (`backstabSkillOf`, `src/scenes/hostCombat.js`).
  - The flat amount: each point to 100 adds 0.8, each from 100 to 200 adds 0.4 and each past 200 adds 0.2. So 100
    adds 80, 200 adds 120 and 300 adds 140.
  - The share: 1.5 times the roll at 100 and past it, and a hundredth of that for each point below 100. It passes the
    flat amount on a roll over 53 at any skill to 100, over 80 at 200 and over 93 at 300.

  The bonus is a whole number and joins the roll before the critical strike, so a critical strike multiplies it too.
  It adds nothing to the chance to hit, and a miss or a blow that rolled nothing takes none. The stats card shows what
  it adds to an average blow, and the balance log names it as the `backstab` step.
- **Short-blade follow-ups** (`src/combat/shortBladeFollowUps.js`): online, a short blade's blow that lands on a foe
  lands again for a share of its damage, so a small blade deals its damage in more, smaller hits. A Dagger adds two
  hits of 15%, a Tanto and a Shortsword one of 30%, a Wakizashi one of 25%. A hit under one point is left out. The
  hits land at once with no roll of their own, each with its own number tagged Quick Cut, and the balance log counts
  them as a `power`. The page's strike, a game server's seat blow and a relay body's blow all land them through
  `lootFollowUps` (`src/systems/loot/lootPowers.js`). Never offline, at a player or at a warded foe.
- **Bows** (`src/combat/bowBloom.js`): a quick shot blooms its aim and loses damage. A bow's own shot within its
  bow's window of the last loses 20%, and 20% more for each quick shot in a row, up to 80% (BOW-FAST). The Short
  Bow's window is 0.75 s, the Long Bow's 1.25 s, and the Long Bow's draw multiplies each shot by 1.5 (BOW-KINDS).
  Techniques and guns leave the stacks alone. Flurry shortens the window, closes the aim sooner and
  speeds the arrow (`registerBowQuickness`). A bow can loose again inside its window, so the
  game shows the pace: a ring at the crosshair fills until the next shot lands whole, with a red pip for each stack
  it would carry (`src/ui/bowPaceMark.js`). The Stats page names the window as Full damage and the Long Bow's Draw.
  Online the game server counts the stacks on its own clock, with the seat's slack (`11-Multiplayer/Server-Combat.md`).
- **Foes** use the same formulas and machine through the enemy port (`Characters-Arc.md`), with their equipment and
  per-part armour from `src/combat/enemyEquipment.js`.
- **Voices** (`src/combat/combatVoices.js`) and blood (`Blood-Arc.md`) answer hits.

## Rules

- The classic first-person weapon is the Daggerfall method, 1:1 with the true art (Mac).
- The player's swing is the port's own law, not DFU's hyperbola: do whatever is most detailed, departures allowed
  where better (Mac). Short blades swing faster (the owner).
- A short blade's blow lands again in smaller follow-up hits, more of them the smaller the blade (the owner).
- A bow's quick shot loses damage, and the game shows the pace at the crosshair and on the Stats page (the owner).
- A blow is never quicker than 0.25 s, or 0.45 s in a fight between players, or slower than 2 s. A frame is never zero.
- A melee strike takes the same time whichever way it goes, with a weapon, bare hands or a werewolf's claws (the owner).
- The Morrowind arm's blows scale with attack speed (Mac).
- A backstab always lands its whole bonus, never by chance. The bonus is the bigger of the skill's flat damage and 1.5
  times the blow's roll, so the skill keeps its worth on the heaviest weapons (the owner).
- Only the Critical Strike skill and other critical sources multiply a blow, the backstab's bonus with it. The backstab
  never changes the chance to hit (the owner).

## Daggerfall Unity

The formulas, machine and first-person sprite follow `FormulaHelper.cs`, `WeaponManager.cs` and `FPSWeapon.cs`.
Departures: the swing law (DFU's `GetMeleeWeaponAnimTime`, `3 * (115 - Speed) / 980` a frame, runs four times as fast
at Speed 100 as at 50); the bare hand's and the claws' strike to the left (`FPSWeapon.cs` plays it over eight frames,
the port over five as every other strike); the backstab (DFU's `CalculateBackstabChance` and `CalculateBackstabDamage`
make the skill a chance of triple damage and add it to the chance to hit); the Morrowind arms; the techniques and
martial paths; a bow's quick shot and its pace mark; a player's Dodging, its own roll after the clamp
(`Balance-Arc.md`); online combat; the sight of a body the relay runs (DFU's `IsPositionInCameraView` tests a body's
centre, which stands far over the eye on a tall boss and off the screen beside a short one).

## Pages

- `Two-Hands.md` - dual wielding and the off hand, spell hand
- `Armour-Spell-Cost.md` - what plate and chain add to a spell's magicka, and the Unburdened affix
- `Weapon-Techniques.md`, `Martial-Specialisations.md` - weapon techniques and martial paths
- `Balance-Arc.md`, `Harder-Enemies.md`, `Power-Ceiling.md`, `Boss-Traits.md` - balance, how enemies grow with a
  character, the power ceiling, boss traits
- `06-Systems/Damage-Affixes.md` - the affixes that make a hit harder or faster, and the wounds they leave
- `Weapon-Glow.md`, `Blood-Arc.md` - enchanted weapon glow, blood
- `Weapon-Widget.md`, `Shield-Widget.md`, `Diverse-Weapons.md`, `Physical-Combat-Overhaul.md`,
  `Readied-Spellcasting-Hands.md` - the combat mods
- `Dwarven-Thunderlock.md`, `Dwarven-Pistolet.md`, `Gun-Lab.md`, `Pistol-Lab.md` - guns
- `Arrow-Supply.md`, `Hand-Wraps.md` - arrows, hand wraps

## Code and tests

- `src/combat/formulas.js` - FormulaHelper
- `src/combat/backstabLaw.js` - the backstab's bonus; `test/combat/backstabLaw.test.js`,
  `test/characters/backstab.test.js`
- `src/combat/shortBladeFollowUps.js` - a short blade's follow-up hits; `test/combat/short_blade_follow_ups.test.js`,
  `test/server/gameserver_seatpowers.test.js`
- `src/combat/bowBloom.js`, `src/ui/bowPaceMark.js` - a quick shot's bloom and stacks, and the pace mark;
  `test/combat/bow_pace.test.js`, `test/ui/bow_pace_mark.test.js`, `test/combat/combatStats.test.js`,
  `tools/mutants/bow_pace.json`
- `src/characters/weaponStates.js` - the swing machine and the swing law
- `src/combat/swingLaw.js` - the weapon the swing reads
- `src/combat/playerWeapon.js`, `src/combat/fpsWeapon.js`, `src/combat/weapon/weaponRig.js` - the player's weapon
- `src/combat/criticalMight.js` - what gear adds to a critical hit
- `test/systems/swinglaw.test.js`, `test/systems/audit0929_swing.test.js` - the swing law, one clip a blow
