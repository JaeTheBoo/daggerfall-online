//! The named roads' legs on a made ground past the Bay (a lake round a capital at (1500, -200), a wall of high land
//! and a channel), held to the JS: src/world/road/cyrodiilRoads.js cyrodiilTrunkSpec, ringPoints and planTrunkLegs
//! run on the same ground with node.

use dfo_terrain::cyrodiil_roads::*;

const C: Px = [1500, -200];

fn wet(x: i32, y: i32) -> bool {
    let d = dfo_js::jsmath::hypot2(f64::from(x - C[0]), f64::from(y - C[1]));
    (d > 18.0 && d < 34.0 && !(x > C[0] + 25 && y < C[1])) || (x > 1180 && x < 1200 && y > -120 && y < -60)
}
fn walkable(x: i32, y: i32) -> bool {
    !wet(x, y) && !((x - C[0]).abs() <= 6 && (y - C[1]).abs() <= 6)
}
fn height_at(x: i32, y: i32) -> f64 {
    f64::from(40 + (x * 7 + y * 13).rem_euclid(31) + if (x - 1350).abs() < 8 { 120 } else { 0 })
}
fn city(n: &str) -> Option<Px> {
    Some(match n {
        "Skingrad" => [1300, -150],
        "Kvatch" => [1230, -40],
        "Anvil" => [1150, 20],
        "Chorrol" => [1380, -330],
        "Bruma" => [1560, -420],
        "Cheydinhal" => [1700, -260],
        "Bravil" => [1540, 20],
        "Leyawiin" => [1640, 160],
        _ => return None,
    })
}

#[test]
fn legs_match_js() {
    let ring = Ring { centre: C, half: 6, gates: vec![[1500, -207], [1507, -200]] };
    let spec = cyrodiil_trunk_spec(city, |x, y| [1600.0 + x * 0.25, -260.0 + y * 0.5], Some(&ring)).unwrap();
    assert_eq!(spec.roads.len(), 8);
    assert_eq!(spec.roads[6].stops, [[1647, -207], [1640, 160]]);
    let pts: Vec<Px> = ring_points(&ring, &walkable, &wet).into_iter().flatten().collect();
    assert_eq!(pts[..4], [[1500, -217], [1508, -214], [1514, -208], [1517, -200]]);
    let legs = plan_trunk_legs(Some(&spec), &TrunkGround { height_at: &height_at, walkable: &walkable, wet: &wet });
    // node: JSON.stringify(planTrunkLegs(spec, { heightAt, walkable, wet }))
    let want: Vec<Leg> = serde_json::from_str("[[[1500,-217],[1508,-214]],[[1508,-214],[1514,-208]],[[1514,-208],[1517,-200]],[[1517,-200],[1514,-192]],[[1514,-192],[1508,-186]],[[1508,-186],[1500,-183]],[[1500,-183],[1492,-186]],[[1492,-186],[1486,-192]],[[1486,-192],[1483,-200]],[[1483,-200],[1486,-208]],[[1486,-208],[1492,-214]],[[1492,-214],[1500,-217]],[[1500,-207],[1508,-214]],[[1507,-200],[1514,-208]],[[1483,-200],[1458,-138]],[[1458,-138],[1398,-82]],[[1398,-82],[1338,-54]],[[1338,-54],[1334,-114]],[[1334,-114],[1300,-150]],[[1300,-150],[1240,-112]],[[1240,-112],[1224,-52]],[[1224,-52],[1230,-40]],[[1230,-40],[1150,20]],[[1492,-214],[1462,-276]],[[1462,-276],[1402,-308]],[[1402,-308],[1380,-330]],[[1508,-214],[1546,-274]],[[1546,-274],[1542,-334]],[[1542,-334],[1562,-394]],[[1562,-394],[1560,-420]],[[1380,-330],[1442,-374]],[[1442,-374],[1502,-406]],[[1502,-406],[1560,-420]],[[1514,-208],[1576,-230]],[[1576,-230],[1636,-226]],[[1636,-226],[1696,-258]],[[1696,-258],[1700,-260]],[[1517,-200],[1579,-233]],[[1579,-233],[1639,-213]],[[1639,-213],[1647,-207]],[[1647,-207],[1610,-145]],[[1610,-145],[1610,-85]],[[1610,-85],[1610,-25]],[[1610,-25],[1614,35]],[[1614,35],[1618,95]],[[1618,95],[1626,155]],[[1626,155],[1640,160]],[[1500,-183],[1530,-121]],[[1530,-121],[1554,-61]],[[1554,-61],[1546,-1]],[[1546,-1],[1540,20]],[[1540,20],[1570,82]],[[1570,82],[1610,142]],[[1610,142],[1640,160]]]").unwrap();
    assert_eq!(legs, want);
}

#[test]
fn no_capital_drops_the_ring_roads() {
    let spec = cyrodiil_trunk_spec(city, |x, y| [x, y], None).unwrap();
    assert_eq!(spec.roads.iter().map(|r| r.name).collect::<Vec<_>>(), ["Orange Road"]);
    assert!(cyrodiil_trunk_spec(|_| None, |x, y| [x, y], None).is_none());
}
