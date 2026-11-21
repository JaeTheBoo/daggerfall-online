//! src/scenes/instanceDoor.js at a player's door: `atDoor` asks `choose` where the instance law offers a choice
//! (dfo_sysa::instance_places::instance_offer), else takes entryFor's room. Its feeds are the relay's word that it
//! keeps instances (INSTANCE_RELAY_MIN), the party's members and their poses' `ins`, the account and character
//! playing, and the quest machine's running quests (the quest's place and its kept epoch).
//! CLIENT-DECIDES: none; the relay admits or refuses an instance room (INSTANCE_DOOR_WORD).

use dfo_sysa::instance_places::{
    instance_of, instance_offer, opener_quest_of, partner_instances, site_types, OfferAsk, Partner,
};
use dfo_ui_systems::scene_doors::{instance_choice, instance_pick, instance_text, InstanceRow};
use serde_json::{json, Value};
use sha2::{Digest, Sha256};

/// The keyed box's host.
pub const SCREEN: &str = "instance-door";
/// net/instanceRoom.js INSTANCE_OWNER_HEX and INSTANCE_EPOCH_HEX.
const OWNER_HEX: usize = 16;
const EPOCH_HEX: usize = 8;

/// What the door reads of the world, set by the client each tick.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Feed {
    pub online: bool,
    /// The relay keeps instances (relaySupportsInstances).
    pub instance_ok: bool,
    /// The account and the character playing.
    pub account: Option<String>,
    pub character: Option<String>,
    /// The party's members as the hub tells them (`{ acct, name, online, p }`).
    pub members: Vec<Value>,
    /// The running quests as instancePlaces.js reads them (`{ uid, questComplete, questTombstoned, shelvedAt,
    /// instanceEpoch, resources: [{ isPlace, siteDetails: { siteType, mapId, buildingKey } }] }`).
    pub quests: Vec<Value>,
    /// My guild as the service answered it (`accountGuilds.mine`'s `guild`: its id and castles), and whether the
    /// relay admits a guild's instance (relaySupportsGuildInstances).
    pub guild: Option<Value>,
    pub guild_ok: bool,
}

/// A place's door as the instance law keys it (buildingSite, dungeonSite).
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Site {
    /// The public room an instance stands beside (siteBase), None for a place no room keys.
    pub base: Option<String>,
    /// A player's home, whose room is its owner's.
    pub home: bool,
    pub name: String,
    pub site_type: f64,
    pub map_id: u32,
    pub building_key: u32,
    /// Privateer's Hold (isPrivateersHold).
    pub is_hold: bool,
}

impl Site {
    /// buildingSite: a building's room in its town (`interior:m{mapId}.{key}`, its layout's tag past it).
    pub fn building(room: Option<String>, home: bool, map_id: u32, building_key: u32) -> Site {
        Site { base: room, home, site_type: site_types::BUILDING, map_id, building_key, ..Default::default() }
    }
    /// dungeonSite: the dungeon whole (`dungeon:m{mapId}`).
    pub fn dungeon(map_id: u32, name: &str) -> Site {
        Site {
            base: (map_id > 0).then(|| format!("dungeon:m{map_id}")),
            name: name.into(),
            site_type: site_types::DUNGEON,
            map_id,
            is_hold: map_id == dfo_sysb::sw::start_dungeon::PRIVATEERS_HOLD_MAP_ID,
            ..Default::default()
        }
    }
    fn value(&self) -> Value {
        json!({ "siteType": self.site_type, "mapId": self.map_id, "buildingKey": self.building_key })
    }
}

/// What a door does: in at once, or a choice stood.
#[derive(Clone, Debug, PartialEq)]
pub enum AtDoor {
    /// `go(entry)`: the room to join in place of the public one (None: the public room).
    Go(Option<String>),
    /// The choice's box.
    Ask(crate::hosts::windows::HostBox),
}

fn digest(s: &str, bytes: usize) -> String {
    Sha256::digest(s.as_bytes()).iter().take(bytes).map(|b| format!("{b:02x}")).collect()
}
fn identity(v: &str) -> bool {
    (4..=64).contains(&v.len()) && v.bytes().all(|b| b.is_ascii_alphanumeric() || b == b'_' || b == b'-')
}

/// instanceOwnerOf: the owner's digest of an account.
pub fn owner_of(account: &str) -> Option<String> {
    identity(account).then(|| digest(&format!("instance:account:{account}"), OWNER_HEX / 2))
}

/// holdEpochOf: the epoch of a character's instance of Privateer's Hold.
pub fn hold_epoch_of(character: &str) -> Option<String> {
    identity(character).then(|| digest(&format!("instance:epoch:{character}:hold"), EPOCH_HEX / 2))
}

/// instanceGuildOwnerOf: the owner's digest of a guild (its own hash domain).
pub fn guild_owner_of(guild: &str) -> Option<String> {
    identity(guild).then(|| digest(&format!("instance:guild:{guild}"), OWNER_HEX / 2))
}

/// A fresh epoch (questInstanceEpoch's `random`): eight lowercase hex.
fn fresh_epoch() -> String {
    let n = std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).map_or(0, |d| d.as_nanos());
    digest(&format!("epoch:{n}"), EPOCH_HEX / 2)
}

/// The door's state: the room the relay last joined me to (WIPE-RETURN), a choice standing, and the epochs it minted
/// for quests (their `instanceEpoch`, which the client writes back to the quest machine).
#[derive(Default)]
pub struct InstanceDoor {
    pub feed: Feed,
    stood: Option<String>,
    asking: Option<(Site, Vec<Value>)>,
    pub minted: Vec<(u64, String)>,
    pub says: Vec<String>,
}

impl InstanceDoor {
    /// keepsNone's inverse and `can`: instances may be had here.
    fn can(&self, site: &Site) -> bool {
        self.feed.online && self.feed.instance_ok && site.base.is_some() && !site.home
    }

    /// poseWord's keeping: the instance room the relay joined me to, kept past its leave.
    pub fn joined(&mut self, room: &str) {
        if instance_of(Some(&json!(room))).is_some() {
            self.stood = Some(room.to_string());
        }
    }

    fn partners(&self, site: &Site) -> Vec<Partner> {
        let stood = instance_of(self.stood.as_ref().map(|s| json!(s)).as_ref());
        partner_instances(&self.feed.members, site.base.as_deref(), owner_of, stood)
    }

    fn opener(&self, site: &Site) -> Option<usize> {
        opener_quest_of(&self.feed.quests, &site.value())
    }

    /// questHere: a running quest of mine names this place (the Hold is no quest's).
    // shortcut: the line's remains (HEIR-WHOLE) are not fed to the client
    fn quest_here(&self, site: &Site) -> bool {
        !site.is_hold && self.opener(site).is_some()
    }

    /// mine: my owner and the epoch of the quest that names the place (minted the first time), or the Hold's.
    fn mine(&mut self, site: &Site) -> Option<(String, String)> {
        let owner = owner_of(self.feed.account.as_deref()?)?;
        let epoch = if site.is_hold {
            hold_epoch_of(self.feed.character.as_deref()?)?
        } else {
            let i = self.opener(site)?;
            let q = &mut self.feed.quests[i];
            let had = q["instanceEpoch"].as_str().filter(|e| e.len() == EPOCH_HEX).map(str::to_string);
            match had {
                Some(e) => e,
                None => {
                    let e = fresh_epoch();
                    q["instanceEpoch"] = json!(e);
                    self.minted.push((q["uid"].as_u64().unwrap_or(0), e.clone()));
                    e
                }
            }
        };
        Some((owner, epoch))
    }

    /// castleHere: my guild's castle at a dungeon's site (seatHallHost.js castleAt), as the door keys it.
    fn castle_here(&self, site: &Site) -> Option<(String, String)> {
        if site.site_type != site_types::DUNGEON || !self.feed.guild_ok {
            return None;
        }
        let c = crate::hosts::combat::social::castle_at(self.feed.guild.as_ref(), &json!(site.map_id))?;
        let owner = guild_owner_of(c["guild"].as_str()?)?;
        let epoch = match &c["epoch"] {
            Value::String(e) => e.clone(),
            Value::Null => return None,
            e => e.to_string(),
        };
        Some((owner, epoch))
    }

    fn room(site: &Site, owner: &str, epoch: &str) -> Option<String> {
        Some(format!("{}.i{owner}.{epoch}", site.base.as_ref()?))
    }

    /// entryFor with nothing recorded: a quest's place its instance (a partner's first, else mine), the Hold mine,
    /// anywhere else the public room.
    fn entry_for(&mut self, site: &Site) -> Option<String> {
        if !self.feed.online || (!self.quest_here(site) && !site.is_hold) || !self.can(site) {
            return None;
        }
        if let Some(p) = self.partners(site).into_iter().next() {
            return Self::room(site, &p.owner, &p.epoch);
        }
        let (o, e) = self.mine(site)?;
        Self::room(site, &o, &e)
    }

    /// atDoor: the choice where the law offers one, else entryFor's room.
    // shortcut: a dungeon's re-laid size (relaidOnline) and a province start's lair are not read: neither is set
    pub fn at_door(&mut self, site: Site) -> AtDoor {
        let ok = self.can(&site);
        let ask = OfferAsk {
            online: self.feed.online,
            instance_ok: ok,
            is_hold: site.is_hold,
            quest_here: self.quest_here(&site),
            partners: if ok { self.partners(&site) } else { Vec::new() },
            castle: if ok { self.castle_here(&site) } else { None },
            ..Default::default()
        };
        let Some(rows) = instance_offer(&ask) else { return AtDoor::Go(self.entry_for(&site)) };
        let w = instance_choice(&site.name, site.is_hold, false, &rows_of(&rows));
        self.asking = Some((site, rows));
        let options = w.options.into_iter().map(|o| (o.code, o.label)).collect();
        AtDoor::Ask(crate::hosts::windows::HostBox { screen: SCREEN, lines: w.lines, options })
    }

    /// The choice answered: Some(entry) to go in (None: the public room), or None for Leave.
    pub fn picked(&mut self, code: &str) -> Option<Option<String>> {
        let (site, rows) = self.asking.take()?;
        let shown = rows_of(&rows);
        let picked = instance_pick(&shown, code)?;
        let i = shown.iter().position(|r| std::ptr::eq(r, picked))?;
        let row = &rows[i];
        match row["kind"].as_str()? {
            "public" => Some(None),
            "mine" => match self.mine(&site) {
                Some((o, e)) => Some(Self::room(&site, &o, &e)),
                None => {
                    self.says.push(instance_text::UNAVAILABLE.into());
                    None
                }
            },
            _ => Some(Self::room(&site, row["owner"].as_str()?, row["epoch"].as_str()?)),
        }
    }
}

fn rows_of(rows: &[Value]) -> Vec<InstanceRow> {
    rows.iter()
        .map(|r| match r["kind"].as_str() {
            Some("mine") => InstanceRow::Mine,
            Some("castle") => InstanceRow::Castle,
            Some("join") => InstanceRow::Join(r["name"].as_str().unwrap_or_default().into()),
            _ => InstanceRow::Public,
        })
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_partners_instance_here_is_offered_and_joined() {
        let owner = owner_of("acct-two").expect("an owner");
        assert_eq!(owner.len(), OWNER_HEX);
        let base = "interior:m1500123.77";
        let ins = format!("{base}.i{owner}.0badf00d");
        let feed = Feed {
            online: true,
            instance_ok: true,
            account: Some("acct-one".into()),
            members: vec![json!({ "acct": "acct-two", "name": "Bo", "online": true, "p": { "ins": ins } })],
            ..Default::default()
        };
        let mut d = InstanceDoor { feed, ..Default::default() };
        let AtDoor::Ask(b) = d.at_door(Site::building(Some(base.into()), false, 1_500_123, 77)) else {
            panic!("a choice")
        };
        assert_eq!(b.options[1].1, "2 - Bo's instance");
        assert_eq!(d.picked("Digit2"), Some(Some(ins.clone())));
        d.at_door(Site::building(Some(base.into()), false, 1_500_123, 77));
        assert_eq!(d.picked("Digit1"), Some(None), "the public room");
        d.at_door(Site::building(Some(base.into()), false, 1_500_123, 77));
        assert_eq!(d.picked("Escape"), None, "Leave");
        assert_eq!(
            d.at_door(Site::building(Some(base.into()), true, 1_500_123, 77)),
            AtDoor::Go(None),
            "a home keeps none"
        );
        // a quest that names the building: its instance is mine, minted once and kept
        d.feed.quests = vec![json!({ "uid": 5, "resources": [{ "isPlace": true,
            "siteDetails": { "siteType": 3.0, "mapId": 1_500_123, "buildingKey": 77 } }] })];
        let AtDoor::Ask(b) = d.at_door(Site::building(Some(base.into()), false, 1_500_123, 77)) else { panic!() };
        let mine = b.options.iter().position(|o| o.1.ends_with("Your instance")).expect("a row of mine");
        let room = d.picked(&format!("Digit{}", mine + 1)).flatten().expect("my room");
        let (uid, epoch) = d.minted[0].clone();
        let me = owner_of("acct-one").unwrap();
        assert_eq!((uid, room), (5, format!("{base}.i{me}.{epoch}")));
        // the Hold: no public row, my character's epoch
        d.feed.character = Some("char-one".into());
        let hold = Site::dungeon(dfo_sysb::sw::start_dungeon::PRIVATEERS_HOLD_MAP_ID, "Privateer's Hold");
        let AtDoor::Ask(b) = d.at_door(hold) else { panic!("the Hold asks") };
        assert!(!b.options.iter().any(|o| o.1.ends_with("Public")));
        // my guild's castle at its dungeon: offered where the relay admits a guild's instance
        d.feed.guild = Some(json!({ "id": "guild-one", "castles": [{ "key": 4242, "epoch": "00c0ffee" }] }));
        assert_eq!(d.at_door(Site::dungeon(4242, "Keep")), AtDoor::Go(None), "an older relay offers none");
        d.feed.guild_ok = true;
        let AtDoor::Ask(b) = d.at_door(Site::dungeon(4242, "Keep")) else { panic!("the castle asks") };
        assert_eq!(b.options[1].1, "2 - Your guild's castle");
        let g = guild_owner_of("guild-one").unwrap();
        assert_eq!(d.picked("Digit2"), Some(Some(format!("dungeon:m4242.i{g}.00c0ffee"))));
        d.feed.instance_ok = false;
        assert_eq!(d.at_door(Site::building(Some(base.into()), false, 1_500_123, 77)), AtDoor::Go(None));
    }
}
