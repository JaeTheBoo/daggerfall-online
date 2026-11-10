# Forge Doll

The paper doll and the pack show the weapons and armour the sprite forge made. Every metal's sword, dagger, mace,
flail, warhammer, battleaxe, staff and bow, and every armour set's helm, cuirass, pauldrons, gauntlets, greaves, boots
and shields, is rendered from the forge's own models into Daggerfall's doll records. Since a weapon's or a piece's pack
icon is its doll record, the pack shows the same picture. Each picture is drawn in its metal's own colours.

## How it works

**Where the pictures go.** Each picture replaces one of Daggerfall's doll records, named as the texture door asks for
it: `<archive>_<record>-0_<Metal>.png` under `public/art/studio/forge/doll/`, the metal's dye in the name (Silver,
Leather and Chain undyed, by the bare name). The studio registers them (`src/systems/studioArt/studioArt.js`), so they
stand over a mod's pictures and the classic ones. The doll draws each at the classic record's place, and a replacement
gets no dye, so every metal has its own picture.

**Weapons** (`tools/sprite-forge/dollweapons.py`, `dollrender.py`). The weapon archives are 234 (a man's) and 233 (a
woman's). A one-handed weapon has a record for each hand, a two-handed one a single record. Each record is fitted from
the player's own picture (`dollReference.mjs`): the weapon's line, its grip where that line passes the doll's fist (the
doll's hands never move), and its far end. The forge's model of the kind (`SHEATH_OF_TEMPLATE`'s: every sword type
draws its metal's sword) is turned, scaled and placed to match. Its face is the one whose outline overlaps the record's
more (`--face`). The left hand's fingers are cut across its grip.

**Armour** (`tools/sprite-forge/dollarmour.py`, `dollarmourrender.py`). Each gender's four body shapes have an archive
of their own (245-248 a woman's, 249-252 a man's). The forge's body is fitted to each doll body's outline by CMA-ES, as
`fit.py` fits a class sprite's frames: its turn, its arms, legs, spine and head, its size and width, where it stands.
Each set is worn by the fitted body and each piece rendered alone, the body held out, then cut at each of its records'
boxes. The cuirass's arm plates go to the pauldrons and its hip plates and mail skirt to the greaves, as Daggerfall
draws them. The under-suit is cut by the joint each face follows. The shields are fitted to their records by outline.

## Rules

- A picture is rendered from the forge's models. Only where Daggerfall's hand and body stand is read from the player's
  data (`01-Overview/Port-Doctrine.md`).
- Every weapon template's records, every armour piece's records in every body and every shield's, in every metal,
  hold a picture at the record's own size: `test/systems/studioArt/forgedoll.test.js`.
- Leather, Chain and Silver share the bare name. Where two of them share a record (the gauntlets' and boots' plate
  records, every helm record), Silver's picture is drawn.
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
- `test/systems/studioArt/forgedoll.test.js` - every record covered, at its size, named as the door asks
