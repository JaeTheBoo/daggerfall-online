# legacy: Project Legacy

The family line's rules (`src/systems/legacy/*.js`), with the pure rule parts of `src/scenes/legacyHost.js` and
`src/scenes/legacyRemainsStand.js`. Module `dfo_tail::legacy`. A family is its JSON record (`serde_json::Value`),
changed as the JS changes it. Persons are named by their index in `family.people`.

## Ported

| JS file | Rust items |
| --- | --- |
| `age.js` | `age::{YEAR_MINUTES, SPANS, span_of, start_age_of, toll_years, age_of, is_elder, is_spent, pay_toll, toll_line}` |
| `casual.js`, `facePose.js`, `settings.js`, `houseName.js` | `leaf::{is_casual, face_pose, legacy_settings, legacy_on, TOLL_SHARES, house_word}` |
| `net/houseLaw.js` (read by `legacyLaw`, `unionKinLaw`) | `leaf::{house_name_ok, house_given_ok, house_claim_ok, read_house}`, restated because `dfo-wire` is not a dependency |
| `legacyLaw.js` | `law::{blood_gift, lineage_law_findings}` and its constants |
| `unionKinLaw.js` | `law::{sid_ok, kin_card, read_union_kin}` and the kin constants |
| `revived.js` | `revived::{revived_of, stamp_revived, drop_revived, take_revived}` |
| `places.js` | `places::{is_town_entry, map_pixel_of, town_at, nearest_town, nearest_town_anywhere, birth_search, load_search}`, plus `SearchParams` (`URLSearchParams`) |
| `influence.js` | `influence::{member_standing, read_standing, inherit_standing, inherit_regards, news_key, read_news, note_news, merge_news, hear_news, read_heard, merge_heard, news_for}` |
| `family.js` | `family::*`: names, the founding, kin queries, inheritance, `add_child`, `roll_siblings`, `born_values`, `record_death`, `successors`, `newborn_allowed`, `line_continues`, `end_family`, `set_current`, `read_family`, `member_look`, `read_remains` |
| `marriage.js` | `marriage::*`: topics, `court_gain`, `court`, `warm_courtship`, `propose`, `wed`, `wed_player`, `player_spouse_lost`, `child_step`, `text` |
| `courtDeeds.js` | `deeds::*`: `deeds_for`, labels, questions, `deed_refusal`, `deed_affection`, `deed_regard`, `deed_tally`, `text` |
| `store.js` | `store::*`: `Storage` (the caller's `localStorage`), `load_family`, `store_family`, `same_person`, `rekey_clashes`, `merge_facts`, `list_families`, the birth handoff, `newest_save_of` |
| `household.js` | `household::*`: family resident ids, `sync_houses`, `deeds_due`, the family home, `household_of`, `resident_of`, `kin_of`, `kin_line`, `kin_greeting` |
| `tree.js` | `tree::layout_tree` |
| `unionKin.js` | `union_kin::{union_kin_of, union_kin_heard, raised_word, kin_born_line}` |
| `waitingHouses.js` | `waiting::*`: `waiting_houses`, `spare_lines`, `spare_families`, `without_line`, the button words, `take_up_line` |
| `heirloom.js` | `heirloom::*`: `remains_gold_of`, `pick_heirloom`, `mark_heirloom`, `attune_heirloom`, remains items, `blessing_of`, `blessed_in`, `legacy_fold`, `heirloom_weapon_damage`, `heirloom_line` |
| `realmLine.js` | `host::{merge_lines, PUSH_TRIES, LINE_REFUSALS, is_line_refusal}` |
| `scenes/legacyHost.js` | `host::{merge_family, fall_outcome, settle_pending, hunt_heir, gold_stack, remains_of, estate_due, mark_estate_paid, text}` and its constants |
| `scenes/legacyRemainsStand.js` | `host::remains_to_stand` |

The caller supplies the dice (`&mut dyn FnMut() -> f64`; `family::family_rng` is the JS's mulberry32). It also
supplies the name banks (`family::NameBanks`: nameHelper on DFRandom's one stream), the look law (`family::LookLaw`,
which is `validLook` in `dfo-wire`), `localStorage` (`store::Storage`) and the item rules (`dfo_items::ItemRules`).

## CLIENT-DECIDES

Each of these is decided on the client today. To own it, the realm needs the inputs named.

- `family.js:479` `addChild`, `family.js:509` `rollSiblings`, `family.js:348` `heirAnswer`: the newborn's race,
  career, name, heir answer and how many siblings come, all on client dice. The server needs the parents' records,
  the settings and its own seed.
- `family.js:421` `bloodOf`, `family.js:432` `hearthOf`, `family.js:554` `bornValues`: the stat and skill gifts a
  child is born with. The server needs the parents' stats, skills and groups, and the rolled base values.
- `family.js:443` `estateOf`, `legacyHost.js:593`: the estate is a share of the gold the client says the dead
  carried. The server needs the dead's purse.
- `legacyHost.js:426` `payEstateOf`, `legacyHost.js:486` `settlePending`: the estate gold and the bequest are paid
  into the heir's purse and pack. The server needs the pending record and the heir's inventory.
- `legacyHost.js:762` `remainsOf`, `heirloom.js:96` `pickHeirloom`, `heirloom.js:43` `remainsGoldOf`: which item
  becomes the heirloom (at the heirloom chance, on client dice) and the gold left on the remains. The server needs the
  dead's items and purse.
- `heirloom.js:133` `attuneHeirloom`, `heirloom.js:198` `legacyFold`, `heirloom.js:219` `heirloomWeaponDamage`: an
  heirloom grows a generation at a rest, and its armour and damage bonus follow. The server needs the item and the
  rest event.
- `heirloom.js:175` `blessingOf`, `legacyHost.js:887`: the skill points a rest blesses. The server needs the
  fallen's skills.
- `age.js:56` `payToll`, `legacyHost.js:559`: the years a death takes and whether the span is spent. The server needs
  the person's age record and lived minutes.
- `legacyHost.js:463` `takeDeeds`, `household.js:70` `syncHouses`: the houses the heir inherits. The server needs
  the account's held houses.
- `marriage.js:129` `court`, `marriage.js:157` `warmCourtship`, `courtDeeds.js:94` `deedAffection`: affection gained
  (the client's roll and taste). `marriage.js:292` `childStep`: the child chance, on client dice. The server needs
  the resident's personality and the day.
- `family.js:569` `recordDeath`, `legacyHost.js:513` `fallOutcome`: who fell, how, and who may take the mantle. The
  server needs the death event.
- `family.js:199` `mintFamilyId`: the family id is minted from the client's clock and dice.
- `influence.js:94` `inheritStanding`, `influence.js:121` `inheritRegards`: the share of reputation and regard a
  newborn inherits. The server needs the parent's standing.

## DEAD?

None. Every file under `src/systems/legacy/` is imported. `tree.js` is imported by `src/ui/familyPages.js`, and
`waitingHouses.js` by `src/ui/enhanced/enhancedMenu.js` (found with `grep -rn "legacy/<file>" src`).

## Skipped

- The host's glue in `legacyHost.js`: the save hooks, prompts, HUD lines as they are said, resident spawning, the
  network push loop and `createLegacyHost`'s own state. Only its rule parts are ported.
- `realmLine.js`'s fetches and retries. Only the merge and its constants are ported.
- `nameHelper.js` and DFRandom: there is no Rust port yet, so they are injected through `NameBanks`.
- `validLook` (`net/wire.js`): injected as `LookLaw`, because `dfo-wire` is not a dependency of `dfo-tail`.
- `t()`: only the English fallback, with `{x}` and `{x, number}` (en-US grouping).
- `\p{L}` in the house-name law is read as `char::is_alphabetic` (shortcut).
- `jsv::max` and `jsv::min` handle signed zero themselves: `dfo_items::js::max` uses `f64::max`, which may answer
  -0 where `Math.max(0, -0)` answers 0 (seen in `bloodGift`).

## RULES-FOUND rows

- `src/scenes/legacyHost.js` (marked dfo-sheet): `dfo-sheet` holds only `level.rs`'s `legacy_start_max` and
  `birth_skill_ok`. The family, ageing and inheritance rules are ported here instead: `host.rs`, with the law it
  calls in the other `legacy` files.
- `src/scenes/legacyRemainsStand.js`: its rule, which remains stand and where, is `host::remains_to_stand`.
  The pool and the billboard stay in the scene.

## Tests

`tests/legacy_*.rs` against `conformance/fixtures/tail/legacy.json` (`conformance/tail/legacy.mjs`). The fixture
redirects the legacy modules' `nameHelper.js` import to `conformance/tail/legacy.names.mjs`, which logs each draw for
the Rust to replay. If another part loads `family.js` first, the log stays empty and the fixture throws.
