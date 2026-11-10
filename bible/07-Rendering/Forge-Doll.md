# Forge Doll

The paper doll and the pack show the weapons and armour the sprite forge made. Every metal's sword, dagger, mace,
flail, warhammer, battleaxe, staff and bow, and every armour set's helm, cuirass, pauldrons, gauntlets, greaves, boots
and shields, is rendered from the forge's own models into Daggerfall's doll records. Since a weapon's or a piece's pack
icon is its doll record, the pack shows the same picture. A weapon is drawn in its metal's own colours, an armour
piece in the shading and the dye of Daggerfall's own doll.

## How it works

**Where the pictures go.** Each picture replaces one of Daggerfall's doll records, named as the texture door asks for
it: `<archive>_<record>-0_<Metal>.png` under `public/art/studio/forge/doll/`, the metal's dye in the name (Silver's,
Unchanged, by the bare name). Leather, chain and silver armour share Silver's dye, so a leather or chain piece's picture
carries its set's name (`_Leather`, `_Chain`), and the doll and the pack ask a piece of that set by it where the studio
holds one (`src/systems/studioArt/forgeDollAsk.js`); anywhere else they ask by the dye, so a mod's picture still
answers. The studio registers them (`studioArt.js`), over a mod's pictures and the classic ones. The doll draws each at
the classic record's place.

**Weapons** (`tools/sprite-forge/dollweapons.py`, `dollrender.py`). The weapon archives are 234 (a man's) and 233 (a
woman's). A one-handed weapon has a record for each hand, a two-handed one a single record. Each record is fitted from
the player's own picture (`dollReference.mjs`): the weapon's line, its grip where that line passes the doll's fist (the
doll's hands never move), and its far end. The forge's model of the kind (`SHEATH_OF_TEMPLATE`'s: every sword type
draws its metal's sword) is turned, scaled and placed to match, and drawn in its metal's own colours on the forge's own
stage and lights, as its held weapons are. Its face is the one whose outline overlaps the record's more (`--face`). The
left hand's fingers are cut across its grip.

**Armour: the fit** (`tools/sprite-forge/dollarmour.py`, `dollarmourrender.py`). Each gender's four body shapes have an
archive of their own (245-248 a woman's, 249-252 a man's). The forge's body is fitted to each doll body's outline by
CMA-ES, as `fit.py` fits a class sprite's frames: its turn, its arms, legs, spine and head, its size and width, where it
stands. Each set is worn by the fitted body and each piece rendered alone, the body held out. A smooth warp then carries
the forge body's outline onto the doll's (`warp_field`: demons on their signed distances), and every piece moves with
it, so a shoulder or a splayed foot lands where the doll's is. The doll's hair is left out of that outline.

**Armour: the light.** Each piece is rendered grey on the forge's own lights, its fine detail averaged into its texels.
Every texel's material is read by a second render (`_ids`): plate, mail, leather or other. Plate and mail are graded
share for share onto the shading of Daggerfall's own records of the set's pieces, by each face's tone, one grade for
the whole set. They are then laid grey on the metal band's steps (layers.py `dyeable`). As the studio decodes an armour
picture, it dyes that grey as ChangeDye dyes the classic band: step `k` takes the dye table's place `15 - k`
(`dyeForgeDoll`). A set the forge draws in its own colours (elven gold, dwarven bronze, daedric black) lays the same
light across its own ramp, never grey, so no dye touches it.

**Armour: the cut.** A sliver of one material a texel wide inside another is drawn as the one round it, and a lit line
a texel thin takes its neighbour's colour (`unglint`), so no rim reads as stitching. Each piece is cut at each of its
records' boxes. Where Daggerfall's record covers the doll's body and the forge's misses it by a few texels, the nearest
texel carries over it (`cover`). A helm's records each have a mask (`_Mask`) over the doll's hair: the head's texels past
the forge's bare head, and those in the same palette ramp joined to them (`doll_hair`). The cuirass's arm plates go to
the pauldrons and its hip plates and mail skirt to the greaves, as Daggerfall draws them. The shields are fitted to
their records by outline and graded the same way.

## Rules

- A picture is rendered from the forge's models. Only where Daggerfall's hand, body and head stand, and how its records
  are shaded, are read from the player's data (`01-Overview/Port-Doctrine.md`).
- Every weapon template's records, every armour piece's records in every body and every shield's, in every metal,
  hold a picture at the record's own size, and every helm record its mask: `test/systems/studioArt/forgedoll.test.js`.
- An armour picture's grey is the dye's. A weapon's picture is its metal's own colours and takes no dye.
- Elves wear the human body, fitted to the elves' doll. Khajiit and Argonians wear it too, fitted to their doll's
  outline, since the forge builds no armour on a beast body yet.

## Running it

```
ARENA2_PATH=... node tools/sprite-forge/dollReference.mjs /tmp/doll-ref.json
python -I tools/sprite-forge/dollweapons.py --ref /tmp/doll-ref.json --fit
python -I tools/sprite-forge/dollweapons.py --ref /tmp/doll-ref.json --face
python -I tools/sprite-forge/dollweapons.py --out public/art/studio/forge/doll
python -I tools/sprite-forge/dollarmour.py --ref /tmp/doll-ref.json --fit
python -I tools/sprite-forge/dollarmour.py --ref /tmp/doll-ref.json --out public/art/studio/forge/doll
```

## Code and tests

- `tools/sprite-forge/dollReference.mjs` - the doll's records and bodies, read from ARENA2, outside the repo
- `tools/sprite-forge/dollweapons.py`, `dollrender.py` - the weapons' fit and render; `specs/doll-weapons.json`
- `tools/sprite-forge/dollarmour.py`, `dollarmourrender.py` - the bodies' fit and the armour's render;
  `specs/doll-bodies.json`
- `public/art/studio/forge/doll/` - the pictures
- `src/systems/studioArt/forgeDollAsk.js` - the set's name a leather or chain piece is asked by
- `test/systems/studioArt/forgedoll.test.js` - every record covered, at its size, named as the door asks
- `test/systems/studioArt/forgedollask.test.js` - the set's ask, the doll folder's names, the dye at decode
