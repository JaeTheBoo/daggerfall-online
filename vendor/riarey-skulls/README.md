# Tanya Riarey's skull - the dungeon difficulty mark

`dungeon-skull.png` (15 x 16) is made from one icon of the **Skull Game Icons** by **Tanya Riarey**
(opengameart.org/content/skull-game-icons): `skull_icon_03.png` in `skull_icons_512.zip`.

The page offers the icons under several licences, **CC0** among them, and the game takes them under CC0 (public domain).
It asks: "Can be used without crediting me, but if you do, please use Tanya Riarey". The game credits Tanya Riarey on the
About screen with a link to the page.

The artist says on the page that the icons are "fully hand-drawn" and that they do not use AI.

## How it is made

`tools/dungeonSkull.mjs` builds it from the original file:

    node tools/dungeonSkull.mjs "<unzipped pack>/skull_icon_03.png"

It recolours the bone charcoal with a green light on the brow and round the edge, shrinks it to fit 16 x 16 with hard
edges, and paints the eyes red. No colour of Daggerfall's is in it. `src/ui/dungeonSkulls.js` draws it.
