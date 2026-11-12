# Recorded sounds (public domain)

The game's footsteps, indoor steps and rain, wind and oar stroke, cut from recordings their makers put in the
public domain. Each pack below is marked **CC0** (or the Public Domain Mark) on its own page, so the game needs no
permission to carry it and owes no credit. This file records where each recording came from.

`tools/ownSounds/build.py` fetches every pack from its page, cuts each clip the game asks for by name, at its rate and
length, and writes `clips/` and `clips.json` (each clip's file, rate, length and packs). The owner chose every clip by
ear, over five rounds. The game sets each clip's level as it decodes it (`src/audio/recordedClips.js`).

| Pack | Page | Licence (as the page states it) | Used for |
|---|---|---|---|
| 100 CC0 SFX #2 | https://opengameart.org/content/100-cc0-sfx-2 | CC0 | footsteps, indoor steps and rain |
| 12 wet towel hitting/falling/punching floor sounds | https://opengameart.org/content/12-wet-towel-hittingfallingpunching-floor-sounds | CC0 | footsteps |
| 20 Rustles of dry leaves | https://opengameart.org/content/20-rustles-dry-leaves | CC0 | wind |
| 25 CC0 mud sfx | https://opengameart.org/content/25-cc0-mud-sfx | CC0 | footsteps |
| 40 CC0 water / splash / slime SFX | https://opengameart.org/content/40-cc0-water-splash-slime-sfx | CC0 | footsteps, indoor steps and rain |
| 42 Snow and Gravel Footsteps | https://opengameart.org/content/42-snow-and-gravel-footsteps | CC0 | footsteps |
| 50 RPG sound effects (Kenney) | https://opengameart.org/content/50-rpg-sound-effects | CC0 | footsteps, indoor steps and rain |
| 75 CC0 breaking / falling / hit sfx | https://opengameart.org/content/75-cc0-breaking-falling-hit-sfx | CC0 | footsteps |
| 80 CC0 RPG SFX | https://opengameart.org/content/80-cc0-rpg-sfx | CC0 | footsteps |
| AMB Rain Loop 2 | https://opengameart.org/content/amb-rain-loop-2 | CC0 | indoor steps and rain |
| Different steps on wood, stone, leaves, gravel and mud | https://opengameart.org/content/different-steps-on-wood-stone-leaves-gravel-and-mud | CC0 | footsteps, indoor steps and rain |
| Fantasy Weapons and Apparel SFX Library | https://opengameart.org/content/fantasy-weapons-and-apparel-sfx-library | CC0 | footsteps |
| Fantozzi's Footsteps (Grass/Sand & Stone) | https://opengameart.org/content/fantozzis-footsteps-grasssand-stone | CC0 | footsteps, indoor steps and rain |
| Footsteps Leather, Cloth, Armor | https://opengameart.org/content/footsteps-leather-cloth-armor | CC0 (or OGA-BY 3.0; taken as CC0) | footsteps, indoor steps and rain |
| GOLD TAPE: 55 56 Weather Wind | https://archive.org/details/GOLD_TAPE_55_56_Weather-Wind | CC0 1.0 | wind |
| Metal footsteps on concrete | https://opengameart.org/content/metal-footsteps-on-concrete | CC0 | footsteps |
| Owlish Media Sound Effects Pack | https://opengameart.org/content/sound-effects-pack | CC0 | indoor steps and rain |
| Park ambiences | https://opengameart.org/content/park-ambiences | CC0 | wind |
| Red Library: Nature Wind | https://archive.org/details/Red_Library_Nature_Wind | CC0 1.0 | wind |
| Rowing on the Meare, Thorpeness | https://archive.org/details/aporee_66988_77511 | Public Domain Mark 1.0 | oars |
| RPG Sound Pack | https://opengameart.org/content/rpg-sound-pack | CC0 | footsteps, indoor steps and rain |

The two ship loops (at rest and under way) are not here: the game makes them (`src/systems/comeSailAway/csaSynth/`).
