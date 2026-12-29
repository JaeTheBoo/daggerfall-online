# Silkscreen's five and seven - two glyphs, for the enhanced skin's digits

`pixelify-five.woff2` (688 bytes) holds the digits FIVE and SEVEN of **Silkscreen**
(Copyright 2001 The Silkscreen Project Authors,
github.com/googlefonts/silkscreen), licensed under the SIL Open Font
License 1.1 (`OFL.txt` beside it), subset to the two code points
U+0035 and U+0037 with fontTools:

    pyftsubset Silkscreen-Regular.ttf --unicodes=U+0035,U+0037 --flavor=woff2 --no-hinting --output-file=pixelify-five.woff2

Why: the enhanced skin is set in Pixelify Sans, whose 5 is drawn with a
cut top-left corner and reads as an 8 (or an S), and whose 7 reads as a 1,
at every size and weight. The face ships no alternate (GSUB: ccmp, frac,
liga, locl only), so the two digits come from a second pixel face that
matches Pixelify's height and stroke: Silkscreen's. They are served as a
data URI from `src/ui/pixelifyFive.js` under the family name
`Pixelify Five` with `unicode-range: U+0035, U+0037`, placed ahead of
Pixelify Sans in every stack - so only the 5 and the 7 are Silkscreen's
and no request is made for them. The OFL permits this (a subset is a
Modified Version; the Reserved Font Name "Silkscreen" is not used as the
family name).
