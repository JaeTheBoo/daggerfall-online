# Dwemer Ruin - a dungeon pack, and the models it stands on

Thirty-three dungeon cells and three entrances in the style of a Dwemer ruin, made for Daggerfall Online with
Daggerfall Dungeon Maker and written by its File > Export to Daggerfall Online. The cells and entrances are the game's
own. The models they place come from other people, and this note says who and under what terms. How the game lays a
pack is in `bible/03-World/Dungeon-Packs.md`.

## What is here

- `DungeonPack/pack.json` - the pack's cells, entrances, models and pictures by name, and what each object has that
  Daggerfall's have not.
- `DungeonPack/blocks.json.gz` - the cells and entrances as world-data blocks. Daggerfall's own models and pictures are
  named by number only, also where a model of the mod wears one of its textures: none of its files is here.
- `DungeonPack/models/`, `DungeonPack/pictures/` - the 198 models below and the pictures they wear.
- `DungeonPack/README.txt` - the exporter's list: every cell by its file name, and every model with its maker.
- `dwemer-ruin.files.json` - the pictures that are their makers' own work, with each file's sha256.
- `licenses/` - LibreQuake's licence and credits, which its terms ask to travel with its models.

To change a pack, change the project in the editor and export it again. Do not edit these files by hand.

## Dungeons of Daggerfall - 50 models

- **Dungeons of Daggerfall** 1.0 for Daggerfall Unity, by **Kamer and Diema** (contact in its manifest: DFU Discord):
  50 models, 864007 to 864095. They are the walls, floors and stairs of the ruins.
- Six of their textures are Daggerfall's own: TEXTURE.050 record 6, TEXTURE.085 record 5, TEXTURE.321 record 2,
  TEXTURE.372 record 2 and two of its plain colours. The pack holds none of them: the game reads them from the player's
  data.
- Four are Daggerfall's under the authors' paint: `0.png` (TEXTURE.004 record 1), `2.png` (TEXTURE.347 record 2),
  `3.png` (TEXTURE.041 record 3) and `7.png` (TEXTURE.041 record 0). They ship as Port-Doctrine's fifth exception, which
  covers those four files only.

**Permission: [Mac: record the permission of Kamer and Diema, or the link to it, here - the pack's maker confirmed on
2027-01-01 that both gave it ("I have been given permission from both"); the earlier mod records carry the authors' own
words or a link in this line.]**

## Made for the pack - 4 models

- The turning rings over the research facility's entrance: three rings, the inner one with its pillar and blue crystal,
  and a small crystal that goes round it. Their shapes and the crystals' pictures are the game's own. The rings wear the
  brass of **Dungeons of Daggerfall**, so they stand under the permission above.

## The other 144 models, under open licences

Creative Commons Attribution 4.0 (https://creativecommons.org/licenses/by/4.0/), changed as said:

- **Oxygen3D, PS STYLE MODULAR DUNGEON ASSET PACK**, 50 models:
  https://sketchfab.com/3d-models/ps-style-modular-dungeon-asset-pack-8e992a1aad4348efb287a186fdec59a8. Split into
  separate models, scaled up by a quarter, its texture made smaller, back faces added to thin sheets.
- **Goblinatron**, PSX Dungeon, 8 models: https://goblinatron.itch.io/psx-dungeon. Scaled to Daggerfall's doorways,
  textures joined to the models again and brightened.
- **Drops**, Rocks - PSX Low Poly: https://sketchfab.com/3d-models/rocks-psx-low-poly-4a9020e1803444c7aa79a6272a7d09b9.
  None of its models, but its grey stone picture, which the rocks by Yughues below wear. Its edges are blended to repeat.

BSD 3-Clause, Copyright 2019-2023 Contributors to the LibreQuake project (`licenses/LibreQuake-LICENSE.txt`):

- **LibreQuake**, 2 models, the backpack and the knight: https://github.com/lavenderdotpet/LibreQuake. One still pose of
  each, scaled to metres.

CC0, public domain (https://creativecommons.org/publicdomain/zero/1.0/):

- **Kenney**, Retro Medieval Kit, 16 models: https://kenney.nl/assets/retro-medieval-kit
- **valsekamerplant**, PSX style going medieval, 34 models: https://valsekamerplant.itch.io/psx-style-going-medieval
- **Daniel Andersson**, Medieval House Pack, 2 models: https://opengameart.org/content/medieval-house-pack
- **Paul Wortmann**, 3D dungeon modular wall set 1, 1 model:
  https://opengameart.org/content/3d-dungeon-modular-wall-set-1
- **Nobiax / Yughues**, Free LowPoly Rocks set 01 and set 02, 30 models:
  https://opengameart.org/content/free-lowpoly-rocks-set01 and https://opengameart.org/content/free-lowpoly-rocks-set02.
  Made smaller, given new texture coordinates and the stone picture by Drops.
- **_Creature_**, PSX style medieval house, 1 model: https://opengameart.org/content/psx-style-medieval-house
