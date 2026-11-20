//! The arena's words (`src/systems/arena/arenaText.js` `ARENA_TEXT`): every line the gate, the bouts, the crowd, the HUD,
//! the ladder, the undercroft, the banners, the bookmaker, the Arena window and the arena online say. Lines that take
//! a name are functions; the strings are the JS's to the character.

use super::js::{gold_sum, num_str};

/// `ARENA_TEXT.heraldNotice`.
pub const HERALD_NOTICE: [&str; 7] = [
    "The Arena of Daggerfall",
    "",
    "Hear me! The gates of the arena stand open.",
    "Bouts begin soon. The Red and Blue Banners are",
    "taking names, and the bookmaker is taking bets.",
    "",
    "Come back when the drums sound.",
];
/// `ARENA_TEXT.deedMoved`.
pub const DEED_MOVED: [&str; 8] = [
    "A letter from the Daggerfall Bank:",
    "",
    "By order of the Court, your house was cleared",
    "to make way for the Arena of Daggerfall.",
    "Your deed now names a similar house in the city.",
    "Your placed furniture is back in your furnishings.",
    "Everything from your chests and floors",
    "waits in a chest in the new house.",
];
/// `ARENA_TEXT.deedMovedNote` (`%s` the new house's name).
pub const DEED_MOVED_NOTE: &str = "The Daggerfall Bank moved my deed to %s. The arena took my old house.";

/// `ARENA_TEXT.homeMove`.
pub mod home_move {
    use super::*;
    /// `homeMove.refund`.
    pub fn refund(gold: f64) -> String {
        format!("{} gold for your catalog pieces was refunded to your bank account.", gold_sum(gold))
    }
    /// `homeMove.hallMoved`.
    pub const HALL_MOVED: [&str; 6] = [
        "A letter from the Daggerfall Bank:",
        "",
        "By order of the Court, your guild hall was cleared",
        "to make way for the Arena of Daggerfall.",
        "The hall now stands in another house in the city.",
        "The treasury was refunded for its pieces.",
    ];
    /// `homeMove.hallNote`.
    pub const HALL_NOTE: &str = "The Daggerfall Bank moved our guild hall to %s. The arena took the old one.";
    /// `homeMove.aHouse`.
    pub const A_HOUSE: &str = "a house in Daggerfall";
    /// `homeMove.tenants`.
    pub fn tenants(n: i64) -> String {
        if n == 1 {
            "A tenant's room moved too. It closes when its rent runs out.".into()
        } else {
            format!("{n} tenants' rooms moved too. They close when their rent runs out.")
        }
    }
    /// `homeMove.roomMoved`.
    pub fn room_moved(n: i64) -> String {
        format!("Room {n} (moved, closes when its rent runs out)")
    }
    /// `homeMove.arena`.
    pub const ARENA: &str = "The arena stands where that house was. It is not for sale.";
    /// `homeMove.unmoved`.
    pub const UNMOVED: &str = "That home is outside the arena. It does not need to move.";
    /// `homeMove.changed`.
    pub const CHANGED: &str = "Your home changed during the move. It will move next time you play online.";
}

/// `ARENA_TEXT.gateNames`.
pub mod gate_names {
    /// `gateNames.herald`.
    pub const HERALD: &str = "The Herald of the Arena";
    /// `gateNames.redRecruiter`.
    pub const RED_RECRUITER: &str = "Red Banner Recruiter";
    /// `gateNames.blueRecruiter`.
    pub const BLUE_RECRUITER: &str = "Blue Banner Recruiter";
    /// `gateNames.bookmaker`.
    pub const BOOKMAKER: &str = "The Bookmaker";
    /// `gateNames.warden`.
    pub const WARDEN: &str = "Arena Warden";
}

/// `ARENA_TEXT.herald`: the Herald at the gate.
pub mod herald {
    /// `herald.greet`.
    pub const GREET: [&str; 3] = [
        "Hear me! Steel and sand, blood and glory!",
        "The Arena of Daggerfall welcomes you, friend.",
        "Step closer. The crowd is hungry tonight.",
    ];
    /// `herald.onNow`.
    pub fn on_now(a: &str, b: &str) -> String {
        format!("On the sand now: {a} against {b}.")
    }
    /// `herald.nextAt`.
    pub fn next_at(hh: &str) -> String {
        format!("Next exhibition at {hh}.")
    }
    /// `herald.ladderNext`.
    pub fn ladder_next(tier: &str, label: &str) -> String {
        format!("Your next bout: {tier} - {label}.")
    }
    /// `herald.ladderDone`.
    pub const LADDER_DONE: &str = "You are the Grand Champion. Nobody is left to beat.";
    /// `herald.title`.
    pub fn title(t: &str) -> String {
        format!("They call you {t} here.")
    }
    /// `herald.watch`.
    pub const WATCH: &str = "W - Watch the bout";
    /// `herald.fight`.
    pub const FIGHT: &str = "F - Fight";
    /// `herald.hall`.
    pub const HALL: &str = "H - Fighters' hall";
    /// `herald.leave`.
    pub const LEAVE: &str = "L - Leave";
    /// `herald.window`.
    pub const WINDOW: &str = "A - Arena window";
    /// `herald.noWatch`.
    pub const NO_WATCH: &str = "No bout right now. Come back on the hour.";
    /// `herald.noFight`.
    pub const NO_FIGHT: &str = "You are too hurt to fight. Rest first.";
    /// `herald.underWay`.
    pub const UNDER_WAY: &str = "It has already begun. Watch from here.";
    /// `herald.watchSeen`.
    pub const WATCH_SEEN: &str = "You saw this bout begin. The next is on the hour.";
    /// `herald.intrude`.
    pub const INTRUDE: &str = "Hold! That fighter is in a bout. Strike again and the watch will have you.";
    /// `herald.intrudeCrime`.
    pub const INTRUDE_CRIME: &str = "Guards! Seize that brawler!";
    /// `herald.waitWord`.
    pub const WAIT_WORD: &str = "Wait for the word!";
    /// `herald.gateOpen`.
    pub const GATE_OPEN: &str = "The gate is open. The Herald waits outside.";
}

/// `ARENA_TEXT.call`: the Herald's call on the sand.
pub mod call {
    /// `call.exhibition`.
    pub const EXHIBITION: &str = "An exhibition bout!";
    /// `call.ladder`.
    pub fn ladder(tier: &str, label: &str) -> String {
        format!("{tier} - {label}!")
    }
    /// `call.champion`.
    pub fn champion(tier: &str) -> String {
        format!("For the title of {tier} Champion!")
    }
    /// `call.grand`.
    pub const GRAND: &str = "For the title of Grand Champion!";
    /// `call.melee`.
    pub const MELEE: &str = "A Grand Melee! Every fighter for themselves!";
    /// `call.players`.
    pub const PLAYERS: &str = "A rated bout!";
    /// `call.casual`.
    pub const CASUAL: &str = "A friendly bout! Nothing counts!";
    /// `call.fighter` (`home` blank: the name alone).
    pub fn fighter(name: &str, home: &str) -> String {
        if home.is_empty() {
            format!("{name}!")
        } else {
            format!("From {home} - {name}!")
        }
    }
    /// `call.versus`.
    pub const VERSUS: &str = "Against...";
    /// `call.marks`.
    pub const MARKS: &str = "Fighters, to your marks!";
}

/// `ARENA_TEXT.count`.
pub const COUNT: [&str; 4] = ["3", "2", "1", "Fight!"];

/// `ARENA_TEXT.verdict`.
pub mod verdict {
    /// `verdict.yield`.
    pub fn yield_(w: &str, l: &str) -> String {
        format!("{l} yields! The bout goes to {w}.")
    }
    /// `verdict.fall`.
    pub fn fall(w: &str, l: &str) -> String {
        format!("{l} is down! {w} takes the bout.")
    }
    /// `verdict.ringout`.
    pub fn ringout(w: &str, l: &str) -> String {
        format!("{l} is out of the ring! {w} wins by ring-out.")
    }
    /// `verdict.judges`.
    pub fn judges(w: &str) -> String {
        format!("Time! The judges give it to {w}.")
    }
    /// `verdict.draw`.
    pub const DRAW: &str = "Time! The judges call it a draw.";
    /// `verdict.grand`.
    pub fn grand(w: &str) -> String {
        format!("{w} is the Grand Champion of the Arena!")
    }
    /// `verdict.tier`.
    pub fn tier(w: &str, t: &str) -> String {
        format!("{w} is the {t} Champion!")
    }
    /// `verdict.forfeit`.
    pub fn forfeit(w: &str, l: &str) -> String {
        format!("{l} has left the sand! {w} wins by forfeit.")
    }
    /// `verdict.void`.
    pub const VOID: &str = "The bout is void.";
}

/// `ARENA_TEXT.purse`.
pub mod purse {
    /// `purse.won`.
    pub fn won(gold: i64) -> String {
        format!("Purse: {gold} gold.")
    }
    /// `purse.favoured`.
    pub fn favoured(gold: i64) -> String {
        format!("The crowd loves you! Purse: {gold} gold.")
    }
    /// `purse.hated`.
    pub fn hated(gold: i64) -> String {
        format!("The crowd hates you. Purse cut to {gold} gold.")
    }
    /// `purse.lost`.
    pub const LOST: &str = "No purse for the beaten.";
    /// `purse.repeat`.
    pub const REPEAT: &str = "You have won this bout before, so it pays no purse this time.";
}

/// `ARENA_TEXT.ladder`: the ladder's progress after a win.
pub mod ladder {
    /// `ladder.boutWon`.
    pub fn bout_won(n: i64) -> String {
        format!("{n} of 3 won at this rank.")
    }
    /// `ladder.champOpen`.
    pub fn champ_open(tier: &str) -> String {
        format!("The {tier} Champion will see you now.")
    }
    /// `ladder.tierUp`.
    pub fn tier_up(tier: &str) -> String {
        format!("You climb to {tier}.")
    }
    /// `ladder.runLost`.
    pub fn run_lost(tier: &str) -> String {
        format!("Your run in {tier} is over. Win three in a row to face its champion.")
    }
    /// `ladder.points`.
    pub fn points(n: i64, b: &str) -> String {
        format!("{n} point{} for {b}.", if n == 1 { "" } else { "s" })
    }
}

/// `ARENA_TEXT.healed`.
pub const HEALED: &str = "The arena's healers see to your wounds.";
/// `ARENA_TEXT.ammoBack`.
pub fn ammo_back(n: i64) -> String {
    if n == 1 {
        "The keepers hand back the shot you loosed.".into()
    } else {
        format!("The keepers hand back the {n} shots you loosed.")
    }
}

/// `ARENA_TEXT.refuse`: what a bout in play will not allow.
pub mod refuse {
    /// `refuse.rest`.
    pub const REST: &str = "You cannot rest during a bout.";
    /// `refuse.travel`.
    pub const TRAVEL: &str = "Finish your bout first.";
    /// `refuse.door`.
    pub const DOOR: &str = "The gates stay shut until the bout ends.";
    /// `refuse.save`.
    pub const SAVE: &str = "You cannot save during a bout.";
    /// `refuse.map`.
    pub const MAP: &str = "Nothing to map here but sand.";
    /// `refuse.yieldEarly`.
    pub const YIELD_EARLY: &str = "You can only yield when badly hurt.";
    /// `refuse.potion`.
    pub const POTION: &str = "No potions on the sand.";
    /// `refuse.magic`.
    pub const MAGIC: &str = "That magic is not allowed on the sand.";
}

/// `ARENA_TEXT.wayOut`.
pub const WAY_OUT: &str = "The gate to the city";

/// `ARENA_TEXT.barks`: the crowd's barks by what just happened.
pub mod barks {
    /// `barks.hit`.
    pub const HIT: &[&str] = &["Again!", "Hit him!", "Yes!", "That's the way!", "Harder!", "Give it to them!"];
    /// `barks.hitHated`.
    pub const HIT_HATED: &[&str] = &["Boo!", "Cheat!", "Get off the sand!", "Dirty fighter!"];
    /// `barks.crit`.
    pub const CRIT: &[&str] =
        &["Blood! Blood on the sand!", "Oh, that one hurt!", "Did you see that?", "Right in the guts!"];
    /// `barks.knockdown`.
    pub const KNOCKDOWN: &[&str] =
        &["Get up, you dog!", "Down he goes!", "Stay down!", "He felt that one in Sentinel!"];
    /// `barks.stall`.
    pub const STALL: &[&str] = &[
        "Is that a sword or a spoon?",
        "Fight, you cowards!",
        "My gran hits harder!",
        "Are you dancing or fighting?",
        "Wake up!",
    ];
    /// `barks.flee`.
    pub const FLEE: &[&str] = &["Coward!", "Stand and fight!", "Run home to your mother!", "Where are you going?"];
    /// `barks.comeback`.
    pub const COMEBACK: &[&str] = &["Not done yet!", "On your feet!", "Look at that!", "Here we go!"];
    /// `barks.yield`.
    pub const YIELD: &[&str] = &["Shame!", "Soft!", "Give us our money back!"];
    /// `barks.fall`.
    pub const FALL: &[&str] = &["That's it!", "Finished!", "Carry him out!"];
    /// `barks.ringout`.
    pub const RINGOUT: &[&str] = &["Out! Out!", "Off the sand!", "Over the line!"];
    /// `barks.timeout`.
    pub const TIMEOUT: &[&str] = &["Booo!", "Call that a fight?", "Judges, are you blind?"];
    /// `barks.roar`.
    pub const ROAR: &[&str] = &["Arena! Arena!", "More! More!", "Blood and sand!"];
    /// `barks.beast`.
    pub const BEAST: &[&str] = &["Not fair!", "Feed him to it!", "Let the beast go!"];
}

/// `ARENA_TEXT.chant`: a home town's chant.
pub fn chant(town: &str) -> String {
    format!("{town}! {town}!")
}

/// `ARENA_TEXT.mood`: the crowd's mood by its band (`boo`, `jeer`, `murmur`, `cheer`, `roar`).
pub fn mood(band: &str) -> &'static str {
    match band {
        "boo" => "Booing",
        "jeer" => "Jeering",
        "murmur" => "Murmuring",
        "cheer" => "Cheering",
        "roar" => "Roaring",
        _ => "",
    }
}

/// `ARENA_TEXT.hud`.
pub mod hud {
    use super::super::js::{num_str, pad2};
    /// `hud.crowd`.
    pub const CROWD: &str = "Crowd";
    /// `hud.stamina`.
    pub const STAMINA: &str = "Stamina";
    /// `hud.yieldHint`.
    pub const YIELD_HINT: &str = "Sheathe your weapon to yield.";
    /// `hud.timeLeft`: "m:ss".
    pub fn time_left(s: i64) -> String {
        let m = (s as f64 / 60.0).floor();
        let r = s % 60;
        let rs = if r >= 0 { pad2(r) } else { format!("{r:0>2}") };
        format!("{}:{rs}", num_str(m))
    }
    /// `hud.darling`.
    pub const DARLING: &str = "Darling";
    /// `hud.villain`.
    pub const VILLAIN: &str = "Villain";
    /// `hud.you`.
    pub const YOU: &str = "You";
    /// `hud.out`: a fighter out of the bout by how (`yield`, `fall`, `ringout`).
    pub fn out(how: &str) -> Option<&'static str> {
        match how {
            "yield" => Some("Yielded"),
            "fall" => Some("Down"),
            "ringout" => Some("Out"),
            _ => None,
        }
    }
    /// `hud.vs`.
    pub const VS: &str = "vs";
    /// `hud.eachAlone`.
    pub const EACH_ALONE: &str = "each alone";
}

/// `ARENA_TEXT.tiers`: the ten tiers' names.
pub const TIERS: [&str; 10] = [
    "The Pit",
    "Bloodied",
    "Sworn",
    "Gladiator",
    "Myrmidon",
    "Bloodsworn",
    "Hero",
    "Champion",
    "Paragon",
    "The Grand Melee",
];
/// `ARENA_TEXT.titles`: the title each tier's champion beaten gives.
pub const TITLES: [&str; 10] = [
    "Pit Fighter",
    "Bloodied",
    "Sworn",
    "Gladiator",
    "Myrmidon",
    "Bloodsworn",
    "Hero",
    "Champion",
    "Paragon",
    "Grand Champion",
];
/// `ARENA_TEXT.boutLabel`.
pub fn bout_label(n: i64) -> String {
    format!("bout {n} of 3")
}
/// `ARENA_TEXT.champLabel`.
pub const CHAMP_LABEL: &str = "the Tier Champion";
/// `ARENA_TEXT.grandLabel`.
pub const GRAND_LABEL: &str = "the Grand Champion";
/// `ARENA_TEXT.epithets`.
pub const EPITHETS: [&str; 24] = [
    "the Unbroken",
    "the Butcher",
    "the Lion of the Bay",
    "Iron-Hand",
    "the Grinning",
    "Bonecrusher",
    "the Quick",
    "the Red",
    "the Patient",
    "the Wolf",
    "Half-Ear",
    "the Hammer",
    "Dawnblade",
    "the Scarred",
    "the Mountain",
    "Ironjaw",
    "the Viper",
    "the Unlucky",
    "Stormfist",
    "the Gray",
    "the Smiling",
    "Kingsbane",
    "the Bear",
    "the Last",
];
/// `ARENA_TEXT.beast`: a beast's billing.
pub fn beast(kind: &str, from: &str) -> String {
    format!("The {kind} of {from}")
}

/// `ARENA_TEXT.undercroft`: the fighters' hall.
pub mod undercroft {
    /// `undercroft.name`.
    pub const NAME: &str = "The Arena Undercroft";
    /// `undercroft.names.pitMaster`.
    pub const PIT_MASTER: &str = "The Pit Master";
    /// `undercroft.names.hallKeeper`.
    pub const HALL_KEEPER: &str = "Keeper of the Hall";
    /// `undercroft.names.armourer`.
    pub const ARMOURER: &str = "Arena Armorer";
    /// `undercroft.names.keeper`.
    pub const KEEPER: &str = "Arena Keeper";
    /// `undercroft.pitGreet`.
    pub const PIT_GREET: [&str; 2] =
        ["The training pit. No purse, no crowd, no shame.", "Spar with one of my fighters to train for the next rank."];
    /// `undercroft.pitFight`.
    pub const PIT_FIGHT: &str = "S - Spar";
    /// `undercroft.pitLeave`.
    pub const PIT_LEAVE: &str = "L - Leave";
    /// `undercroft.pitHurt`.
    pub const PIT_HURT: &str = "You are too hurt to spar. See a healer first.";
    /// `undercroft.pitBusy`.
    pub const PIT_BUSY: &str = "Finish your current bout first.";
    /// `undercroft.practiceCall`.
    pub const PRACTICE_CALL: &str = "A practice bout! To the first fall or yield!";
    /// `undercroft.practiceLabel`.
    pub const PRACTICE_LABEL: &str = "Practice";
    /// `undercroft.practiceWon`.
    pub const PRACTICE_WON: &str = "Good. The next rank will not be so kind.";
    /// `undercroft.practiceLost`.
    pub const PRACTICE_LOST: &str = "On your feet. Again, when you are ready.";
    /// `undercroft.practiceDraw`.
    pub const PRACTICE_DRAW: &str = "Time. Neither of you learned much from that.";
    /// `undercroft.chained`.
    pub const CHAINED: &str = "Leave the beasts alone. They are for the arena.";
    /// `undercroft.hallTitle`.
    pub const HALL_TITLE: &str = "The Hall of Champions";
    /// `undercroft.hallIntro`.
    pub const HALL_INTRO: &str = "The names on this wall are the arena's champions.";
    /// `undercroft.hallGrand`.
    pub fn hall_grand(name: &str) -> String {
        format!("Grand Champion - {name}")
    }
    /// `undercroft.hallTierName`.
    pub fn hall_tier_name(n: i64, tier: &str) -> String {
        format!("Tier {n}, {tier}")
    }
    /// `undercroft.hallTier`.
    pub fn hall_tier(tier: &str, title: &str, name: &str) -> String {
        format!("{tier} - {name}, {title}")
    }
    /// `undercroft.hallNone`.
    pub const HALL_NONE: &str = "No name is cut here yet.";
    /// `undercroft.hallYours`.
    pub fn hall_yours(n: i64) -> String {
        format!("Your name is cut here {}.", if n == 1 { "once".to_string() } else { format!("{n} times") })
    }
    /// `undercroft.hallNotYou`.
    pub const HALL_NOT_YOU: &str = "Your name is not cut here yet.";
    /// `undercroft.hallTheirs`.
    pub const HALL_THEIRS: &str = "The Grand Champions of the Arena:";
    /// `undercroft.hallTheir`.
    pub fn hall_their(year: i64, who: &str, banner: &str) -> String {
        format!("3E {year} - {who}, for {banner}")
    }
    /// `undercroft.plaqueTitle`.
    pub fn plaque_title(name: &str) -> String {
        format!("{name}, Grand Champion")
    }
    /// `undercroft.plaqueBare`.
    pub const PLAQUE_BARE: &str = "An empty plaque";
    /// `undercroft.plaqueLine` (`banner` blank: none said).
    pub fn plaque_line(name: &str, banner: &str, season: &str) -> String {
        let b = if banner.is_empty() { String::new() } else { format!(", for {banner}") };
        format!("{name} - Grand Champion of the Arena{b}, {season}.")
    }
}

/// `ARENA_TEXT.replay`: your ladder replay.
pub mod replay {
    /// `replay.call`.
    pub fn call(tier: &str, label: &str) -> String {
        format!("From the records: {tier}, {label}!")
    }
    /// `replay.callBare`.
    pub const CALL_BARE: &str = "A bout from the records!";
    /// `replay.herald`.
    pub const HERALD: &str = "R - Replay last bout";
    /// `replay.heraldLine`.
    pub const HERALD_LINE: &str = "You can replay your last bout.";
    /// `replay.press`.
    pub const PRESS: &str = "Replay";
    /// `replay.gone`.
    pub const GONE: &str = "That bout is no longer on record.";
    /// `replay.offline`.
    pub const OFFLINE: &str = "Replays are offline only.";
}

/// `ARENA_TEXT.teams`: the banners.
pub mod teams {
    /// `teams.name` by banner.
    pub fn name(b: &str) -> &'static str {
        match b {
            "red" => "The Red Banner",
            "blue" => "The Blue Banner",
            _ => "",
        }
    }
    /// `teams.short` by banner.
    pub fn short(b: &str) -> &'static str {
        match b {
            "red" => "Red",
            "blue" => "Blue",
            _ => "",
        }
    }
    /// `teams.the` by banner (the banner inside a sentence); `None` for no banner.
    pub fn the(b: &str) -> Option<&'static str> {
        match b {
            "red" => Some("the Red Banner"),
            "blue" => Some("the Blue Banner"),
            _ => None,
        }
    }
    /// `teams.motto` by banner.
    pub fn motto(b: &str) -> &'static str {
        match b {
            "red" => "Blood before bread.",
            "blue" => "Steel before silver.",
            _ => "",
        }
    }
    /// `teams.lore` by banner.
    pub fn lore(b: &str) -> &'static str {
        match b {
            "red" => "The oldest company in the arena. Crimson and gold, and loud.",
            "blue" => "Drilled fighters in azure and silver. Patient and hard to break.",
            _ => "",
        }
    }
    /// `teams.season`.
    pub fn season(year: i64) -> String {
        format!("the season of 3E {year}")
    }
    /// `teams.seasonDay`.
    pub fn season_day(day: i64) -> String {
        format!("day {day} of 360")
    }
    /// `teams.standing`.
    pub fn standing(red: i64, blue: i64) -> String {
        format!("Red Banner {red} - Blue Banner {blue}")
    }
    /// `teams.leads`.
    pub fn leads(b: &str) -> String {
        format!("{b} leads the season.")
    }
    /// `teams.level`.
    pub const LEVEL: &str = "The banners are tied.";
    /// `teams.laurel`.
    pub fn laurel(b: &str) -> String {
        format!("{b} won last season and wears the laurel.")
    }
    /// `teams.laurelYou`.
    pub const LAUREL_YOU: &str = "You wear the laurel. The crowd starts on your side.";
    /// `teams.none`.
    pub const NONE: &str = "You have not joined a banner.";
    /// `teams.under`.
    pub fn under(b: &str) -> String {
        format!("You fight for {b}.")
    }
    /// `teams.given`.
    pub fn given(n: i64) -> String {
        format!("You have {n} point{} this season.", if n == 1 { "" } else { "s" })
    }
}

/// `ARENA_TEXT.recruiter`: the banners' recruiters at the gate.
pub mod recruiter {
    /// `recruiter.greet` by banner.
    pub fn greet(b: &str) -> [&'static str; 2] {
        if b == "red" {
            [
                "The Red Banner! Oldest company on this sand.",
                "We were fighting the Bay's tourneys before the Blue had a flag.",
            ]
        } else {
            [
                "The Blue Banner takes fighters, not braggarts.",
                "Discipline wins seasons. Ask anyone who has faced our line.",
            ]
        }
    }
    /// `recruiter.pitch`.
    pub const PITCH: &str = "Join us and your ladder wins score for the banner.";
    /// `recruiter.rule`.
    pub const RULE: &str = "Joining is free. Switch banners and you wait a season.";
    /// `recruiter.yours`.
    pub fn yours(b: &str) -> String {
        format!("You already fight for {b}.")
    }
    /// `recruiter.theirs`.
    pub fn theirs(b: &str) -> String {
        format!("You fight for {b}. Quit with their recruiter first.")
    }
    /// `recruiter.wait`.
    pub fn wait(b: &str) -> String {
        format!("You quit {b} this season. Come back next season.")
    }
    /// `recruiter.join`.
    pub fn join(b: &str) -> String {
        format!("J - Join {b}")
    }
    /// `recruiter.quit`.
    pub fn quit(b: &str) -> String {
        format!("Q - Quit {b}")
    }
    /// `recruiter.window`.
    pub const WINDOW: &str = "A - Arena window";
    /// `recruiter.leave`.
    pub const LEAVE: &str = "L - Leave";
    /// `recruiter.askQuit`.
    pub fn ask_quit(b: &str) -> String {
        format!("Quit {b}? Your points stay with them, and you wait a season to switch.")
    }
    /// `recruiter.yes`.
    pub const YES: &str = "Y - Yes, quit";
    /// `recruiter.no`.
    pub const NO: &str = "N - No, stay";
    /// `recruiter.joined`.
    pub fn joined(b: &str) -> String {
        format!("Welcome to {b}! Your ladder wins now count for us.")
    }
    /// `recruiter.quitDone`.
    pub fn quit_done(b: &str) -> String {
        format!("You quit {b}. You can join the other banner next season.")
    }
}

/// `ARENA_TEXT.book`: the bookmaker.
pub mod book {
    /// `book.greet`.
    pub const GREET: [&str; 2] = ["Odds! Fair odds on the hour's bout!", "Every fighter has a price, friend."];
    /// `book.shut`.
    pub const SHUT: &str = "Closed for the night. Betting opens at 08:00.";
    /// `book.bout`.
    pub fn bout(a: &str, b: &str) -> String {
        format!("This hour: {a} against {b}.")
    }
    /// `book.priced`.
    pub fn priced(name: &str, price: &str, record: &str) -> String {
        format!("{name}: {price} ({record}).")
    }
    /// `book.edge`.
    pub const EDGE: &str = "The house keeps a tenth of every price.";
    /// `book.standing`.
    pub fn standing(line: &str) -> String {
        format!("You have {line}.")
    }
    /// `book.owes`.
    pub fn owes(gold: i64) -> String {
        format!("I owe you {gold} gold.")
    }
    /// `book.collect`.
    pub fn collect(gold: i64) -> String {
        format!("C - Collect {gold} gold")
    }
    /// `book.back`.
    pub fn back(key: &str, name: &str, price: &str) -> String {
        format!("{key} - Bet on {name} at {price}")
    }
    /// `book.window`.
    pub const WINDOW: &str = "W - Arena window";
    /// `book.leave`.
    pub const LEAVE: &str = "L - Leave";
    /// `book.howMuch`.
    pub fn how_much(name: &str, price: &str) -> String {
        format!("How much on {name} at {price}?")
    }
    /// `book.stake`.
    pub fn stake(n: i64, gold: i64) -> String {
        format!("{n} - {gold} gold")
    }
    /// `book.never`.
    pub const NEVER: &str = "N - Never mind";
    /// `book.taken`.
    pub fn taken(gold: i64, name: &str, price: &str) -> String {
        format!("{gold} gold on {name} at {price}. Good luck!")
    }
    /// `book.paid`.
    pub fn paid(gold: i64) -> String {
        format!("The bookmaker pays you {gold} gold.")
    }
    /// `book.evens`.
    pub const EVENS: &str = "evens";
    /// `book.price`.
    pub fn price(num: i64, den: i64) -> String {
        format!("{num} to {den}")
    }
    /// `book.wagerOn`.
    pub fn wager_on(gold: i64, name: &str, price: &str) -> String {
        format!("{gold} gold on {name} at {price}")
    }
    /// `book.open`.
    pub const OPEN: &str = "pending";
    /// `book.wonLine`.
    pub fn won_line(gold: i64) -> String {
        format!("won {gold} gold")
    }
    /// `book.drawLine`.
    pub const DRAW_LINE: &str = "draw, stake returned";
    /// `book.lostLine`.
    pub const LOST_LINE: &str = "lost";
    /// `book.whyClosed`.
    pub const WHY_CLOSED: &str = "Betting is closed.";
    /// `book.whyPlaced`.
    pub const WHY_PLACED: &str = "You already bet on this bout.";
    /// `book.whyGold`.
    pub const WHY_GOLD: &str = "You need 10 gold to bet.";
    /// `book.noPrice`.
    pub const NO_PRICE: &str = "no price";
    /// `book.notLaid`.
    pub fn not_laid(name: &str) -> String {
        format!("No bets on {name}. Too big a favorite.")
    }
    /// `book.whyRefused` by the refusal's word.
    pub fn why_refused(k: &str) -> Option<&'static str> {
        Some(match k {
            "none" => "No bout this hour.",
            "closed" => "Betting is closed.",
            "placed" => "You already bet on this bout.",
            "stake" => "Bets are 10 to 1000 gold.",
            "gold" => "Not enough gold.",
            "price" => "No bets on that fighter.",
            _ => return None,
        })
    }
}

/// `ARENA_TEXT.window`: the Arena window.
pub mod window {
    /// `window.title`.
    pub const TITLE: &str = "The Arena of Daggerfall";
    /// `window.tabs` by page.
    pub fn tab(page: &str) -> Option<&'static str> {
        Some(match page {
            "bouts" => "Bouts",
            "ladder" => "Ladder",
            "team" => "Team",
            "boards" => "Leaderboards",
            "records" => "Records",
            "rules" => "Rules",
            _ => return None,
        })
    }
    /// `window.close`.
    pub const CLOSE: &str = "Close";
    /// `window.you`.
    pub const YOU: &str = "You";
    /// `window.fighter`.
    pub const FIGHTER: &str = "A fighter";
    /// `window.and`.
    pub const AND: &str = " and ";
    /// `window.none`.
    pub const NONE: &str = "None";
    /// `window.noTitle`.
    pub const NO_TITLE: &str = "No title";
    /// `window.opponent`.
    pub fn opponent(kind: &str, level: i64) -> String {
        format!("{kind}, level {level}")
    }
    /// `window.seasonLine`.
    pub fn season_line(year: i64, day: i64) -> String {
        format!("Season of 3E {year}, day {day} of 360")
    }
    /// `window.seasonShort`.
    pub fn season_short(year: i64) -> String {
        format!("3E {year}")
    }
    /// `window.recordLine`.
    pub fn record_line(w: i64, l: i64) -> String {
        format!("{w} won, {l} lost")
    }
    /// `window.wl`.
    pub fn wl(w: i64, l: i64) -> String {
        format!("{w}-{l}")
    }
    /// `window.gold`.
    pub fn gold(n: i64) -> String {
        format!("{n} gold")
    }
    /// `window.pursesWon`.
    pub fn purses_won(n: i64) -> String {
        format!("Purses won: {n} gold")
    }
    /// `window.days`.
    pub fn days(n: i64) -> String {
        format!("{n} day{}", if n == 1 { "" } else { "s" })
    }
    /// `window.cleared`.
    pub fn cleared(n: i64, tier: &str) -> String {
        format!("Tier {n}, {tier}")
    }
    /// `window.allTen`.
    pub const ALL_TEN: &str = "All ranks cleared";
    /// `window.leading`.
    pub fn leading(b: &str) -> String {
        format!("{b} leads")
    }
    /// `window.won`.
    pub fn won(b: &str) -> String {
        format!("{b} won")
    }
    /// `window.levelShort`.
    pub const LEVEL_SHORT: &str = "Tied";
    /// `window.owed`.
    pub fn owed(gold: i64) -> String {
        format!("The bookmaker owes you {gold} gold")
    }
    /// `window.exhibitionTitle`.
    pub fn exhibition_title(hh: &str) -> String {
        format!("Exhibition at {hh}")
    }
    /// `window.onSand`.
    pub const ON_SAND: &str = "On now";
    /// `window.openNow`.
    pub const OPEN_NOW: &str = "Betting open";
    /// `window.opensAt`.
    pub fn opens_at(hh: &str) -> String {
        format!("Starts at {hh}")
    }
    /// `window.playersTitle`.
    pub const PLAYERS_TITLE: &str = "Player bouts";
    /// `window.playersLine`.
    pub const PLAYERS_LINE: &str = "Player bouts are online only.";
    /// `window.onlineOnly`.
    pub const ONLINE_ONLY: &str = "Online";
    /// `window.ladderTitle`.
    pub fn ladder_title(tier: &str, label: &str) -> String {
        format!("{tier} - {label}")
    }
    /// `window.ladderBout`.
    pub const LADDER_BOUT: &str = "Next ladder bout";
    /// `window.champBout`.
    pub const CHAMP_BOUT: &str = "Champion bout";
    /// `window.grandBout`.
    pub const GRAND_BOUT: &str = "Grand Champion bout";
    /// `window.ladderDoneTitle`.
    pub const LADDER_DONE_TITLE: &str = "Ladder complete";
    /// `window.purseLine`.
    pub fn purse_line(gold: i64) -> String {
        format!("Purse: {gold} gold, more if the crowd loves you.")
    }
    /// `window.watch`.
    pub const WATCH: &str = "Watch";
    /// `window.wager`.
    pub const WAGER: &str = "Bet";
    /// `window.placeWager`.
    pub const PLACE_WAGER: &str = "Place bet";
    /// `window.fight`.
    pub const FIGHT: &str = "Fight";
    /// `window.back`.
    pub fn back(name: &str) -> String {
        format!("Bet on {name}")
    }
    /// `window.vs`.
    pub const VS: &str = "vs";
    /// `window.favourite`.
    pub const FAVOURITE: &str = "Favourite";
    /// `window.whyGate`.
    pub const WHY_GATE: &str = "Go to the arena gate";
    /// `window.whyHurt`.
    pub const WHY_HURT: &str = "Too hurt to fight";
    /// `window.whyNotYet`.
    pub fn why_not_yet(hh: &str) -> String {
        format!("Not until {hh}")
    }
    /// `window.ladderHead`.
    pub const LADDER_HEAD: &str = "The ten ranks";
    /// `window.tierState` by state.
    pub fn tier_state(k: &str) -> Option<&'static str> {
        Some(match k {
            "cleared" => "Cleared",
            "current" => "You are here",
            "locked" => "Locked",
            "waiting" => "Not loaded",
            _ => return None,
        })
    }
    /// `window.beaten`.
    pub const BEATEN: &str = "Beaten";
    /// `window.nextFight`.
    pub const NEXT_FIGHT: &str = "Next";
    /// `window.tierPurse`.
    pub fn tier_purse(bout: i64, champ: i64) -> String {
        format!("Purse: {bout} gold a bout, {champ} for the champion")
    }
    /// `window.titleGiven`.
    pub fn title_given(t: &str) -> String {
        format!("Beat the champion to earn the title {t}.")
    }
    /// `window.yourTitles`.
    pub const YOUR_TITLES: &str = "Your titles";
    /// `window.noTitles`.
    pub const NO_TITLES: &str = "No titles yet.";
    /// `window.beastTier`.
    pub const BEAST_TIER: &str = "Beast fights. The crowd thinks them unfair.";
    /// `window.meleeTier`.
    pub const MELEE_TIER: &str = "Grand Melees. Every fighter for themselves.";
    /// `window.standingHead`.
    pub const STANDING_HEAD: &str = "This season";
    /// `window.rosterHead`.
    pub fn roster_head(b: &str) -> String {
        format!("{b}: top ten")
    }
    /// `window.pointsCol`.
    pub const POINTS_COL: &str = "Points";
    /// `window.yourPoints`.
    pub const YOUR_POINTS: &str = "Your points";
    /// `window.yourWins`.
    pub const YOUR_WINS: &str = "Ladder wins";
    /// `window.joinWhere`.
    pub const JOIN_WHERE: &str = "Join a banner at its recruiter by the gate.";
    /// `window.laurelMark`.
    pub const LAUREL_MARK: &str = "Laurel";
    /// `window.boards`.
    pub mod boards {
        /// `boards.pve`.
        pub const PVE: &str = "Highest rank";
        /// `boards.pveSub`.
        pub const PVE_SUB: &str = "Furthest up the ladder this season.";
        /// `boards.fast`.
        pub const FAST: &str = "Fastest Grand Champion";
        /// `boards.fastSub`.
        pub const FAST_SUB: &str = "Fewest days from first bout to the title.";
        /// `boards.fastNone`.
        pub const FAST_NONE: &str = "No Grand Champion yet.";
        /// `boards.pvp`.
        pub const PVP: &str = "Season rating";
        /// `boards.pvpSub`.
        pub const PVP_SUB: &str = "Rated bouts between players.";
        /// `boards.pvpNone`.
        pub const PVP_NONE: &str = "Player bouts are online only.";
        /// `boards.team`.
        pub const TEAM: &str = "Banners";
        /// `boards.teamSub`.
        pub const TEAM_SUB: &str = "Points by season. The winner wears the laurel.";
    }
    /// `window.cols`.
    pub mod cols {
        /// `cols.pve`.
        pub const PVE: [&str; 3] = ["Title", "Tier", "Record"];
        /// `cols.fast`.
        pub const FAST: [&str; 2] = ["Days", "Season"];
        /// `cols.pvp`.
        pub const PVP: [&str; 2] = ["Rating", "Record"];
        /// `cols.team`.
        pub const TEAM: [&str; 4] = ["Red", "Blue", "Result", "You"];
    }
    /// `window.rank`.
    pub const RANK: &str = "Rank";
    /// `window.name`.
    pub const NAME: &str = "Fighter";
    /// `window.season`.
    pub const SEASON: &str = "Season";
    /// `window.stat`.
    pub mod stat {
        /// `stat.wins`.
        pub const WINS: &str = "Won";
        /// `stat.losses`.
        pub const LOSSES: &str = "Lost";
        /// `stat.share`.
        pub const SHARE: &str = "Win rate";
        /// `stat.yields`.
        pub const YIELDS: &str = "Yielded";
        /// `stat.falls`.
        pub const FALLS: &str = "Fell";
        /// `stat.ringouts`.
        pub const RINGOUTS: &str = "Ring-outs";
        /// `stat.streak`.
        pub const STREAK: &str = "Streak";
        /// `stat.best`.
        pub const BEST: &str = "Best streak";
        /// `stat.purses`.
        pub const PURSES: &str = "Purses";
        /// `stat.champions`.
        pub const CHAMPIONS: &str = "Champions beaten";
    }
    /// `window.lastBouts`.
    pub const LAST_BOUTS: &str = "Last 20 bouts";
    /// `window.noBouts`.
    pub const NO_BOUTS: &str = "No bouts yet.";
    /// `window.wagersHead`.
    pub const WAGERS_HEAD: &str = "Your bets";
    /// `window.noWagers`.
    pub const NO_WAGERS: &str = "No bets placed.";
    /// `window.wonWord`.
    pub const WON_WORD: &str = "Won";
    /// `window.lostWord`.
    pub const LOST_WORD: &str = "Lost";
    /// `window.drew`.
    pub const DREW: &str = "Draw";
    /// `window.how` by how a bout ended.
    pub fn how(k: &str) -> Option<&'static str> {
        Some(match k {
            "yield" => "by yield",
            "fall" => "by knockdown",
            "ringout" => "by ring-out",
            "judges" => "by decision",
            "draw" => "time ran out",
            _ => return None,
        })
    }
    /// `window.pointsWord`.
    pub fn points_word(n: i64) -> String {
        format!("+{n} for the banner")
    }
    /// `window.rules`: each section's head and lines.
    pub const RULES: [(&str, &[&str]); 5] = [
        (
            "The bouts",
            &[
                "Bouts are fought in the colosseum before the crowd.",
                "Nobody dies here. A beaten fighter is left barely alive.",
                "A bout ends when a fighter yields, falls or leaves the ring.",
                "Badly hurt? Sheathe your weapon to yield.",
                "After three minutes, the judges decide by damage dealt.",
                "No doors, rest or travel during a bout. Healers come after.",
            ],
        ),
        (
            "The ladder",
            &[
                "Ten ranks of three bouts each. Win all three to face that rank's champion.",
                "Defeat the champion to move up and earn a title. Lose, and you begin the rank again.",
                "Tier champions fight as elites. Watch for the marks of their heavy blows.",
                "No potions on the sand, and no Levitate, Invisibility, Chameleon, Shadow or Calm.",
                "At the ninth rank you fight two at once. The tenth rank is the Grand Melee.",
                "Defeat the champion of the tenth rank to become Grand Champion.",
                "The Pit Master in the undercroft will spar with you for practice.",
                "Your last three ladder bouts are saved. Replay them from the Herald or Records.",
                "Replays pay nothing and count for nothing. Leave by the gates any time.",
            ],
        ),
        (
            "The banners",
            &[
                "Join the Red or Blue Banner at its recruiter by the gate. It is free.",
                "Each win scores: 1 for a bout, 3 for a rank's champion, 10 for the Grand Champion.",
                "You can quit any time, but must wait a season to join the other banner.",
                "A season lasts a year. The banner with the most points wears the laurel.",
                "The crowd favors laurel wearers all next season.",
            ],
        ),
        (
            "Purses and the crowd",
            &[
                "A win pays 50 gold in the Pit, up to 10,000 for Grand Champion.",
                "The crowd's darling earns up to 50% more. Its villain loses up to 25%.",
                "The crowd loves blood and comebacks. It hates stalling, running and early yields.",
            ],
        ),
        (
            "Exhibitions and bets",
            &[
                "An exhibition runs every hour from 08:00 to 21:00, Red against Blue.",
                "Watch from the street or the stands. Do not strike the fighters.",
                "The bookmaker by the gate takes bets of 10 to 1000 gold until the fight starts.",
                "A win pays his odds. A draw returns your stake.",
                "Leave after the bout starts and he keeps your stake. No bets on heavy favorites.",
                "Collect your winnings at his stall. He only pays in person.",
            ],
        ),
    ];
}

/// `ARENA_TEXT.online`: the arena online.
pub mod online {
    /// `online.seasonLine`.
    pub fn season_line(n: i64, day: i64) -> String {
        format!("Season {n}, day {day} of 56")
    }
    /// `online.seasonShort`.
    pub fn season_short(n: i64) -> String {
        format!("Season {n}")
    }
    /// `online.ratingChip`.
    pub fn rating_chip(r: &str) -> String {
        format!("Rating {r}")
    }
    /// `online.championTitle`.
    pub const CHAMPION_TITLE: &str = "Arena Champion";
    /// `online.rankChip`.
    pub fn rank_chip(n: &str) -> String {
        format!("#{n} this season")
    }
    /// `online.liveTitle`.
    pub const LIVE_TITLE: &str = "Live bouts";
    /// `online.liveLine`.
    pub fn live_line(n: i64) -> String {
        format!("{n} bout{} on now.", if n == 1 { "" } else { "s" })
    }
    /// `online.noLive`.
    pub const NO_LIVE: &str = "No bouts on right now.";
    /// `online.liveLadder`.
    pub fn live_ladder(tier: &str) -> String {
        format!("Ladder bout: {tier}")
    }
    /// `online.livePlayers`.
    pub const LIVE_PLAYERS: &str = "Rated bout";
    /// `online.liveExhibition`.
    pub fn live_exhibition(tier: &str) -> String {
        format!("Exhibition: {tier}")
    }
    /// `online.watching`.
    pub fn watching(n: &str) -> String {
        format!("{n} watching")
    }
    /// `online.challengeTitle`.
    pub const CHALLENGE_TITLE: &str = "Challenge";
    /// `online.queueState` by state.
    pub fn queue_state(k: &str) -> Option<&'static str> {
        Some(match k {
            "idle" => "Rated",
            "queued" => "Searching",
            "offer" => "Match found",
            "going" => "Starting",
            "off" => "Offline",
            _ => return None,
        })
    }
    /// `online.findMatch`.
    pub const FIND_MATCH: &str = "Find match";
    /// `online.leaveQueue`.
    pub const LEAVE_QUEUE: &str = "Leave queue";
    /// `online.accept`.
    pub const ACCEPT: &str = "Accept";
    /// `online.decline`.
    pub const DECLINE: &str = "Decline";
    /// `online.challengeLine`.
    pub const CHALLENGE_LINE: &str = "Fight a player near your rating.";
    /// `online.queuedLine`.
    pub fn queued_line(band: &str, n: &str) -> String {
        format!("Searching within {band} of your rating. {n} in queue.")
    }
    /// `online.offerLine`.
    pub fn offer_line(name: &str, rating: &str) -> String {
        format!("Match found: {name} (rating {rating}).")
    }
    /// `online.offerClock`.
    pub fn offer_clock(s: i64) -> String {
        if s > 0 {
            format!("Accept within {s} second{}.", if s == 1 { "" } else { "s" })
        } else {
            "The offer expired.".into()
        }
    }
    /// `online.goingLine`.
    pub fn going_line(name: &str) -> String {
        format!("Get ready! {name} is on the way.")
    }
    /// `online.ratingLine`.
    pub fn rating_line(r: &str, w: &str, l: &str) -> String {
        format!("Your rating: {r} ({w} won, {l} lost).")
    }
    /// `online.whyOffline`.
    pub const WHY_OFFLINE: &str = "Online only";
    /// `online.hallWait`.
    pub const HALL_WAIT: &str = "Not ready yet. Try again.";
    /// `online.whyGuest`.
    pub const WHY_GUEST: &str = "Registered accounts only";
    /// `online.whyBusy`.
    pub const WHY_BUSY: &str = "You are in a bout";
    /// `online.whyQueued`.
    pub const WHY_QUEUED: &str = "You are in the queue";
    /// `online.casualMatch`.
    pub const CASUAL_MATCH: &str = "Casual bout";
    /// `online.casualLine`.
    pub const CASUAL_LINE: &str = "Casual bouts are for fun. Nothing counts.";
    /// `online.casualQueued`.
    pub fn casual_queued(n: &str) -> String {
        format!("Searching for a casual bout. {n} in queue.")
    }
    /// `online.casualOffer`.
    pub const CASUAL_OFFER: &str = "A casual bout. Nothing counts.";
    /// `online.casualEnd`.
    pub const CASUAL_END: &str = "Casual bout over. Nothing was counted.";
    /// `online.liveCasual`.
    pub const LIVE_CASUAL: &str = "Casual bout";
    /// `online.privTitle`.
    pub const PRIV_TITLE: &str = "Private session";
    /// `online.privTitleIn`.
    pub fn priv_title_in(code: &str) -> String {
        format!("Private session {code}")
    }
    /// `online.privState` by state.
    pub fn priv_state(k: &str) -> Option<&'static str> {
        Some(match k {
            "none" => "Host or join",
            "host" => "Hosting",
            "member" => "Watching",
            "fighter" => "Fighting",
            _ => return None,
        })
    }
    /// `online.privLine`.
    pub const PRIV_LINE: &str = "Host a session and pick who fights. Nothing counts.";
    /// `online.privHost`.
    pub const PRIV_HOST: &str = "Host";
    /// `online.privJoin`.
    pub const PRIV_JOIN: &str = "Join";
    /// `online.privCodeLabel`.
    pub const PRIV_CODE_LABEL: &str = "Session code";
    /// `online.privCodeHint`.
    pub const PRIV_CODE_HINT: &str = "6-letter code";
    /// `online.privBadCode`.
    pub const PRIV_BAD_CODE: &str = "Enter the 6-letter code.";
    /// `online.privHostGuest`.
    pub const PRIV_HOST_GUEST: &str = "Registered accounts only";
    /// `online.privIn`.
    pub const PRIV_IN: &str = "In a private session";
    /// `online.privShare`.
    pub fn priv_share(code: &str) -> String {
        format!("Share this code: {code}")
    }
    /// `online.privWaitHost`.
    pub const PRIV_WAIT_HOST: &str = "Waiting for the host.";
    /// `online.privPicks` (a blank pick: "not picked").
    pub fn priv_picks(red: &str, blue: &str) -> String {
        let p = |s: &str| if s.is_empty() { "not picked".to_string() } else { s.to_string() };
        format!("Next: {} (Red) vs {} (Blue).", p(red), p(blue))
    }
    /// `online.privOn`.
    pub fn priv_on(red: &str, blue: &str) -> String {
        format!("Now fighting: {red} (Red) vs {blue} (Blue).")
    }
    /// `online.privMembers`.
    pub fn priv_members(n: i64) -> String {
        format!("{n} in session")
    }
    /// `online.privRole` by role.
    pub fn priv_role(k: &str) -> Option<&'static str> {
        Some(match k {
            "host" => "Host",
            "red" => "Red",
            "blue" => "Blue",
            "guest" => "Guest",
            "away" => "Away",
            "you" => "You",
            _ => return None,
        })
    }
    /// `online.privMakeRed`.
    pub const PRIV_MAKE_RED: &str = "Make Red";
    /// `online.privMakeBlue`.
    pub const PRIV_MAKE_BLUE: &str = "Make Blue";
    /// `online.privIsRed`.
    pub const PRIV_IS_RED: &str = "Already Red";
    /// `online.privIsBlue`.
    pub const PRIV_IS_BLUE: &str = "Already Blue";
    /// `online.privAwayWhy`.
    pub const PRIV_AWAY_WHY: &str = "Not here";
    /// `online.privGuestWhy`.
    pub const PRIV_GUEST_WHY: &str = "Guests cannot fight";
    /// `online.privHasResult`.
    pub const PRIV_HAS_RESULT: &str = "Bout already decided";
    /// `online.privLock`.
    pub const PRIV_LOCK: &str = "Lock session";
    /// `online.privUnlock`.
    pub const PRIV_UNLOCK: &str = "Unlock session";
    /// `online.privLocked`.
    pub const PRIV_LOCKED: &str = "Locked. Nobody new can join.";
    /// `online.privRejoin`.
    pub fn priv_rejoin(code: &str) -> String {
        format!("Rejoin {code}")
    }
    /// `online.privQueued`.
    pub const PRIV_QUEUED: &str = "Leave the queue first";
    /// `online.privRemove`.
    pub const PRIV_REMOVE: &str = "Remove";
    /// `online.privStart`.
    pub const PRIV_START: &str = "Start bout";
    /// `online.privVoid`.
    pub const PRIV_VOID: &str = "Cancel bout";
    /// `online.privClose`.
    pub const PRIV_CLOSE: &str = "Close session";
    /// `online.privLeave`.
    pub const PRIV_LEAVE: &str = "Leave";
    /// `online.privNoPicks`.
    pub const PRIV_NO_PICKS: &str = "Pick Red and Blue first";
    /// `online.privBoutOn`.
    pub const PRIV_BOUT_ON: &str = "Bout in progress";
    /// `online.privNoBout`.
    pub const PRIV_NO_BOUT: &str = "No bout running";
    /// `online.privResults`.
    pub const PRIV_RESULTS: &str = "Recent results";
    /// `online.privResult`: `winner` 0 Red, 1 Blue, anything else a draw.
    pub fn priv_result(red: &str, blue: &str, winner: Option<i64>, how: &str) -> String {
        let by = match how {
            "yield" => "by yield",
            "fall" => "by knockdown",
            "ringout" => "by ring-out",
            "judges" => "by decision",
            "forfeit" => "by forfeit",
            _ => "",
        };
        let by = if by.is_empty() { String::new() } else { format!(" {by}") };
        match winner {
            Some(0) => format!("{red} (Red) beat {blue} (Blue){by}"),
            Some(1) => format!("{blue} (Blue) beat {red} (Red){by}"),
            _ => format!("{red} (Red) and {blue} (Blue) drew"),
        }
    }
    /// `online.privEntering`.
    pub fn priv_entering(code: &str) -> String {
        format!("Joining session {code}.")
    }
    /// `online.privOutdoors`.
    pub const PRIV_OUTDOORS: &str = "Go outside first, then try again.";
    /// `online.privToSand`.
    pub const PRIV_TO_SAND: &str = "The host picked you to fight!";
    /// `online.privToStands`.
    pub const PRIV_TO_STANDS: &str = "Back to the stands.";
    /// `online.privHereHost`.
    pub fn priv_here_host(code: &str) -> String {
        format!("Session {code} is open. Share the code to invite players.")
    }
    /// `online.privHereJoined`.
    pub fn priv_here_joined(code: &str, n: i64) -> String {
        let with = if n > 0 { format!(" with {n} other{}", if n == 1 { "" } else { "s" }) } else { String::new() };
        format!("Joined session {code}{with}. The host picks who fights.")
    }
    /// `online.privSignIn`.
    pub const PRIV_SIGN_IN: &str = "Sign in and go online to host or join.";
    /// `online.ladderOnline`.
    pub const LADDER_ONLINE: &str = "Your ladder is saved to your account.";
    /// `online.pveSub`.
    pub const PVE_SUB: &str = "Furthest up the ladder.";
    /// `online.fastSub`.
    pub const FAST_SUB: &str = "Fewest days from first bout to the title.";
    /// `online.pvpSub`.
    pub const PVP_SUB: &str = "Rated bouts between players this season.";
    /// `online.pvpNone`.
    pub const PVP_NONE: &str = "No rated bouts yet this season.";
    /// `online.teamSub`.
    pub const TEAM_SUB: &str = "This season and last. The winner wears the laurel.";
    /// `online.champion`.
    pub fn champion(name: &str) -> String {
        format!("{name} is this season's #1 and wears the laurel.")
    }
    /// `online.noChampion`.
    pub const NO_CHAMPION: &str = "No champion yet. It takes 3 rated bouts and the top spot.";
    /// `online.pvpCells` (`d` 0: no draws said).
    pub fn pvp_cells(w: &str, l: &str, d: &str) -> String {
        if d.is_empty() || d == "0" {
            format!("{w}-{l}")
        } else {
            format!("{w}-{l}-{d}")
        }
    }
    /// `online.reached`.
    pub fn reached(n: i64) -> String {
        format!("Bout {n} of 40")
    }
    /// `online.pvpWon`.
    pub fn pvp_won(d: i64, r: i64) -> String {
        format!("Victory! Your rating is now {r} (+{d}).")
    }
    /// `online.pvpLost`.
    pub fn pvp_lost(d: i64, r: i64) -> String {
        format!("Defeat. Your rating is now {r} (-{d}).")
    }
    /// `online.pvpDraw`.
    pub fn pvp_draw(r: i64) -> String {
        format!("Draw. Your rating stays at {r}.")
    }
    /// `online.unrated`.
    pub const UNRATED: &str = "Not rated. You have fought this player too often.";
    /// `online.ladderKept`.
    pub const LADDER_KEPT: &str = "Bout saved to your record.";
    /// `online.grand`.
    pub const GRAND: &str = "You are the Grand Champion of the Arena!";
    /// `online.order`.
    pub const ORDER: &str = "This win was not your next ladder bout, so it does not count.";
    /// `online.reused`.
    pub const REUSED: &str = "This bout was already recorded, so it does not count.";
    /// `online.forfeit`.
    pub const FORFEIT: &str = "You started another ladder bout before this one was recorded, so it counts as a loss.";
    /// `online.ticketFail`.
    pub const TICKET_FAIL: &str = "The Herald could not enter your bout. Try again in a moment.";
    /// `online.stillRecording`.
    pub const STILL_RECORDING: &str = "Your last ladder bout is still being recorded. Try again in a moment.";
    /// `online.guestLadder`.
    pub const GUEST_LADDER: &str = "Register this account to climb the ladder online.";
    /// `online.guest`.
    pub const GUEST: &str = "Register your account to keep your bouts.";
    /// `online.points`.
    pub fn points(n: i64, b: &str) -> String {
        format!("+{n} for {b}.")
    }
    /// `online.watchingLine`.
    pub fn watching_line(a: &str, b: &str) -> String {
        format!("Watching {a} vs {b}.")
    }
    /// `online.cheer`.
    pub const CHEER: &str = "Cheer";
    /// `online.boo`.
    pub const BOO: &str = "Boo";
    /// `online.cheerKey`.
    pub const CHEER_KEY: &str = "+";
    /// `online.booKey`.
    pub const BOO_KEY: &str = "-";
    /// `online.seatsFull`.
    pub const SEATS_FULL: &str = "The stands are full.";
    /// `online.boutOver`.
    pub const BOUT_OVER: &str = "That bout is over.";
    /// `online.hallTheirs`.
    pub const HALL_THEIRS: &str = "Grand Champions, newest first:";
    /// `online.hallTheir`.
    pub fn hall_their(name: &str) -> String {
        format!("{name}, Grand Champion of the Arena.")
    }
    /// `online.hallTheirAt`.
    pub fn hall_their_at(name: &str, season: i64) -> String {
        format!("Season {season} - {name}, Grand Champion of the Arena.")
    }
    /// `online.climbWait`.
    pub const CLIMB_WAIT: &str = "Still loading. Try again in a moment.";
    /// `online.rollWait`.
    pub const ROLL_WAIT: &str = "The names are not in yet. Ask me again soon.";
    /// `online.noServer`.
    pub const NO_SERVER: &str = "The server cannot be reached. The arena opens again once you are back online.";
    /// `online.guestBanner`.
    pub const GUEST_BANNER: &str = "Only registered accounts can join a banner.";
    /// `online.recordsOnline`.
    pub const RECORDS_ONLINE: &str = "Your record is saved to your account.";
    /// `online.noBouts`.
    pub const NO_BOUTS: &str = "No bouts on record yet.";
    /// `online.noRecent`.
    pub const NO_RECENT: &str = "Your recent bouts are still loading.";
    /// `online.boutWhen`.
    pub fn bout_when(season: i64, day: i64) -> String {
        format!("Season {season}, day {day}")
    }
    /// `online.ratingMove`.
    pub fn rating_move(r: &str, d: f64) -> String {
        format!("rating {r} ({}{})", if d > 0.0 { "+" } else { "" }, super::num_str(d))
    }
    /// `online.unratedShort`.
    pub const UNRATED_SHORT: &str = "not rated";
    /// `online.stat`.
    pub mod stat {
        /// `stat.pveWins`.
        pub const PVE_WINS: &str = "Ladder wins";
        /// `stat.pveLosses`.
        pub const PVE_LOSSES: &str = "Ladder losses";
        /// `stat.pvpWins`.
        pub const PVP_WINS: &str = "Rated wins";
        /// `stat.pvpLosses`.
        pub const PVP_LOSSES: &str = "Rated losses";
        /// `stat.pvpDraws`.
        pub const PVP_DRAWS: &str = "Rated draws";
        /// `stat.rating`.
        pub const RATING: &str = "Season rating";
    }
    /// `online.how.forfeit`.
    pub const HOW_FORFEIT: &str = "by forfeit";
    /// `online.rules.head`.
    pub const RULES_HEAD: &str = "Online";
    /// `online.rules.lines`.
    pub const RULES_LINES: [&str; 6] = [
        "Online, your ladder is saved to your account.",
        "Find match pairs you with a player near your rating.",
        "Rated bouts change your rating. A season lasts eight weeks.",
        "The season's #1 wears the laurel and is called Arena Champion.",
        "Once you are Grand Champion, the title is yours for good.",
        "Up to sixty players can watch a bout from the stands.",
    ];
}
