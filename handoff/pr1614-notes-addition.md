# For PR #1614's description (checked with scripts/steNotes.mjs)

Under `## Patch notes: Instruments, weapons and weapon wear`, before `### Weapon glow and Aura Armory`:

### DFO Online art

- The art of DFO Online is on by default: the new weapons in your hands, and the new characters.
- Other players see your character in the armour, clothes and weapon that you wear. You see other players in the same way.
- In first person, you see the weapons of DFO Online. If you attach a weapon mod, you see the weapons of the mod.
- To use the art as before, turn off **DFO Online art**. This switch is on your profile card and in **Settings**, **Textures & looks**.
- When you change the switch, the change shows the next time the game loads.

In `## What changed`, before `Docs:`:

- **DFO Online art on by default** (`src/systems/features.js` `forge-art`, the `forgeArt` pref, the profile card's switch):
  the forge's first-person frames win over the Diverse Weapons set the port ships, and a mod the player attached wins
  over the forge (`fpsWeapon.js` `forgeFirst`); off, the studio installs none of the forge's character art.
- **The players in what they wear** (`src/systems/studioArt/forgePeople.js`, `eotbBody.js`, `src/net/peer/peerDress.js`):
  the player's own sprite and every other player's are dressed as a foe is, on the class body their right hand picks,
  in their body, race and kit; until a look is whole the sprite is drawn as before.

