# public/art/stone-throw — where the stone came from

The stone that the Stone's Throw spell throws is **Moon Rock 02** from
[Poly Haven](https://polyhaven.com/a/moon_rock_02). Rico Cilliers and Greg Zaal photographed it; Jenelle van Heerden
processed it. Every Poly Haven asset is **CC0** (public domain): see <https://polyhaven.com/license>.

The files are as Poly Haven ships them, in its own layout, so the glTF reads its files unchanged. Nothing here was
painted, edited or re-encoded:

| File | From | SHA-256 |
| --- | --- | --- |
| `moon_rock_02_1k.gltf` | <https://dl.polyhaven.org/file/ph-assets/Models/gltf/1k/moon_rock_02/moon_rock_02_1k.gltf> | `fada2419ab6de440c24081bf06545f37c41c3d4f8bb57fc4d1ba45bdb35baf5d` |
| `moon_rock_02.bin` | <https://dl.polyhaven.org/file/ph-assets/Models/gltf/8k/moon_rock_02/moon_rock_02.bin> | `3ba6af10eebb46347e4e0c9d3e2a836d1328525d9d47e82b798a13d9ca2b216f` |
| `textures/moon_rock_02_diff_1k.jpg` | <https://dl.polyhaven.org/file/ph-assets/Models/jpg/1k/moon_rock_02/moon_rock_02_diff_1k.jpg> | `2df7bedcd0f169d76f37af52768c2a674019b6c6b812492a47c230726cff96ad` |

The glTF also names a normal map and a roughness map. The game does not ship them: its lit mesh draws one colour
map. `src/scenes/stoneThrowFx.js` reads the glTF through the POI importer and gives those two maps no bytes.
