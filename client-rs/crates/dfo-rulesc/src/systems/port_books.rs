//! `src/systems/portBooks.js`: the port's own books (the Burning Doors, the Rourken guns, the Sky-Ketch), written as
//! Daggerfall BOOK files so the book reader opens them as any other. Their bytes, and the classic price the reader
//! gives them (DFRandom seeded with the file's first four bytes).

use dfo_assets::text_rsc::rsc;
use dfo_items::dfrandom::book_file_price;

/// The port books' ids.
pub const BURNING_DOORS_ID: i64 = 417;
pub const ROURKEN_THUNDER_ID: i64 = 418;
pub const KETCH_BOOK_ID: i64 = 419;
/// The title's font.
pub const BOOK_TITLE_FONT: u8 = 5;
/// The header's size before the page offsets.
const HEADER: usize = 236;

/// A line of a page: its text, centred or not, in a font (0: the page's own).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Row {
    pub text: &'static str,
    pub center: bool,
    pub font: u8,
}

const fn row(text: &'static str, center: bool, font: u8) -> Row {
    Row { text, center, font }
}

/// A port book.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct PortBook {
    pub id: i64,
    pub title: &'static str,
    pub author: &'static str,
    pub pages: &'static [&'static [Row]],
}

/// The port's books (`PORT_BOOKS`), in id order.
pub const PORT_BOOKS: [PortBook; 3] = [
    PortBook {
        id: 417,
        title: "On the Burning Doors",
        author: "Ysolde Marnhel",
        pages: &[
            &[
                row("On the Burning Doors", true, 5),
                row("", false, 0),
                row("by Ysolde Marnhel", true, 0),
                row("Master Conjurer of the Mages Guild, Wayrest", true, 0),
                row("", false, 0),
                row("Every day now, somewhere in the wilds of the Bay, the sky catches fire. Herders swear to a door of black stone that rises where no stone stood, its arch full of flame, and to a lord of the Deadlands who waits within. The common folk call these the doors of Oblivion and bar their shutters. They are right to bar them, and wrong about nearly everything else.", false, 0),
                row("", false, 0),
            ],
            &[
                row("The Covenant", true, 0),
                row("", false, 0),
                row("Since the days of Saint Alessia, Akatosh has kept a covenant with the blood of the Emperors. While a Septim wears the Amulet of Kings and the Dragonfires burn in the Temple of the One, no Prince of Oblivion may force his way into Tamriel. Our Emperor Uriel, seventh of that name, sits the Ruby Throne, and the fires burn. No invasion comes. But the Covenant was made to bar a door forced from without. It was never made to bar a door opened from within. Every apprentice who calls a scamp into a circle proves as much, and every coven of the Bay that calls a Prince on his own day proves it more loudly.", false, 0),
                row("", false, 0),
            ],
            &[
                row("The faithful", true, 0),
                row("", false, 0),
                row("Mehrunes Dagon, Prince of Destruction, has never lacked for worshipers in a land as quarrelsome as ours. His faithful keep to the wilds, and to a rite older than Wayrest. They gather about a ring of braziers, burn his sigil into the earth, and bleed for him. What opens is not a gate as the Daedra raise them in their own realms. It is a breach: a wound in the world, held open by the will of the Prince and the blood of his faithful, and by nothing else.", false, 0),
                row("", false, 0),
            ],
            &[
                row("The Warden", true, 0),
                row("", false, 0),
                row("No Prince walks through such a wound himself. He sends a lord of his house to hold it, a Dremora of the rank they call valkynaz, and the one who answers most often in our Bay names himself Ruhn. Among the faithful he is the Warden of the Burning Gate. I have spoken with three who stood before him and lived. They agree that he is very large, that he burns, and that he does not tire.", false, 0),
                row("", false, 0),
            ],
            &[
                row("Why the doors close", true, 0),
                row("", false, 0),
                row("Here the Covenant shows its teeth. A breach is a door the Dragonfires did not permit, and they will not suffer it long. From the hour it opens the Covenant presses upon it like a hand upon a wound. Within two hours it is sealed; two hours after, it collapses entirely, and whatever of Dagon's remains on our side is cast back into the Deadlands. Should the Warden fall before then, the breach fails at once. It is his will that holds the door.", false, 0),
                row("", false, 0),
            ],
            &[
                row("The Battlespire", true, 0),
                row("", false, 0),
                row("I am asked whether the Prince has done such a thing before. He has, and worse. In the years of the false Emperor his legions took the Battlespire itself, where the Empire trained its battlemages, and held it until a single apprentice drove them out. Not since the Battlespire fell has Dagon found doors so wide as these.", false, 0),
                row("", false, 0),
            ],
            &[
                row("The embers", true, 0),
                row("", false, 0),
                row("Those who close a breach carry out coals of its fire. They do not cool and they do not go out, and in the Guild we call them Deadlands embers. The Guild will buy them for study. A certain Broker of the wilds pays better, and asks fewer questions.", false, 0),
                row("", false, 0),
            ],
            &[
                row("Counsel", true, 0),
                row("", false, 0),
                row("If you would close a door, find the faithful first. Their circle stands within sight of where the breach will open, and their smoke rises with the first omen. No one coven opens a breach - the Prince presses on that place from his side, and the faithful only widen the wound - so their door will open whatever you do. But cut down their Summoner before the rite is done, and the fire of the broken rite clings to those who broke it: when the door is closed, it pays each of them an ember more. What the faithful keep in their circle is yours as well. Do not go alone. Do not stand where the ground glows. And when the Covenant closes the door, do not be on the wrong side of it.", false, 0),
                row("", false, 0),
            ],
        ],
    },
    PortBook {
        id: 418,
        title: "Rourken Thunder",
        author: "Imrah Bel-Tavir",
        pages: &[
            &[
                row("Rourken Thunder", true, 5),
                row("", false, 0),
                row("On the Guns of the Dwemer, and the Shot They Throw", true, 0),
                row("", false, 0),
                row("by Imrah Bel-Tavir", true, 0),
                row("Antiquarian of Sentinel", true, 0),
                row("", false, 0),
                row("Every curio dealer between Sentinel and Wayrest claims to have held a Dwemer gun, and most of them think it was a kind of crossbow. It was not. I have held three, taken one apart, and lost the use of two fingers for a season to a fourth. This is what I have learned about them, and about the brass beads they fire.", false, 0),
                row("", false, 0),
            ],
            &[
                row("The Rourken", true, 0),
                row("", false, 0),
                row("These guns were made by the Rourken, not the Dwemer of Morrowind. When the eastern Dwemer allied with the Chimer, the Rourken clan refused. Their lord threw his hammer, Volendrung, out of Morrowind and swore to build wherever it landed. It landed in the Alik'r, and there they built Volenfell, the City of the Hammer. They were soldiers and sailors, and they disappeared with every other Dwemer at Red Mountain.", false, 0),
                row("", false, 0),
            ],
            &[
                row("The tonal art", true, 0),
                row("", false, 0),
                row("The Dwemer could move, mend or break things with sound. Their scholars called it tonal architecture. A note tuned to an object acts on it, the way a singer can crack a glass. Kagrenac's great works were the largest use of it. The Rourken guns are among the smallest.", false, 0),
                row("", false, 0),
            ],
            &[
                row("The coil", true, 0),
                row("", false, 0),
                row("There is no flint, pan or powder inside a Dwemer gun. There is a coil of tuned brass and crystal, wound by a small key, and a striker held off it by the trigger. Pull the trigger and the coil sounds one note. Then it has to be wound again. A gunner turning the key between shots is not loading the gun. He is tuning it.", false, 0),
                row("", false, 0),
            ],
            &[
                row("The bead", true, 0),
                row("", false, 0),
                row("The shot is a bead the Dwemer called a pellet: a pea of brass sealed around a speck of aetherium, the blue crystal they mined and fought over. The coil's note is pitched to that crystal and sets its charge loose, so the bead leaves the barrel as a ball of lightning. That is why the flash is the colour of the shot, and why the gun is so loud. The thunder you hear is the note.", false, 0),
                row("", false, 0),
            ],
            &[
                row("The long gun and the short", true, 0),
                row("", false, 0),
                row("I know of two Rourken guns. The long one, which dealers call a thunderlock, belonged to the Tonal Guard: a heavy two-handed gun with a long coil and a deep note. The short one, the pistolet, was made for the decks of their airships. Its coil fires once before it must be wound, so their marines carried them in pairs and fired one while winding the other. Both use the same beads, and neither is any use without them.", false, 0),
                row("", false, 0),
            ],
            &[
                row("Why they are rare", true, 0),
                row("", false, 0),
                row("No forge in the Bay has made a pellet since the Dwemer disappeared, and no mage I know can charge a dead one. Live ones turn up in the old stores under the Alik'r, in the packs of the treasure-hunters who died robbing them, and in the hold of the Rourken airship that still comes over Daggerfall.", false, 0),
                row("", false, 0),
            ],
            &[
                row("Counsel", true, 0),
                row("", false, 0),
                row("Do not open the lock. Do not hold a bead to your ear. Do not fire one indoors. Do not buy a gun without beads, or beads that do not hum. A dead bead is only a pea.", false, 0),
                row("", false, 0),
            ],
        ],
    },
    PortBook {
        id: 419,
        title: "The Ketch That Never Lands",
        author: "Imrah Bel-Tavir",
        pages: &[
            &[
                row("The Ketch That Never Lands", true, 5),
                row("", false, 0),
                row("An Account of the Rourken Sky-Ketch Mzunthar", true, 0),
                row("", false, 0),
                row("by Imrah Bel-Tavir", true, 0),
                row("Antiquarian of Sentinel", true, 0),
                row("", false, 0),
                row("Every so often a brass shape comes out of the east and hangs over Daggerfall. The boatmen keep a tally and say it comes every fifth day without fail. Children call it the brass cloud. Priests call it a portent. It is a two-masted ship with a brass hull, and it has been flying since before the first Emperor was born.", false, 0),
                row("", false, 0),
            ],
            &[
                row("What it is", true, 0),
                row("", false, 0),
                row("It is the Mzunthar, an airship of the Rourken of Volenfell. The hull is brass and Dwemer steel, and the masts carry brass vanes instead of sails. A note sung by its engine keeps it in the air, and the engine runs on cells of aetherium.", false, 0),
                row("", false, 0),
            ],
            &[
                row("Why it still flies", true, 0),
                row("", false, 0),
                row("The ship was in the air on the day the Dwemer disappeared, and its crew disappeared with them. Its steersman did not, because it was never alive. It is a construct of the Rourken's Tonal Guard, bound to the helm, and it kept to its last course, a circuit of the Iliac Bay high above the clouds. Nobody saw the ship for centuries. I cannot say for certain why it now comes down over Daggerfall. Its lodestone is tuned to large amounts of Dwemer brass, and I believe something near Daggerfall is answering it.", false, 0),
                row("", false, 0),
            ],
            &[
                row("Boarding", true, 0),
                row("", false, 0),
                row("While the ship is over the city it lowers its anchor-lift, a brass cage on a chain, into a field east of the walls. The cage holds eight and will not rise for nine. Riders come up at the bow and can ride back down when they like. Nets catch most of those who fall from the deck.", false, 0),
                row("", false, 0),
            ],
            &[
                row("The Watch and the Gallery", true, 0),
                row("", false, 0),
                row("Constructs guard the upper deck: spheres that unfold into soldiers, and sentries that throw lightning. Below is the Gallery of Hammers, where pistons slam and steam vents across the passage in time with the engine. Watch the rhythm before you cross.", false, 0),
                row("", false, 0),
            ],
            &[
                row("The Starved Engine", true, 0),
                row("", false, 0),
                row("The engine is starving. Charged cells sit in cradles in the hold, but there is no crew left to carry them. A cell takes both hands, so whoever carries one cannot fight and moves slowly. Spiders and arc-coils in the hold go for the carriers. A dropped cell can be picked up again. Once the engine is fed, the lift to the masts starts running.", false, 0),
                row("", false, 0),
            ],
            &[
                row("The Sailwalk and the Bridge", true, 0),
                row("", false, 0),
                row("The way to the bridge runs along the yards from mast to mast, over swinging spars and planks that do not stay put. The Tonal Warden waits on the bridge. When pressed, it throws the ship out of tune, and its resonators need fresh cells to set them right. At the end it sings the keel-song itself, and the tuning-forks that rise around it must be broken before the song finishes. If the fight goes on too long, the ship turns west, and nothing on the bridge survives that.", false, 0),
                row("", false, 0),
            ],
            &[
                row("What is aboard", true, 0),
                row("", false, 0),
                row("The boatmen say the master's cabin behind the helm opens for whoever defeats the Warden. They say it holds Rourken guns and beads, that the Warden's own long gun is gilded, and that the master's gold pistolet is there too. I believe about half of what boatmen say. This time I believe all of it.", false, 0),
                row("", false, 0),
            ],
        ],
    },
];

/// A port book by id.
pub fn port_book(id: i64) -> Option<&'static PortBook> {
    PORT_BOOKS.iter().find(|b| b.id == id)
}

/// Whether an id is a port book's (`isPortBook`).
pub fn is_port_book(id: i64) -> bool {
    port_book(id).is_some()
}

/// A port book's title (`portBookTitle`).
pub fn port_book_title(id: i64) -> Option<&'static str> {
    port_book(id).map(|b| b.title)
}

fn text_bytes(out: &mut Vec<u8>, s: &str) {
    for ch in s.chars() {
        let c = ch as u32;
        out.push(if (u32::from(rsc::FIRST_CHARACTER)..=u32::from(rsc::LAST_CHARACTER)).contains(&c) {
            c as u8
        } else {
            63
        });
    }
}

/// A book as a Daggerfall BOOK file (`encodePortBook`): the title and author fields, the page offsets, each page's
/// TEXT.RSC stream, and the classic price in the header.
pub fn encode_port_book(book: &PortBook) -> Vec<u8> {
    let pages: Vec<Vec<u8>> = book
        .pages
        .iter()
        .map(|rows| {
            let mut out = Vec::new();
            for r in rows.iter() {
                if r.text.is_empty() && !r.center && r.font == 0 {
                    out.push(rsc::NEW_LINE);
                    continue;
                }
                out.push(if r.center { rsc::JUSTIFY_CENTER } else { rsc::JUSTIFY_LEFT });
                if r.font != 0 {
                    out.push(rsc::FONT_PREFIX);
                    out.push(r.font);
                }
                text_bytes(&mut out, r.text);
                out.push(rsc::NEW_LINE);
            }
            out.push(rsc::END_OF_PAGE);
            out
        })
        .collect();
    let start = HEADER + 4 * pages.len();
    let mut bytes = vec![0u8; start + pages.iter().map(Vec::len).sum::<usize>()];
    let mut field = |s: &str, at: usize, len: usize| {
        let mut b = Vec::new();
        text_bytes(&mut b, s);
        b.truncate(len - 1);
        bytes[at..at + b.len()].copy_from_slice(&b);
    };
    field(book.title, 0, 64);
    field(book.author, 64, 64);
    bytes[234..236].copy_from_slice(&(pages.len() as u16).to_le_bytes());
    let mut at = start;
    for (i, p) in pages.iter().enumerate() {
        bytes[HEADER + 4 * i..HEADER + 4 * i + 4].copy_from_slice(&(at as u32).to_le_bytes());
        bytes[at..at + p.len()].copy_from_slice(p);
        at += p.len();
    }
    let seed = u32::from_le_bytes([bytes[0], bytes[1], bytes[2], bytes[3]]);
    bytes[224..228].copy_from_slice(&(book_file_price(seed) as u32).to_le_bytes());
    bytes
}

/// A port book's file (`portBookBytes`); the host may keep it once made.
pub fn port_book_bytes(id: i64) -> Option<Vec<u8>> {
    port_book(id).map(encode_port_book)
}

/// A port book's price (`portBookPrice`).
pub fn port_book_price(id: i64) -> Option<u32> {
    let b = port_book_bytes(id)?;
    Some(u32::from_le_bytes([b[224], b[225], b[226], b[227]]))
}
