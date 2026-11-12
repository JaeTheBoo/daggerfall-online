# Forge overhaul: handoff

This is a working note for the next session. Delete it, and `handoff/`, before anything merges to main
(HISTORY-OUT).

## Where it is going

Release PR #1614 (branch `ccr-6ba9dd61-62ihj7`) ships when:
1. every stream below is finished and merged;
2. one bulk re-render of every forge strip has run on 16 cloud sessions;
3. the checks are clean.

## The strips in the tree

- The tree holds the full render from `ccr-aff93cb4-gw1nto`: guns, children, the one-handed moves and every armour set.
  It was drawn on the forge before this overhaul's colours, hair and carry. Where the overhaul drew a strip again, the
  overhaul's strip stands.
- Every key is stale against the merged code, so the bulk render draws every strip again.
- A key changes with what its process builds: Blender names a second set's object `armour_helm.001`, and the key hashes
  the name. So `fanout.py plan` over a whole set reports strips drawn one armour set at a time as stale. Plan and draw a
  set the same way, or hash names without the suffix first.

## The owner's decisions

1. **Perfect, no exceptions.** Every open item gets fixed, none is left as a known issue.
2. **Shading accurate to Daggerfall.**
3. **Hair:** added, hidden under helms and hoods, and chosen by face.
4. **Bow at rest:** held in the left hand while walking and standing.
5. **Carry angle:** fitted to Daggerfall per view.
   - Daggerfall's carriers hold the blade rising forward.
   - A second carry for the axe classes plus 6% shoulder reach is approved, and so is a third carry for the guard (399), drawn only for 399's own layers.
6. **Melee attacks, third person only:** three per melee kind (Daggerfall's plus two new), never the same twice in a row, with every machine agreeing. Ranged weapons and spells are excluded.
7. **Animations right on both bodies.**
8. **Guns:** kept. The handheld guns (Thunderlock, Pistolet, pellets) stay, drawn by the forge in third and first
   person, holstered and held. `wip/remove-guns` is not merged. Ship cannons stay.
9. **Bulk render:** 16 cloud sessions.
10. **Earlier decisions, already in:**
    - The forge's art is on by default, with a "DFO Online art" switch in the profile card and in Settings, Textures & looks.
    - The player and other players are dressed in their worn gear.
    - The chain set's padding is grey.

## Branches (pushed under `wip/`, except the release branch)

| Branch | Head | State |
| --- | --- | --- |
| `release-fixes` → `ccr-6ba9dd61-62ihj7` | e6e21487d9 | PR #1614 plus the forge-art switch and players dressed. Tests passed (426 forge and player tests, lint, types, gates). |
| `wip/forge-integrate` | this commit | release-fixes + colour + weapons r1 + hair r1 + looks r1, plus the colour refit, bulk.py, clipcheck.py and the raw renders. |
| `wip/forge-weapons` | a041c2cda8 | r2 done; r3 (second and guard carries, residual clips) in progress. WIP commit. |
| `wip/forge-hair` | 3ccbb1a8d6 | r2 in progress (cloak surface, all pauldrons, Khajiit cap, measured face table). WIP commit. |
| `wip/forge-looks` | 3c3fc23653 | r2 in progress (pauldron classes for cloaks, hurt/death robes, 399 arms, pouches, bracelet, cowl, cloak billow). WIP commit. |
| `wip/forge-fit` | 3916a950b6 | Armour over clothes, beast bodies, body through garments, clipcheck as a gate. Committed, but its report was not written: re-measure. |
| `wip/forge-anim` | b27d9604ce | New attacks (forgeAttacks.js, attacks.py) and the animation audit (animcheck.py). WIP commit. |
| `wip/remove-guns` | c09f2e99f3 | Dropped: the owner keeps the guns (decision 8). Do not merge. |
| `dress-player`, `forge-colour` | merged | Already in the branches above. |

## What each stream still owes

Each stream must measure its fixes with `tools/sprite-forge/clipcheck.py` (and weapons with `ballcheck.py`) on fresh test renders, and reach 0.

- **Weapons:**
  - the `walk_axe`/`idle_axe` twins plus 6% shoulder reach;
  - the guard carry twins for 399's own layers;
  - every fist within 2 px of Daggerfall's on 399/481/482/487/488;
  - residual clips to 0 (sword attack against a leg, warhammer past the head in view 3, crossbow and short bow walk, long bow parry, the string on the chest, the woman's staff at her head in spell);
  - worn weapons (sheath/scabbard/quiver) measured with a memory-light check.
  - Its carry marks lived in the old container's scratchpad and are lost. Re-mark them with `carryfit.py` from Daggerfall's frames.
- **Hair:**
  - hair over a cloak hung on the cloak's own surface;
  - clear of every set's pauldrons with no cape fan;
  - a Khajiit cap fitted to the cat skull;
  - the face-to-hair table measured from FACE*.CIF (`haircolours.mjs` style);
  - every animation checked, the bow-at-rest twins included.
- **Looks:**
  - cloaks hung over each pauldron class (clipcheck "hang" family: up to 166 texels);
  - cuirasses through the robe/loincloth/eodoric plated hangs;
  - robes and gowns in the hurt pose and the kneeling death frame;
  - 485's loincloth in hurt;
  - smooth plate arms for 399;
  - tan pouches (tell the colour owner if a grade must change);
  - 485's bracelet, 486's cowl, and the cloak's billow in the woman's walk back view.
- **Fit:**
  - clothes under armour on every part (a composer rule and clipcheck's mirror);
  - beast bodies under armour and clothes;
  - the body through garments (re-render to separate stale strips from real faults);
  - clipcheck as a CI gate with a down-only baseline.
- **Anim:**
  - finish two new attacks per kind (sword family, axe family, staff) on both bodies;
  - the game picking them in third person (foes, own sprite, peers), never repeating, every machine agreeing;
  - the animation audit fixes;
  - bulk-render additions (new animations need a classic run of every layer first).
- **Guns:**
  - finish the removal, the save migration (game and server-account), peers, loot/vendors/quests/elite gates;
  - l10n, the bible, baselines, mutants;
  - the ketch_lines test it was on.

## Merge order and known conflicts

1. Merge each stream into `forge-integrate`, in this order: weapons, hair, looks, fit, anim.
2. Expect conflicts in:
   - tools/sprite-forge/layers.py, poses.py, drape.py and clothes.py;
   - src/systems/studioArt/forgeLayers.js, forgeDressed.js and forgeWardrobe.js;
   - bible/07-Rendering/Sprite-Forge.md;
   - tools/sprite-forge/clipcheck.py (weapons added a fist exclusion);
   - tools/mutants/forge_art.json.
3. Keep both sides' intent. Keep `dressedLook`'s and `wornLook`'s doc blocks within 8 lines (PLAIN-TEXT).

## After the merge, before the render

1. Get the game data with `sh tools/fetch-data.sh`, then `export ARENA2_PATH=...`. Write the references outside the repo:
   `for a in 399 481 482 485 486 487 488; do node tools/sprite-forge/reference.mjs $a /tmp/ref-$a.json; done`
2. **Final colour refit**, in this order. The order matters: tints change the raw skin.
   1. `colour.py --spec specs/488.json --ref /tmp/ref-488.json`, then the same for 487.
   2. `layers.py --body <b> --raw --out /tmp/raw --layers body --anims walk,idle,hurt,attack_sword,bow`
   3. `skingrade.py --body male --raw /tmp/raw --ref /tmp/ref-482.json` (female with 481)
   4. `node tools/sprite-forge/raceskins.mjs`
   - Re-measure the plate, mail and bow-metal render sides if materials changed: raw-render the steel and chain sets and two steel bows with `--raw`, read each material from the depth strip's blue channel (`_materials.json`), and take the quantiles at (1, 10, 25, 50, 75, 90, 99).
3. **Preview for the owner:** class looks beside Daggerfall (`dfcompare`), a mannequin outfit sheet, hair, bow at rest, the new attacks, and the clipcheck/ballcheck summaries. Get the owner's approval.
4. **Bulk render:**
   - `python3 -I handoff/make_want.py . want.json`, adding each stream's new animations and layers.
   - `python3 -I tools/sprite-forge/bulk.py plan --want want.json --slices 16 --out tools/sprite-forge/render-plan.json`
   - Commit the plan on a `forge-render-base` branch and push it.
   - Start 16 cloud sessions (create_session), each with `handoff/worker-prompt.md` with SLICE_K set. Each draws its slice a run at a time and pushes `forge-render-slice-K`.
   - The environment's setup script installs bpy 5.2.3, scipy and cma.
5. **Merge the slices:** `bulk.py merge --plan ... --slice-dirs <16 checkouts>`. Then run:
   - `forgepoints.py --body <b>`;
   - `node tools/forgeCanvas.mjs`;
   - `ballcheck.py`;
   - `clipcheck.py` (0);
   - the forge_fitted gate, `npm run lint/types/gates`, and the forge and studioArt tests.
6. **Ship:**
   - Remove HANDOFF.md and handoff/.
   - Push to `ccr-6ba9dd61-62ihj7`.
   - Update #1614's patch notes in STE (`ste-notes` skill, `node scripts/steNotes.mjs`), starting with `handoff/pr1614-notes-addition.md` (the art switch and dressed players, already on the PR's head but not yet in its description).
   - Watch CI, then refresh the preview deploy.
