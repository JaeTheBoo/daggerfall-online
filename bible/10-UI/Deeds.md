# Deeds

The Stats tab's **Deeds** page shows what the account service already keeps: time played and the Record (duels, gates,
raids, serpents, dragons, Hours, stars, voyages, Silver). It does not invent local career counters — those have no
server history to show. DFU has no career sheet of this kind.

## How it works

**Rows** (`src/systems/deeds.js` `accountDeedRows`). The same facts and words as the account card
(`src/ui/enhanced/enhancedAccount.js`). Empty until signed in.

**The page** (`src/ui/deedsPage.js`). On the Stats rail after Effects. Landing: `at: 'deeds'`. It starts an account
flow and redraws when the service answers. Closing the account card resets that flow so the next draw matches the
session.

## Rules

- Only account-service facts. No character-save tallies (kills, deaths, quests, houses, cards).

## Code and tests

- `src/systems/deeds.js`, `src/ui/deedsPage.js`
- `test/systems/deeds.test.js`
