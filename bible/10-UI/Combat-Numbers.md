# Combat Numbers

The numbers and words that rise over the world in a fight: what each blow did, what healed, what was dodged and what
armor stopped. Enhanced Plus only; the classic skin shows none. No two of them ever cover each other, and the player
chooses which show and how each looks. Daggerfall and Daggerfall Unity show no such numbers.

## How it works

**The words** (`src/ui/hitNumbers.js`). The numbers are a readout of the combat formula, not a second opinion. Each
player attack reports its resolution once, and `numberFor` turns it into a kind and a text. A power's name or
"Stagger" joins the number its blow raised (`tagHit`). A breach body's number waits for the room's word.

**The kinds** (`src/ui/combatNumbers/numberKinds.js`, `NUMBER_KINDS`). Fourteen, each with its size, weight, colors
and starting height. What the player deals starts just over the reticle; what happens to the player starts at it and
below. A spell's damage is the Damage kind, because a duel and a breach do not say which blow was a spell. Life steal
is the Healing kind.

**A place each** (`numberField.js`, `numberPlacement.js`). Every number rises at one speed, so two that start apart
never meet. A new number takes the free place nearest the one it wants: beside the others first, then a row further
off, up for what the player deals and down for what the player takes.

- It is placed once its moment's blows are all told and before the page is drawn, so a joined word counts in its width.
- A number that grows as it appears is given room for its largest.
- A word or a new sum that widens a number already up has it placed again.
- With no room left, the oldest number gives way.

**The look** (`numberStyles.js`). For each kind the player chooses whether it shows, its font, size (50% to 250%),
bold, italic and color. Combat words turned off take the tags under other numbers with them. The choices are written on
the number itself, over the text font setting and Grimoire's own face, which both restyle every word.

- The choices have their own shelf, `dagger.combatNumbers.v1`. `uiPrefs.js` is part of the relay's bundle, and a look on
  one player's screen is no reason to deploy the relay.
- Only what the player chose is kept. A stored choice that makes no sense is ignored.
- A chosen color lights the glow of a kind that has one, and gets a dark shadow whatever it is, so it reads anywhere.

**The settings** (`numberSettings.js`). The Combat numbers row, Settings > Interface > HUD, opens a panel under it.
A preview plays a small fight on a field of its own, made by the game's own makers (`numberSamples.js`), and the kind
being changed is in every moment of it. On a screen tall enough the preview stays in view while the controls scroll.
Every font is a button written in that font, and My font is in the one the player named. They are on the page and not in
a drop-down, because the system draws a drop-down's list and may use one font for all of it. The list of installed fonts
(`src/ui/fontNameRow.js`, shared with the text font setting) shows each name in its own font too.

All numbers changes every kind at once. It has no color row: one color for all would hide what tells the kinds apart.
The tab's Restore defaults and the panel's own resets put the shipped look back.

**Motion.** With Reduced motion on, a number stands still in its place and fades.

## Pins

`test/ui/combatNumbers/` (the places, a crowded fight frame by frame, the shelf and the panel),
`test/ui/enhanced/hitNumbers.test.js` (the words), mutants in `tools/mutants/combat_numbers.json`.
