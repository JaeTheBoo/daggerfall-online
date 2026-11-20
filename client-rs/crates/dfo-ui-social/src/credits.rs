//! The credits, ported from `src/ui/credits.js` (the table) and the About pane's credits card in
//! `src/ui/enhanced/enhancedMenu.js`: what the game is built on, the mods carried with their authors' permission, and
//! the translations. Drawn with the classic [`page`](dfo_ui::page) kit; a work's link opens as a request.
//!
//! The table is the JS's English text, row for row (the conformance part `social_d.mjs` checks it against the JS).
//! The translations' rows depend on the languages installed, so they come from a [`CreditsState`].
//! Departure: the classic font has no typographic quotes, so they draw as plain ones.

use dfo_ui::page::{Cell, Page, PageHit, PageView, Row, Tone, CONTENT, RAIL};
use dfo_ui::text::{wrap_text, Font};
use dfo_ui::Quads;

/// One credited work.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Credit {
    pub title: &'static str,
    pub version: Option<&'static str>,
    pub author: &'static str,
    pub what: &'static str,
    pub terms: Option<&'static str>,
    pub contact: Option<&'static str>,
    pub link: Option<&'static str>,
}

/// `CREDITS.builtOn`.
pub const BUILT_ON: &[Credit] = &[
    Credit {
        title: "The Elder Scrolls II: Daggerfall",
        version: None,
        author: "Bethesda Softworks",
        what: "The original game. All of its art, sound, text and world data are read from your own copy’s ARENA2 folder. None of it is included here.",
        terms: None,
        contact: None,
        link: None,
    },
    Credit {
        title: "Daggerfall Unity",
        version: None,
        author: "Gavin Clayton (Interkarma) and contributors",
        what: "This game began as a rewrite of Daggerfall Unity and still uses it as its reference. Its quest scripts, book index, settings tables, game text table, interaction-mode icons and mouse cursor are included unchanged (MIT License).",
        terms: None,
        contact: None,
        link: Some("https://github.com/Interkarma/daggerfall-unity"),
    },
    Credit {
        title: "Silkscreen",
        version: Some("1.001"),
        author: "The Silkscreen Project Authors",
        what: "The digit 5 in the Enhanced skin’s numbers. Pixelify Sans’s 5 looks like an 8, so this one digit comes from Silkscreen.",
        terms: Some("SIL Open Font License 1.1. The license is included with the glyph."),
        contact: None,
        link: Some("https://github.com/googlefonts/silkscreen"),
    },
    Credit {
        title: "The 2 and the Z",
        version: None,
        author: "DFO",
        what: "Two glyphs drawn for the enhanced skin on Pixelify Sans's own grid: a 2 and a Z that can no longer be taken for each other.",
        terms: Some("The game's own work (vendor/pixelify-glyphs/, built by tools/pixelifyGlyphs.py)."),
        contact: None,
        link: None,
    },
    Credit {
        title: "Layered Gearing",
        version: None,
        author: "DFO",
        what: "The art of the Layered Gearing look: every helmet, chest and leg armor in leather, chain and plate of seven metals, and the cloaks and hoods, for both bodies, made for the game from Daggerfall's own class and enemy sprites.",
        terms: Some("Made for DFO and carried under the owner's exception for art drawn from Daggerfall's own (vendor/layered-armor/README.md)."),
        contact: None,
        link: None,
    },
    Credit {
        title: "Project Raum",
        version: None,
        author: "Mac (Lattymoy)",
        what: "The book you read Daggerfall’s books in on the Enhanced skin: project-raum’s leather journal, with a cover that opens, two-page spreads, pages that turn, and torn, stained paper. The text is Daggerfall’s own, in its own fonts.",
        terms: Some("The author’s own work, from his repository."),
        contact: None,
        link: Some("https://github.com/Lattymoy/project-raum"),
    },
    Credit {
        title: "Vorbis setup headers for FSB5",
        version: None,
        author: "The vgmstream authors, and the Xiph.org Foundation (libvorbis)",
        what: "Two Vorbis setup headers that Unity audio clips leave out. With them, Come Sail Away’s 5 sounds play exactly as the author made them.",
        terms: Some("From vgmstream’s table (ISC-style license) and libvorbis’s encoder output (BSD-3-Clause, Xiph.org). Both licenses are included with the files."),
        contact: None,
        link: Some("https://github.com/vgmstream/vgmstream"),
    },
    Credit {
        title: "Daggerfall class skins",
        version: None,
        author: "Unnamed (ExistingClasses)",
        what: "Daggerfall’s classes as looks for your character in third person: acrobat, assassin, burglar, bounty hunter, dark acolyte, Dark Brotherhood, healer, monk, nightblade, pirate and sorcerer, most in both sexes, plus the original adventurer, in 20 redrawn sprite sheets. Pick one on your profile’s Skin card.",
        terms: Some("Used with the artists’ permission, on Mac’s word. The archive states no license. Its 1,683 pictures are included unchanged."),
        contact: None,
        link: None,
    },
];

/// `CREDITS.mods`.
pub const MODS: &[Credit] = &[
    Credit {
        title: "Meaner Monsters",
        version: Some("1.5.2"),
        author: "Ralzar",
        what: "Twenty monsters made tougher, with new damage, health, level and armor. Rats, bats and zombies are gentler. Werewolves and wereboars are a fifth larger, and the dragonling is two and a half times its size. Based on version 1.5.2. With the combat overhaul on, Kirk.O’s version of these numbers is used instead.",
        terms: Some("Used with permission under its MIT License (Copyright (C) 2020 Ralzar; Author: Hazelnut & Ralzar)."),
        contact: Some("forums.dfworkshop.com"),
        link: Some("https://github.com/Ralzar81/Meaner-Monsters"),
    },
    Credit {
        title: "Unleveled Loot",
        version: Some("1.1.2"),
        author: "Ralzar",
        what: "Loot and shop stock no longer scale with your level. Weapon and armor materials depend on your luck, the shop’s quality and the kind of dungeon. Gold on bodies is divided by your level and multiplied by your luck. Daedra and Orcs can drop their own metals, and any material can stand in for another.",
        terms: Some("Used with permission under its MIT License (Copyright (C) 2020 Ralzar)."),
        contact: Some("Ralzar, through the Nexus page (daggerfallunity mod 135)"),
        link: Some("https://github.com/Ralzar81/Unleveled-Loot"),
    },
    Credit {
        title: "Physical Combat And Armor Overhaul",
        version: Some("1.44"),
        author: "Kirk.O",
        what: "The combat overhaul. Armor reduces the damage you take instead of your chance to be hit, and your skills and stats decide whether you hit. Weapons and armor wear by their kind and material, using his Believable Equipment Characteristics And Durability. Shields block by their material and your stats, critical hits multiply damage, and monsters have their own hides. His versions of Ralzar’s Meaner Monsters and of Roleplay & Realism’s archery apply when those mods are on.",
        terms: Some("Used with the author’s permission. Based on the released mod and its public source, which states no license."),
        contact: Some("kirkoliveri@gmail.com"),
        link: Some("https://github.com/magicono43/DFU-Mod_Physical-Combat-And-Armor-Overhaul"),
    },
    Credit {
        title: "Weapon Widget",
        version: Some("1.6"),
        author: "RedRoryOTheGlen",
        what: "Reworks the first-person weapon. Swings wind up from the idle pose and recover, the weapon shows in the hand you swing with, and sheathing slides it off the screen. Adds a walking bob, look inertia, stepped movement, double-size idle sprites from the mod, and recoil when you hit, parry or miss. The Morrowind arms move the same way.",
        terms: Some("Used with the author’s permission."),
        contact: Some("RedRoryOTheGlen, through the Nexus page (daggerfallunity mod 860)"),
        link: Some("https://www.nexusmods.com/daggerfallunity/mods/860"),
    },
    Credit {
        title: "Diverse Weapons",
        version: Some("1.7.3"),
        author: "RealAKP",
        what: "First-person sprites for 18 weapons in every metal, plain and enchanted, where the original game has one sprite per weapon class. Includes double-size idle sprites for Weapon Widget and matching inventory icons.",
        terms: Some("Used with the author’s permission. The script is under the MIT License, and the sprites are the author’s own paintings."),
        contact: Some("RealAKP, through the Nexus page (daggerfallunity mod 242)"),
        link: Some("https://www.nexusmods.com/daggerfallunity/mods/242"),
    },
    Credit {
        title: "GrimoireUI",
        version: Some("1.2"),
        author: "LordSquacquerone",
        what: "Daggerfall’s screens redrawn at three times the detail, with parchment and wood instead of stone, a spellbook that looks like a book, and new lettering in two fonts. Choose it under Overhauls, on the UI Overhaul card.",
        terms: Some("Used with the author’s permission. The pictures and fonts are the author’s own art, included unchanged."),
        contact: Some("LordSquacquerone, through the Nexus page (daggerfallunity mod 1222)"),
        link: Some("https://www.nexusmods.com/daggerfallunity/mods/1222"),
    },
    Credit {
        title: "Roleplay & Realism: Items",
        version: Some("1.3"),
        author: "Hazelnut & Ralzar",
        what: "Two new weapons, the Archer’s Axe and the Light Flail, and a light and a medium armor set in every metal, with their own inventory and paper-doll art. Also changes what items weigh and cost, and adds its loot tables, enemy gear, starting kits and shop stock.",
        terms: Some("Used with the authors’ permission under the MIT License. The 280 sprites are the authors’ own art."),
        contact: Some("Hazelnut, through the DFU forums (forums.dfworkshop.net) or the Nexus page (daggerfallunity mod 61)"),
        link: Some("https://www.nexusmods.com/daggerfallunity/mods/61"),
    },
    Credit {
        title: "Roleplay & Realism",
        version: Some("1.8"),
        author: "Hazelnut",
        what: "The mod’s rule changes: bows hit harder the longer you draw them, no climbing with a weapon out, swing speed from both speed and strength, smaller to-hit bonuses from materials, armor that wears from blows, the classic strength bonus, bank loans by level, ships boarded only from port towns, an encumbrance penalty, lights put out when you leave a dungeon by day, a purification potion that cures poison, varied looks for human enemies by class, expulsion from the Thieves Guild and Dark Brotherhood for poor work, hand-to-hand training at the Fighters Guild, and beds you can click to sleep in. Also its NPC variants, enhanced riding, refined training and the Master Armorer quests.",
        terms: Some("Used with the author’s permission under the MIT License."),
        contact: Some("Hazelnut, through the DFU forums (forums.dfworkshop.net) or the Nexus page (daggerfallunity mod 16)"),
        link: Some("https://www.nexusmods.com/daggerfallunity/mods/16"),
    },
    Credit {
        title: "Shield Widget",
        version: Some("1.6"),
        author: "RedRoryOTheGlen",
        what: "Shows your shield in first person, which the original game never did. It is drawn in its own metal and looks more battered as its condition drops. It slides away when you sheathe, swing or cast, bobs as you walk, raises and lowers, and rocks when a blow lands on it.",
        terms: Some("Used with the author’s permission, with the mod’s own 600 sprites."),
        contact: Some("RedRoryOTheGlen, through the Nexus page (daggerfallunity mod 733)"),
        link: Some("https://www.nexusmods.com/daggerfallunity/mods/733"),
    },
    Credit {
        title: "Weapon Sheathing",
        version: Some("1.6"),
        author: "Greatness7",
        what: "Sheathed Morrowind weapons stay on your body, at the hip or on the back in their own scabbards, with a quiver for a bow. Its 71 scabbard models and 3 skeleton add-ons are included and work as they do in OpenMW. The scabbards are by akortunov, Greatness7, Heinrich, London Rook, Lord Berandas, Melchior Dahrk, MementoMoritius, Petethegoat, PikachunoTM and Remiros, as the mod’s readme credits them.",
        terms: Some("The mod’s own permission: free to use with credit and no fee."),
        contact: Some("Greatness7, through the Nexus page (morrowind mod 46069)"),
        link: Some("https://www.nexusmods.com/morrowind/mods/46069"),
    },
    Credit {
        title: "Handheld Torches",
        version: Some("1.4.1"),
        author: "RedRoryOTheGlen",
        what: "Carrying a light takes a free hand. Drawing a two-handed weapon stows or drops your torch, and it lights again when your hand is free. Keys light, put out, drop and throw a torch, and a thrown torch can set an enemy alight. In first person you see your hand holding the light. Dropped torches keep burning, light the room, can be picked up and stay after a save.",
        terms: Some("Used with the author’s permission, with the mod’s own textures."),
        contact: Some("RedRoryOTheGlen, through the Nexus page (daggerfallunity mod 780)"),
        link: Some("https://www.nexusmods.com/daggerfallunity/mods/780"),
    },
    Credit {
        title: "Climates & Calories",
        version: Some("1.7.1"),
        author: "Ralzar",
        what: "Survival. You feel the temperature from the climate, season, hour, weather, clothes and armor. Hunger, thirst, sleep and wetness are needs, food spoils, you can make camp and light campfires, and where you sleep matters. There are four tiers in Settings: Off, Boons (the default: neglect costs nothing, and staying fed, watered and rested gives bonuses), Casual (neglect only borrows stamina, which comes back once the need is met) and Hard (needs can hurt your attributes and health and make you sick).",
        terms: Some("Reworked from the mod’s rules with the author’s permission, passed on by Mac. Its numbers were the starting point, and its own art is used for spoiled food, raw meat and the waterskin."),
        contact: Some("Ralzar, on the DFU forums"),
        link: Some("https://www.nexusmods.com/daggerfallunity/mods/49"),
    },
    Credit {
        title: "World Tooltips",
        version: Some("1.1"),
        author: "jefetienne",
        what: "Shows a name under the crosshair for what you are looking at: a person, a shop sign and its opening hours, a door and its lock level, a dungeon entrance, a lever, a wheel, a ladder, a bookshelf, a summoned Daedra, and what a chest or a body holds. On the Enhanced skin it appears at the crosshair instead of in the mod’s tooltip panel.",
        terms: Some("Used with permission under its MIT License (Copyright (c) 2009-2018 jefetienne), with a second MIT notice for Daggerfall Workshop."),
        contact: Some("jefetienne, on the DFU forums"),
        link: Some("https://www.nexusmods.com/daggerfallunity/mods/158"),
    },
    Credit {
        title: "Readied Spellcasting Hands",
        version: Some("1.3"),
        author: "jefetienne",
        what: "Your hands stay raised while a spell is readied, in the spell’s element, instead of an empty screen. The cast plays on from them when you click. Works with the classic first-person hands.",
        terms: Some("Used with permission under its MIT License (Copyright (c) 2009-2018 jefetienne), with a second MIT notice for Daggerfall Workshop."),
        contact: Some("jefetienne, on the DFU forums"),
        link: Some("https://www.nexusmods.com/daggerfallunity/mods/91"),
    },
    Credit {
        title: "Windmills of Daggerfall",
        version: Some("2.0"),
        author: "Kamer",
        what: "Windmills: the tower and its sails, the machinery inside with its turning gear and roller, 17 climate and season looks, and the 7 farms he chose for them. Enhanced skin only. The Classic skin shows Daggerfall’s own farms.",
        terms: Some("Used with the author’s permission."),
        contact: Some("DFU Discord"),
        link: None,
    },
    Credit {
        title: "World of Daggerfall",
        version: Some("2.0"),
        author: "Kamer",
        what: "The wilderness: his 65 layouts of bandit camps and forts, ruins, shrines, mountains and rock fields, listed at 227,938 places across the Iliac Bay, one to a map square, with the bandits, bears, warriors and treasure they hold. Also his camp outside Privateer’s Hold.",
        terms: Some("Used with the author’s permission, confirmed by Mac."),
        contact: Some("DFU forums"),
        link: Some("https://www.nexusmods.com/daggerfallunity/mods/181"),
    },
    Credit {
        title: "Low Poly Trees",
        version: Some("5"),
        author: "SquidKamer",
        what: "3D trees, bushes and stumps in the wilderness: his 253 low-poly models replace Daggerfall’s flat sprites, each tree with its own size and angle. Far away they are drawn as pictures, so you can still see to the horizon. Their leaves and bark are painted from your own Daggerfall art and from Seasons of the Iliac Bay’s, so they change with the seasons.",
        terms: Some("Included on Mac’s word. SquidKamer’s permission is still to be recorded."),
        contact: Some("DFU Discord"),
        link: None,
    },
    Credit {
        title: "Basic Roads",
        version: Some("1.3.1"),
        author: "Hazelnut",
        what: "Roads and tracks across the Iliac Bay, from the author’s hand-drawn network, painted into the ground. Shown in both skins and on the map.",
        terms: Some("Used with the author’s permission. The road painter is under the MIT License (Copyright (C) 2020 Hazelnut)."),
        contact: Some("DFU forums"),
        link: Some("https://github.com/ajrb/dfunity-mods"),
    },
    Credit {
        title: "Travel Options",
        version: Some("1.11"),
        author: "Hazelnut",
        what: "Travel across the land instead of arriving at once. The travel map lets you choose Daggerfall’s fast travel or a sped-up journey, with a panel to steer it, stops for encounters and places, and a key to follow Basic Roads’ roads and tracks. The travel map also gets a ports filter, a page with the road network drawn on it, a location info key and location markers. The autopilot is Jedidia’s, from Tedious Travel.",
        terms: Some("Code under the MIT License (Copyright (C) 2020 Hazelnut; PlayerAutoPilot Copyright (C) 2019 Jedidia). The 3 interface textures are the mod’s own art, used with the author’s permission."),
        contact: Some("forums.dfworkshop.net"),
        link: Some("https://github.com/ajrb/dfunity-mods"),
    },
    Credit {
        title: "Dynamic Skies",
        version: Some("2.3.4"),
        author: "BadLuckBurt and carademono",
        what: "The sky with Enhanced environments on: a sun and atmosphere (built on Feral Pug’s extension of Unity’s procedural sky), 2 cloud layers for each weather, twinkling stars, Masser and Secunda moving through their phases, its own fog colors and distances, longer sunrises and sunsets, lightning flashes in storms, and pixel snow. The shader, presets and textures are the mod’s own. The Classic skin keeps Daggerfall’s painted sky.",
        terms: Some("Used with the authors’ permission."),
        contact: Some("Lysandus' Tomb Discord server"),
        link: Some("https://github.com/drcarademono/dynamic-skies"),
    },
    Credit {
        title: "Seasons of the Iliac Bay",
        version: Some("1.1"),
        author: "RosyTheRascal",
        what: "Autumn, spring and winter repaints of the trees, rocks and plants in woodland, hill, haunted and mountain areas. The textures are not included: they are read from your own copy of the mod.",
        terms: Some("Used with the author’s permission."),
        contact: Some("Lysandus' Tomb Discord server"),
        link: None,
    },
    Credit {
        title: "Ambient Text",
        version: Some("1.8"),
        author: "Regnier",
        what: "Now and then, a short line about your surroundings: 918 written by the author, chosen by the kind of place or dungeon you are in, the hour and the weather. It stays quiet indoors and waits longer after each line.",
        terms: Some("Used with the author’s permission, with the author’s own lines."),
        contact: Some("forums.dfworkshop.net"),
        link: None,
    },
    Credit {
        title: "Eye Of The Beholder",
        version: Some("2.1"),
        author: "RedRoryOTheGlen",
        what: "Third person without Morrowind data. Scroll the mouse wheel to swing the camera out behind your shoulder. It moves clear of walls, and you are drawn as the mod’s own sprite from 8 directions, standing, walking, attacking and casting, on foot or riding.",
        terms: Some("Used with the author’s permission, with the mod’s own 3,035 sprites."),
        contact: Some("rmufrancisco@gmail.com"),
        link: None,
    },
    Credit {
        title: "Immersive Footsteps",
        version: Some("1.01"),
        author: "Kirk.O",
        what: "Footsteps that match the ground: grass, gravel, sand, mud, snow, stone paths and shallow or deep water outdoors, tile, stone or wood floors indoors, dungeon water, and leather, chain or plate boots on stone. Your armor rattles as you walk, and the mod adds its own landing and splash sounds. Comes in 2 sound qualities.",
        terms: Some("Used with the author’s permission, from the author’s MIT-licensed source, with the mod’s 210 sound clips."),
        contact: Some("forums.dfworkshop.net"),
        link: None,
    },
    Credit {
        title: "Better Ambience",
        version: Some("0.1.4"),
        author: "Joshua Steinhauer",
        what: "The camera shakes when you are hurt, more for bigger hits. Each dungeon gets its own fog color and light, and an echo on every sound. Rain can be heard, muffled, indoors and at dungeon entrances. Its own footsteps with an armor clank stay off while Immersive Footsteps is on, as that mod’s author asks.",
        terms: Some("Used with the author’s permission under the MIT License, with the 29 sound clips the mod uses, from the author’s repository. Its rain and snow particle changes are not included."),
        contact: Some("forums.dfworkshop.net"),
        link: None,
    },
    Credit {
        title: "Oblivion Remaster Like Leveling",
        version: Some("0.5.3"),
        author: "Unnamed (Nexus Morrowind 56569)",
        what: "Another way to level, offered when you create a character. Raising skills fills a 100-point bar instead of Daggerfall’s skill total: primary and major skills fill it fastest, minor skills next and the rest slowest, and any overflow carries into the next level. Each level up gives you points to spend on a few attributes, with Luck costing more. You can set the points, how many attributes, and Luck’s cost on the mod’s tile. Originally an OpenMW Lua mod for Morrowind.",
        terms: Some("Used with the author’s permission, on Mac’s word. The archive states no license and names no author."),
        contact: None,
        link: None,
    },
    Credit {
        title: "Horse Cart and Cargo",
        version: Some("1.0.0-rc12"),
        author: "demifiend000",
        what: "Your horse and wagon stay in the world. They wait where you dismount, or follow you or stay on command. Hitch the horse to the wagon, mount by walking up to them, and call them to you outdoors. Reach the wagon from an entrance it is parked near. Its load shows by weight and its wheels turn. Online, other players see them where you left them.",
        terms: Some("Used with the author’s permission, with the mod’s own horse art."),
        contact: Some("demifiend000, through the Nexus page (daggerfallunity mod 1374)"),
        link: Some("https://www.nexusmods.com/daggerfallunity/mods/1374"),
    },
    Credit {
        title: "Project Legacy",
        version: Some("0.4.1"),
        author: "Lattymoy, Ghð§† and Positronico",
        what: "Your family and its tree. When you fall, an heir carries on your line: a sibling, a child or a newborn, with traits from their blood and upbringing. Switch between siblings, in a Bloodline house where death is final or an Enduring house where it costs years. Recover the remains and heirloom of the fallen and lay them to rest. Family members you are not playing live at the family home, where you can meet them and play them. Find it on the pause menu’s Family tab.",
        terms: Some("Used with permission: Mac is Lattymoy, the mod’s first-named author. Rebuilt from the released mod with its bugs fixed."),
        contact: None,
        link: None,
    },
    Credit {
        title: "Beautiful Villages of Daggerfall",
        version: Some("1.4.2"),
        author: "carademono",
        what: "The Iliac Bay’s villages, hamlets, farms, manors and temples laid out again, and its roadside taverns rebuilt: 7,317 places, exactly as the author arranged them. Most pieces it borrows from other mods (Daggerfall Expanded Textures, the RMB Resource Pack and others) are replaced with stand-ins made for this game.",
        terms: Some("Used with the author’s permission. Every town is the author’s edit applied to your own game files."),
        contact: Some("carademono, through the Lysandus’ Tomb Discord server"),
        link: Some("https://www.nexusmods.com/daggerfallunity/mods/566"),
    },
    Credit {
        title: "Beautiful Cities of Daggerfall",
        version: Some("0.5.0"),
        author: "carademono",
        what: "The Iliac Bay’s cities laid out again, with districts, walls, gates, markets and docks: 410 cities, exactly as the author arranged them. Most pieces it borrows from other mods are replaced with stand-ins made for this game.",
        terms: Some("Used with the author’s permission. Every city is the author’s edit applied to your own game files."),
        contact: Some("carademono, through the Lysandus’ Tomb Discord server"),
        link: Some("https://www.nexusmods.com/daggerfallunity/mods/720"),
    },
    Credit {
        title: "Vanilla Enhanced",
        version: Some("3.4.7"),
        author: "carademono",
        what: "Daggerfall’s textures remastered: the ground, trees, rocks and plants, city walls and dungeons. Turn it on from the Texture Overhaul card, where its add-ons Masked Roads (with Kokey) and Snowless Swamps and Jungles have their own switches.",
        terms: Some("Used with the author’s permission. The author’s repaints are included unchanged from the mod’s public repository."),
        contact: Some("carademono, through the Lysandus’ Tomb Discord server"),
        link: Some("https://www.nexusmods.com/daggerfallunity/mods/273"),
    },
    Credit {
        title: "Warm Ashes - Ships",
        version: Some("1.1"),
        author: "Kamer",
        what: "Pirate ambushes at sea. Fast travel by ship can be attacked by pirates: you fight on your ship’s deck with your crew (on a borrowed ship if you own none), with the raiders’ ships nearby. Beat them and you land where you were headed. Includes his 4 quests and 6 ship layouts.",
        terms: Some("Used with the author’s permission. The quests are his own, unchanged, and the ships are his edits applied to your own game files."),
        contact: Some("DFU Discord"),
        link: Some("https://www.nexusmods.com/daggerfallunity/mods/985"),
    },
    Credit {
        title: "World Events - Raiding Parties",
        version: Some("1.1"),
        author: "Kamer",
        what: "Raids on towns across Tamriel. Each day knights, bandits or orcs attack for 2 hours (10 real minutes online). Drive off 15 to 25 of them, with the town watch beside you, to free the town and raise your standing.",
        terms: Some("Made by Kamer for this game, used with his permission, with some bugs fixed."),
        contact: Some("DFU Discord"),
        link: None,
    },
    Credit {
        title: "Daggerfall Arena",
        version: Some("1.0"),
        author: "Kamer",
        what: "The Arena of Daggerfall, a colosseum in the middle of Daggerfall city: his arena with its tiers, torches and braziers, and a 32-block undercroft beneath it. It is drawn with your own Daggerfall art.",
        terms: Some("Used with the author’s permission, passed on by Mac."),
        contact: Some("DFU Discord"),
        link: None,
    },
    Credit {
        title: "Iliac Puddle No More",
        version: Some("1.2.2"),
        author: "jet082",
        what: "Makes the Iliac Bay a real sea. The seafloor falls away from every coast to as deep as 250 meters, and you can see the surface from above and below. Swim in open water: dive, surface, put on a burst of speed, climb out onto the shore and watch your breath. The deep has its own fog and light, weed, coral and schools of fish, its own creatures, and wrecks and sunken treasure under their guard.",
        terms: Some("Used with the author’s permission. The coastline is rebuilt from your own Daggerfall files."),
        contact: Some("jet082, through the Nexus page (daggerfallunity mod 1304)"),
        link: Some("https://www.nexusmods.com/daggerfallunity/mods/1304"),
    },
    Credit {
        title: "There’s a Hole in the Bottom of the Ocean",
        version: Some("1.1.0"),
        author: "jet082",
        what: "Blue holes in the deep. Far out in Iliac Puddle No More’s sea, the seafloor drops into a black pit under a plume of miasma. Swim down to reach a drowned, lightless dungeon where creatures of the deep replace the fire creatures, and loot is one material better.",
        terms: Some("Used with the author’s permission."),
        contact: Some("jet082, through the Nexus page (daggerfallunity mod 1313)"),
        link: Some("https://www.nexusmods.com/daggerfallunity/mods/1313"),
    },
    Credit {
        title: "Come Sail Away",
        version: Some("2.1"),
        author: "RedRoryOTheGlen",
        what: "A boat of your own to sail. Buy one as parts or as a deed, put it in the water (near a port for a deed) and take the helm. Row with the oars, or raise the sails, trim them to the wind and let it carry you. Pack the boat up to carry it with you. Includes his boats, sails, oars, wind gauge, waves and sounds.",
        terms: Some("Used with the author’s permission, with his own pictures and sounds. Some wave textures are rebuilt from your own Daggerfall files."),
        contact: Some("RedRoryOTheGlen, through the Nexus page (daggerfallunity mod 1131)"),
        link: Some("https://www.nexusmods.com/daggerfallunity/mods/1131"),
    },
    Credit {
        title: "Foraging",
        version: Some("1.7"),
        author: "Harbinger451",
        what: "Make a living in the wilderness. Use a Wood-Axe to chop wood, a Pick-Axe to mine gems and metals, a Sickle to cut plants, a Spade to rob graves, a Fishing-Net to fish and a Basket to forage for food. It works by daylight, away from towns and enemies, depending on your attributes, the climate and the season. You can also fetch firewood for commoners and nobles. Its quests use 4 actions from Jagget’s Quest Actions Extension, rewritten here with thanks.",
        terms: Some("Used with the author’s permission, with his own quests and textures, and 6 bugs fixed."),
        contact: None,
        link: None,
    },
    Credit {
        title: "Immersive Travel",
        version: Some("1.5"),
        author: "kkgobkk",
        what: "Carriages at the city gates. A carriage and driver wait outside walled cities and take you to a town or village for a fare: a daily fee plus any nights at an inn. Online, the carriage is how you fast travel over land.",
        terms: Some("Used with the author’s permission. The 4 city gates are the author’s edits applied to your own game files."),
        contact: Some("kkgobkk, through the Nexus page (daggerfallunity mod 986)"),
        link: Some("https://www.nexusmods.com/daggerfallunity/mods/986"),
    },
    Credit {
        title: "Physical Items",
        version: Some("0.1.29"),
        author: "demifiend000",
        what: "Items lie in the world as themselves. A fallen enemy’s gear scatters around the body to be picked up piece by piece, and Shift-clicking an item in your pack drops it in front of you. Each shows its own picture (its Morrowind one when Morrowind data is attached) and a rarity glow.",
        terms: Some("Used with the author’s permission. It includes no art."),
        contact: Some("demifiend000, through the Nexus page (daggerfallunity mod 1411)"),
        link: Some("https://www.nexusmods.com/daggerfallunity/mods/1411"),
    },
    Credit {
        title: "Heat Haze",
        version: Some("1.0.1"),
        author: "demifiend000",
        what: "Heat shimmer in the desert. On sunny and cloudy days the distant land and sky waver in the heat, fading in after sunrise and out before sunset. Part of the enhanced outdoors.",
        terms: Some("Used with the author’s permission, on Mac’s word."),
        contact: Some("demifiend000, through the Nexus page (daggerfallunity mod 1397)"),
        link: Some("https://www.nexusmods.com/daggerfallunity/mods/1397"),
    },
    Credit {
        title: "Windfall",
        version: Some("1.0.0"),
        author: "demifiend000",
        what: "Wind that changes from day to day. Trees and plants sway each in their own way, some days are windy or stormy, gusts come and go with their own sounds, and leaves and snow blow off the branches. Part of the enhanced outdoors.",
        terms: Some("Used with the author’s permission, on Mac’s word, with the mod’s own pictures and sounds."),
        contact: Some("demifiend000, through the Nexus page (daggerfallunity mod 1396)"),
        link: Some("https://www.nexusmods.com/daggerfallunity/mods/1396"),
    },
    Credit {
        title: "Snowfall",
        version: Some("1.0.5"),
        author: "demifiend000",
        what: "Daggerfall’s winter ground repainted with the author’s snow. Part of the enhanced outdoors.",
        terms: Some("Used with the author’s permission, on Mac’s word."),
        contact: Some("demifiend000, through the Nexus page (daggerfallunity mod 1401)"),
        link: Some("https://www.nexusmods.com/daggerfallunity/mods/1401"),
    },
    Credit {
        title: "Sands of the Alik’r",
        version: Some("2"),
        author: "Unnamed (Nexus mod 1390)",
        what: "The desert ground repainted as pale, rippled dune sand. Part of the enhanced outdoors.",
        terms: Some("Used with the author’s permission, on Mac’s word. The archive names no author."),
        contact: None,
        link: Some("https://www.nexusmods.com/daggerfallunity/mods/1390"),
    },
    Credit {
        title: "The King’s Gambit",
        version: Some("1"),
        author: "Unnamed (thekingsgambit.dfmod)",
        what: "A battle of armies and kings, played at a tavern’s card table against the regulars, or online against another player. Its units use the Iliac Hand cards’ pictures, and its kings the Bay deck’s.",
        terms: Some("Used with permission, on Mac’s word. The bundle names no author."),
        contact: None,
        link: None,
    },
    Credit {
        title: "Daggerfall Enemy Expansion",
        version: Some("1.3.4"),
        author: "Kamer & Kab",
        what: "Fifty new enemies and the encounter tables they come from (DEX): goblins, trolls that get back up, minotaurs, golems, Dwarven centurions, mounted knights, necromancers, witches, the Vengeful King Lysandus and more, ported from the authors’ own source, in Kamer’s and Kab’s art - Daggerfall’s own sprites among it, some under their paint - and in Morrowind’s bodies where Morrowind has the creature.",
        terms: Some("Ported from the shipped bundle and the authors’ own source; their art carried byte for byte (Daggerfall’s own sprites among it rebuilt from your files) - see vendor/daggerfall-enemy-expansion/README.md for the permission record."),
        contact: Some("Kamer & Kab, through the Nexus page (daggerfallunity mod 372)"),
        link: Some("https://www.nexusmods.com/daggerfallunity/mods/372"),
    },
    Credit {
        title: "MUDEX",
        version: Some("1.0.1"),
        author: "Ralzar",
        what: "Meaner Unleveled Daggerfall Enemy Expansion: Meaner Monsters as its author made it for Daggerfall Enemy Expansion. With both on, it sets the stats of 35 monsters, old and new, and gives every kind of dungeon its own themed, unleveled encounter tables.",
        terms: Some("Used with permission, on Mac’s word; its two tables carried byte for byte. The repository states no license."),
        contact: None,
        link: Some("https://github.com/Ralzar81/MUDEX"),
    },
];

/// A credited language (`translationCredits`), its sentences already in the player's language; the card shows a
/// work in the same shape.
#[derive(Debug, Clone, PartialEq, Default)]
pub struct TranslationCredit {
    pub title: String,
    pub author: String,
    pub what: String,
    pub terms: Option<String>,
    pub link: Option<String>,
}

/// The languages the game holds text for, English aside.
pub trait CreditsState {
    fn translations(&self) -> Vec<TranslationCredit>;
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum CreditsRequest {
    None,
    Close,
    /// Open a work's link outside the game.
    OpenLink(String),
}

/// The classic font draws ASCII: typographic quotes become plain ones.
pub fn plain_quotes(s: &str) -> String {
    s.replace(['\u{2019}', '\u{2018}'], "'").replace(['\u{201c}', '\u{201d}'], "\"").replace('\u{2014}', "-")
}

/// The credits card.
#[derive(Debug, Default)]
pub struct CreditsPage {
    kit: Page,
}

impl CreditsPage {
    /// The wrapped rows and, per row, the link it opens.
    fn view(s: &dyn CreditsState, font: &Font) -> (PageView, Vec<Option<String>>) {
        // a page without tabs spreads its rows from the rail's left to the content's right
        let width = CONTENT[0] + CONTENT[2] - RAIL[0] - 2.0 - 8.0;
        let (mut rows, mut links) = (Vec::new(), Vec::new());
        let mut push = |r: Row, l: Option<String>| {
            rows.push(r);
            links.push(l);
        };
        let wrapped = |push: &mut dyn FnMut(Row, Option<String>), text: &str, tone: Tone| {
            for line in wrap_text(&font.fnt, &plain_quotes(text), width) {
                push(Row { label: line, tone, ..Row::default() }, None);
            }
        };
        let intro = "What this game is built on, and the mods included with their authors' permission.";
        wrapped(&mut push, intro, Tone::Note);
        let translations = s.translations();
        let groups = [
            ("Built on", BUILT_ON.iter().map(row_of).collect()),
            ("Mods", MODS.iter().map(row_of).collect()),
            ("Translations", translations),
        ];
        for (heading, list) in groups {
            if list.is_empty() {
                continue;
            }
            push(Row::title(heading), None);
            for TranslationCredit { title, author, what, terms: foot, link } in list {
                wrapped(&mut push, &format!("{title} by {author}"), Tone::Title);
                wrapped(&mut push, &what, Tone::Plain);
                if let Some(f) = foot {
                    wrapped(&mut push, &f, Tone::Note);
                }
                if let Some(l) = link {
                    let short = l.trim_start_matches("https://").trim_start_matches("http://").to_string();
                    let cells = vec![Cell::Button { label: "Link".into(), enabled: true }];
                    push(Row { label: short, tone: Tone::Dim, cells, ..Row::default() }, Some(l));
                }
            }
        }
        (PageView { title: "Credits".into(), tabs: vec![], tab: 0, rows, foot: String::new() }, links)
    }

    pub fn click(&mut self, s: &dyn CreditsState, font: &Font, vx: f64, vy: f64) -> CreditsRequest {
        let (v, links) = Self::view(s, font);
        match self.kit.hit(&v, vx, vy) {
            Some(PageHit::Close) => CreditsRequest::Close,
            Some(PageHit::Row(r) | PageHit::Cell { row: r, .. }) => {
                links[r].clone().map_or(CreditsRequest::None, CreditsRequest::OpenLink)
            }
            _ => CreditsRequest::None,
        }
    }

    pub fn key_down(&mut self, s: &dyn CreditsState, font: &Font, code: &str) -> CreditsRequest {
        if code == "Escape" {
            return CreditsRequest::Close;
        }
        let (v, _) = Self::view(s, font);
        self.kit.key(&v, code);
        CreditsRequest::None
    }

    pub fn wheel(&mut self, s: &dyn CreditsState, font: &Font, dir: i32) {
        let (v, _) = Self::view(s, font);
        self.kit.scroll_by(&v, dir);
    }

    pub fn draw(&mut self, out: &mut Quads, s: &dyn CreditsState, width: f64, height: f64, font: &Font) {
        let (v, _) = Self::view(s, font);
        self.kit.draw(out, &v, width, height, font);
    }
}

/// A work as the card shows it: its heading, its sentence, its foot line (the terms, then `Contact: X.`), its link.
fn row_of(c: &Credit) -> TranslationCredit {
    let title = match c.version {
        Some(v) => format!("{} {v}", c.title),
        None => c.title.to_string(),
    };
    let contact = c.contact.map(|x| format!("Contact: {x}."));
    let terms = match (c.terms, contact) {
        (Some(t), Some(k)) => Some(format!("{t} {k}")),
        (Some(t), None) => Some(t.to_string()),
        (None, k) => k,
    };
    TranslationCredit { title, author: c.author.into(), what: c.what.into(), terms, link: c.link.map(String::from) }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn table_and_rows() {
        assert_eq!(BUILT_ON[0].title, "The Elder Scrolls II: Daggerfall");
        assert!(MODS.iter().all(|c| !c.title.is_empty() && !c.author.is_empty() && !c.what.is_empty()));
        assert_eq!(plain_quotes("copy\u{2019}s"), "copy's");
        let c = Credit {
            title: "T",
            version: Some("1.0"),
            author: "A",
            what: "W",
            terms: Some("MIT."),
            contact: Some("x@y"),
            link: None,
        };
        assert_eq!(row_of(&c).title, "T 1.0");
        assert_eq!(row_of(&c).terms.as_deref(), Some("MIT. Contact: x@y."));
    }
}
