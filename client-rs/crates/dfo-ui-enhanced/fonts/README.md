# The Enhanced Plus skin's faces

The JS Enhanced Plus skin sets its words in the family `Pixelify Five`: Pixelify Sans, with the digit five from
Silkscreen and its own 2 and Z (`src/ui/pixelifyFive.js`). These are the same three faces as TrueType files, so the
Rust client draws the same glyphs (`src/webfont.rs`, rasterised with ab_glyph).

| file | what | made from |
| --- | --- | --- |
| `PixelifySans-400.ttf`, `PixelifySans-500.ttf` | Pixelify Sans, the variable font fixed at weight 400 and 500 | `app/launcher/fonts/PixelifySans-latin.woff2` (sha256 `4a5633a0...f382`) |
| `pixelify-five.ttf` | Silkscreen's 5 (U+0035) | `vendor/silkscreen-five/pixelify-five.woff2` (sha256 `af37e91a...bc91`) |
| `pixelify-glyphs.ttf` | the 2 and the Z (U+0032, U+005A) | `vendor/pixelify-glyphs/pixelify-glyphs.woff2` (sha256 `41d611e2...2a48`) |

Made with fontTools 4.68 (`fontTools.varLib.instancer.instantiateVariableFont(font, {"wght": w})` for the two
weights; the other two only unpacked from WOFF2):

    TTFont(src).flavor = None; save(dst)

Licences: Pixelify Sans is Copyright 2021 The Pixelify Sans Project Authors (`OFL-PixelifySans.txt`); Silkscreen is
Copyright 2001 The Silkscreen Project Authors (`OFL-Silkscreen.txt`). Both are under the SIL Open Font License 1.1,
which permits bundling them with software. The 2 and the Z are DFO's own drawing on Pixelify's grid. These files are
Modified Versions under the OFL (an instance and subsets); none uses a Reserved Font Name as its family name.
