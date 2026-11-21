//! A port town's sailors as the crews of the packets that call there (`src/systems/livingWorld/portCrews.js`).
//!
//! A port's packets are every packet of every lane with the port at either end, lane by lane (their keys in order),
//! packet by packet; its sailors, in slot order, are dealt over them, round again. Where a sailor is follows their
//! packet on the shared clock (src/systems/naval/seaLanes.js `packetAt`, another group's): under way, at sea; lying at their own
//! port, at home; lying at the far port, ashore there until her dwell is done.

use dfo_sheet::js::to_int32;

/// A sea lane between two ports (src/systems/naval/seaLanes.js `laneNetwork`'s): its key and its ends' map ids.
#[derive(Clone, Debug, PartialEq)]
pub struct Lane {
    pub key: String,
    pub a: f64,
    pub b: f64,
}

/// A packet: her lane, her place in it, and the lane's count.
#[derive(Clone, Debug, PartialEq)]
pub struct Berth {
    pub lane: Lane,
    pub k: usize,
    pub count: usize,
}

/// A packet as the shared clock has her now (src/systems/naval/seaLanes.js `packetAt`'s): her phase (`dwell` lying at a port), the
/// port she lies at, and her dwell's end in shared seconds.
#[derive(Clone, Debug, PartialEq)]
pub struct PacketNow {
    pub phase: String,
    pub port: Option<f64>,
    pub until: Option<f64>,
}

/// Where a sailor is.
#[derive(Clone, Debug, PartialEq)]
pub enum SailorAt {
    /// Ashore at their own port.
    Home,
    /// Aboard, under way.
    Sea,
    /// Ashore at the far port while their ship lies there, until her dwell's end.
    Abroad { port: Option<f64>, until: Option<f64> },
}

/// A resident with a census slot.
pub trait Slotted {
    fn slot(&self) -> f64;
}

/// JS's `a < b` on two strings: by UTF-16 code units.
fn js_cmp(a: &str, b: &str) -> std::cmp::Ordering {
    a.encode_utf16().cmp(b.encode_utf16())
}

/// `portPackets(lanes, portId, countOf)`: the packets that call at a port, lane by lane, packet by packet.
pub fn port_packets(lanes: &[Lane], port_id: f64, count_of: &dyn Fn(&Lane) -> f64) -> Vec<Berth> {
    let mut sorted: Vec<&Lane> = lanes.iter().collect();
    sorted.sort_by(|p, q| js_cmp(&p.key, &q.key));
    let mut out = Vec::new();
    for lane in sorted {
        if lane.a != port_id && lane.b != port_id {
            continue;
        }
        let n = to_int32(count_of(lane)).max(0) as usize;
        out.extend((0..n).map(|k| Berth { lane: lane.clone(), k, count: n }));
    }
    out
}

/// `berthOf(res, sailors, packets)`: a sailor's packet: the port's sailors in slot order dealt over its packets,
/// round again; `None` when no packet calls or the sailor is not among them.
pub fn berth_of<'p, S: Slotted>(res: &S, sailors: &[S], packets: &'p [Berth]) -> Option<&'p Berth> {
    let mut order: Vec<f64> = sailors.iter().map(Slotted::slot).collect();
    dfo_js::sort_by(&mut order, |p, q| p - q);
    let i = order.iter().position(|s| *s == res.slot())?;
    packets.get(i.checked_rem(packets.len())?)
}

/// `sailorAt(berth, portId, packetAt)`: where a sailor of `port_id` is now. A sailor with no packet is at home.
pub fn sailor_at(berth: Option<&Berth>, port_id: f64, packet_at: &dyn Fn(&Berth) -> Option<PacketNow>) -> SailorAt {
    let Some(p) = berth.and_then(packet_at) else { return SailorAt::Home };
    if p.phase != "dwell" {
        return SailorAt::Sea;
    }
    if p.port == Some(port_id) {
        return SailorAt::Home;
    }
    SailorAt::Abroad { port: p.port, until: p.until }
}

/// One of a far port's crew ashore here: who, her dwell's end (shared seconds), and her packet.
#[derive(Clone, Debug, PartialEq)]
pub struct Ashore<S> {
    pub res: S,
    pub until: f64,
    pub berth: Berth,
}

/// `crewsAshore(portId, lanes, countOf, packetAt, sailorsOf)`: the crews ashore at a port from elsewhere: every packet
/// calling here that lies here now, and of her crew the far port's hands. `sailors_of(port)` a port's sailors (the
/// town group's census `travellerRoster`).
pub fn crews_ashore<S: Slotted + Clone>(
    port_id: f64,
    lanes: &[Lane],
    count_of: &dyn Fn(&Lane) -> f64,
    packet_at: &dyn Fn(&Berth) -> Option<PacketNow>,
    sailors_of: &dyn Fn(f64) -> Vec<S>,
) -> Vec<Ashore<S>> {
    let mut out = Vec::new();
    for berth in port_packets(lanes, port_id, count_of) {
        let Some(p) = packet_at(&berth) else { continue };
        if p.phase != "dwell" || p.port != Some(port_id) {
            continue;
        }
        let far = if berth.lane.a == port_id { berth.lane.b } else { berth.lane.a };
        let theirs = port_packets(lanes, far, count_of);
        let sailors = sailors_of(far);
        for s in &sailors {
            if let Some(b) = berth_of(s, &sailors, &theirs) {
                if b.lane.key == berth.lane.key && b.k == berth.k {
                    out.push(Ashore { res: s.clone(), until: p.until.unwrap_or(0.0), berth: berth.clone() });
                }
            }
        }
    }
    out
}
