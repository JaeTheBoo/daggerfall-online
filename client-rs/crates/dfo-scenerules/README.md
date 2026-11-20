# dfo-scenerules

The rules inside `src/scenes` and `src/ui` that no other crate ports: records, words, laws, timers and the intents
the client sends. Modules follow the JS folders (`scenes::<folder>`, `ui::<folder>`, `top` for files directly in
the folder). Each test in `tests/` holds its module to `conformance/fixtures/scenerules/<part>.json`, written by the
real JS (`node conformance/run-all.mjs scenerules`).

## CLIENT-DECIDES

Outcomes the JS client decides today. The ports keep today's behaviour; the server should own each one.

| JS file:line | Port | What the client decides | What the server needs |
|---|---|---|---|
| scenes/eliteGates/egClient.js:351 | `egRestVitals` | a rest's share of magicka and fatigue | send the rest's vitals |
| scenes/quest/questFoeHost.js:487 | `KeptKillLedger::credit` | a partner's quest kill credit | the kill events by tag, credit per party |
| scenes/quest/questFoeHost.js:570 | `adoptsOrphanQuestFoe` | who takes an orphaned quest foe | the room names the heir |
| scenes/delve/delveOnline.js:38 | `delvePlanWire` | the delve's site plan | plan the sites |
| scenes/delve/delveVaultServed.js:18 | `vault_laid` | pays the vault's gold | pay with the claimed slot |
| scenes/starfall/starRewards.js:69 | `star_grant` | the offline star spoils roll and grant | roll off the receipt and level |
| scenes/portalCounter.js:103, systems/portalAsk.js:20 | `counter_ask` | offline stone purchase | the pack's shards and the count |
| scenes/gate/gateCourt.js:777, :797 | `CourtLedger` | gate and tithe spoils rolls | roll off the receipt and tithe seed |
| scenes/gate/gateCourt.js:538 | `CourtLedger` judge trap | the soul trap roll | the trap chance and the fall moment |
| scenes/riteHost.js:510 | `RiteWords` | falls counted in the save | count kills by the rite tag |
| scenes/ohLootHost.js:22 | `oh_upgrade_due` | the abyss's pile and body upgrades | roll the upgrade |
| scenes/roomLootHost.js:558, :616, :642 | room loot rules | grants, take and put judging | judge every claim, hand the piece |
| scenes/searchRoom.js:71 | `SearchRoom::ours` | keeps a search's birth | keep it in the room |
| scenes/spoilsPool.js:242 | `recover_spoils` | grants a crash record's pieces at boot | hold the share until a save confirms it |
| scenes/superDungeon/sdHost.js:313 | sd find send | says it found the Hollow | the relay checks the radius already |
| ui/homeTransferWindow.js:162 | send check | refuses an accept the wallet cannot pay | the service referees; this saves a round trip |
| scenes/starfall/starfallHost.js:217 | `StarBlows::set` | blows seen on a star, kept in local storage and sent as `hb` | count landed blows from the game server |
| scenes/starfall/starfallHost.js:938 | (owner, not ported) | the owner stands waves, master and circle and judges `wc` | stand the foes and judge their falls |
| scenes/deepWatersHost.js:141 | `stands_the_deep` | the elected client spawns the deep foes for everyone near | spawn the deep itself, or elect from the players' places it holds |
| ui/potionMakerWindow.js:305, :315 | `mix_step`, `Pot` | offline, mints the mixed potion and spends the pot | the brew act (`mixAsk`, hooks.brew) judged and minted by the service |
| ui/item/itemMakerWindow.js:541, :552 | item maker rules | offline, takes the gold and lays the enchantments | the realm's enchant judged, priced and laid by the server |
| ui/bankWindow.js:362, :382 | `bank_commit` | offline, runs the bank transaction on the local accounts | through a home the server judges first; it must also own the balances |
| ui/spell/spellMakerWindow.js:822 | `SpellSheet::make_args` | none online (the realm's `spellMake` act makes it); offline the book act runs locally | judge the made rows, price and gold |
| ui/charSheetDoor.js:114 | `level_up_rollout` | opens the level-up a character says it owes | check each level rise against the XP it earned |
| ui/gambitTableHud.js:166 | `stake_picks`, `stake_picks_model` | refuses a stake over the purse or the night | the relay referees online stakes; offline the session settles them |

Not ported, also client-decided: naval/crewDeal.js:20 `crewDealOf`, naval/navalSeaSet.js:35 `legendTidemail`,
naval/cacheHaul.js:17 `cacheHauled`, deepWater/deepWatersEncounters.js:532 `trySpawnTreasureGuards`,
riteHost.js:637 chest roll, delveHost.js:332 `rollVault`, roomBaseRoll.js:77, :169 base rolls, roomLootHost.js:775,
:797 term minting.
