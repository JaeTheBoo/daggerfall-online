# Ravenmore's scroll - the Profession and Mastery Scrolls' pictures

`scroll-profession.png` and `scroll-mastery.png` (43 x 31 each) are made from one icon of the **Fantasy Icon Pack**
by **Ravenmore** (ravenmore.itch.io/fantasy-icon-pack): `Icon Pack/128x128/scroll.png` in `RavenmoreIconPack_2017.zip`.

The pack's terms, as its page states them:

- "You CAN use them in any number of commercial projects :)"
- "Credits linking back to this page always appreciated"
- "You can NOT re-distribute them as part of another asset pack, free or paid."
- "You can not create NFTs or train AI on them"

The page also says no generative AI was used. The game carries two edited pictures, not the pack, and credits the
pack on the About screen with a link to its page.

## How they are made

`tools/ravenmoreScrolls.mjs` builds both from the original file:

    node tools/ravenmoreScrolls.mjs "<unzipped pack>/Icon Pack/128x128/scroll.png"

It turns the scroll 40 degrees clockwise so it lies flat, shrinks it to fit 43 x 32 with hard edges, and raises its
contrast. Then it paints the cord green for the Profession Scroll and red for the Mastery Scroll. The files keep full
colour. The game snaps each to the player's own palette as it loads (`src/world/scrollArt.js`).
