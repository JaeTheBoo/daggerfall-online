//! src/scenes/instanceDoor.js at a player's door: `atDoor` asks `choose` where the instance law offers a choice
//! (dfo_sysa::instance_places::instance_offer), else enters the public room. Its feeds are the relay's word that it
//! keeps instances (INSTANCE_RELAY_MIN), the party's members and their poses' `ins`, and the account playing.
//! CLIENT-DECIDES: none; the relay admits or refuses an instance room (INSTANCE_DOOR_WORD).

use dfo_sysa::instance_places::{instance_of, instance_offer, partner_instances, OfferAsk, Partner};
use dfo_ui_systems::scene_doors::{instance_choice, instance_pick, InstanceRow};
use serde_json::{json, Value};
use sha2::{Digest, Sha256};

/// The keyed box's host.
pub const SCREEN: &str = "instance-door";
/// net/instanceRoom.js INSTANCE_OWNER_HEX.
const OWNER_HEX: usize = 16;

/// What the door reads of the world, set by the client each tick.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Feed {
    pub online: bool,
    /// The relay keeps instances (relaySupportsInstances).
    pub instance_ok: bool,
    /// The account playing.
    pub account: Option<String>,
    /// The party's members as the hub tells them (`{ acct, name, online, p }`).
    pub members: Vec<Value>,
}

/// A place's door as the instance law keys it (buildingSite, dungeonSite).
#[derive(Clone, Debug, PartialEq)]
pub struct Site {
    /// The public room an instance stands beside (siteBase), None for a place no room keys.
    pub base: Option<String>,
    /// A player's home, whose room is its owner's.
    pub home: bool,
    pub name: String,
}

impl Site {
    /// buildingSite: a building's room in its town (`interior:m{mapId}.{key}`, its layout's tag past it).
    pub fn building(room: Option<String>, home: bool) -> Site {
        Site { base: room, home, name: String::new() }
    }
    /// dungeonSite: the dungeon whole (`dungeon:m{mapId}`).
    pub fn dungeon(map_id: u32, name: &str) -> Site {
        Site { base: (map_id > 0).then(|| format!("dungeon:m{map_id}")), home: false, name: name.into() }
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

/// instanceOwnerOf: the owner's digest of an account.
pub fn owner_of(account: &str) -> Option<String> {
    let id = (4..=64).contains(&account.len())
        && account.bytes().all(|b| b.is_ascii_alphanumeric() || b == b'_' || b == b'-');
    id.then(|| {
        let d = Sha256::digest(format!("instance:account:{account}").as_bytes());
        d.iter().take(OWNER_HEX / 2).map(|b| format!("{b:02x}")).collect()
    })
}

/// The door's state: the room the relay last joined me to (WIPE-RETURN), and a choice standing.
#[derive(Default)]
pub struct InstanceDoor {
    pub feed: Feed,
    stood: Option<String>,
    asking: Option<(Site, Vec<Partner>)>,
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

    /// atDoor: the choice where the law offers one, else the public room.
    // shortcut: the client holds no quest machine, the Hold's epoch nor a guild castle, so only a partner's room is
    // ever offered beside the public one
    pub fn at_door(&mut self, site: Site) -> AtDoor {
        let ok = self.can(&site);
        let partners = if ok { self.partners(&site) } else { Vec::new() };
        let ask =
            OfferAsk { online: self.feed.online, instance_ok: ok, partners: partners.clone(), ..Default::default() };
        let Some(rows) = instance_offer(&ask) else { return AtDoor::Go(None) };
        let w = instance_choice(&site.name, false, false, &rows_of(&rows));
        self.asking = Some((site, partners));
        let options = w.options.into_iter().map(|o| (o.code, o.label)).collect();
        AtDoor::Ask(crate::hosts::windows::HostBox { screen: SCREEN, lines: w.lines, options })
    }

    /// The choice answered: Some(entry) to go in (None: the public room), or None for Leave.
    pub fn picked(&mut self, code: &str) -> Option<Option<String>> {
        let (site, partners) = self.asking.take()?;
        let ask = OfferAsk { online: true, instance_ok: true, partners: partners.clone(), ..Default::default() };
        let rows = instance_offer(&ask)?;
        let shown = rows_of(&rows);
        let picked = instance_pick(&shown, code)?;
        let i = shown.iter().position(|r| std::ptr::eq(r, picked))?;
        match rows[i]["kind"].as_str()? {
            "public" => Some(None),
            "join" => {
                let (owner, epoch) = (rows[i]["owner"].as_str()?, rows[i]["epoch"].as_str()?);
                Some(Some(format!("{}.i{owner}.{epoch}", site.base?)))
            }
            _ => None,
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
        };
        let mut d = InstanceDoor { feed, ..Default::default() };
        let AtDoor::Ask(b) = d.at_door(Site::building(Some(base.into()), false)) else { panic!("a choice") };
        assert_eq!(b.options[1].1, "2 - Bo's instance");
        assert_eq!(d.picked("Digit2"), Some(Some(ins.clone())));
        d.at_door(Site::building(Some(base.into()), false));
        assert_eq!(d.picked("Digit1"), Some(None), "the public room");
        d.at_door(Site::building(Some(base.into()), false));
        assert_eq!(d.picked("Escape"), None, "Leave");
        assert_eq!(d.at_door(Site::building(Some(base.into()), true)), AtDoor::Go(None), "a home keeps none");
        d.feed.instance_ok = false;
        assert_eq!(d.at_door(Site::building(Some(base.into()), false)), AtDoor::Go(None));
    }
}
