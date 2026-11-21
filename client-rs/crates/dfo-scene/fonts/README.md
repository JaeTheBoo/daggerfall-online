# The card faces' type

The JS card painters (`src/render/cardFaces.js`, `src/render/iliacCardFaces.js`) set their words in `Georgia, serif`.
Georgia is not free to bundle, so the Rust replay (`src/gambit_draw/text.rs`, rasterised with ab_glyph) draws them
in Liberation Serif instead: a serif face, metric-compatible with Times New Roman, and what a browser without Georgia
falls back to on Linux. Departure: Georgia -> Liberation Serif.

| file | style the painters ask for |
| --- | --- |
| `LiberationSerif-Regular.ttf` | the rules text (`5.2px Georgia, serif`) |
| `LiberationSerif-Bold.ttf` | corners, names, the gem's and shield's numbers (`bold ...`) |
| `LiberationSerif-Italic.ttf` | the flavor text (`italic ...`) |

Copied unchanged from Debian's `fonts-liberation` 1:2.1.5 (`/usr/share/fonts/truetype/liberation/`). Licence: the
SIL Open Font License 1.1, Copyright (c) 2012 Red Hat, Inc. with Reserved Font Name Liberation, digitized data
copyright (c) 2010 Google Corporation (`OFL-LiberationSerif.txt`, Debian's copyright file). The OFL permits bundling
the fonts with software; the files are unmodified, so the Reserved Font Name stays theirs.
