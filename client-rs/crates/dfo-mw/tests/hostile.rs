//! Players supply the Morrowind files, so a hostile or broken one must be refused, never crash or exhaust memory.
use dfo_mw::{bsa, dds, esm, nif, texture};

fn rec(ty: &[u8; 4], data: &[u8]) -> Vec<u8> {
    let mut v = ty.to_vec();
    v.extend((data.len() as u32).to_le_bytes());
    v.extend([0u8; 8]);
    v.extend(data);
    v
}
fn sub(ty: &[u8; 4], data: &[u8]) -> Vec<u8> {
    let mut v = ty.to_vec();
    v.extend((data.len() as u32).to_le_bytes());
    v.extend(data);
    v
}
fn nif_string(v: &mut Vec<u8>, s: &str) {
    v.extend((s.len() as u32).to_le_bytes());
    v.extend(s.as_bytes());
}
/// A one-record 4.0.0.2 NIF of type `ty` whose body `body` writes.
fn nif_with(body: impl Fn(&mut Vec<u8>), ty: &str, roots: &[i32]) -> Vec<u8> {
    let mut v = b"NetImmerse File Format, Version 4.0.0.2\n".to_vec();
    v.extend(0x0400_0002u32.to_le_bytes());
    v.extend(1u32.to_le_bytes());
    nif_string(&mut v, ty);
    body(&mut v);
    v.extend((roots.len() as u32).to_le_bytes());
    for r in roots {
        v.extend(r.to_le_bytes());
    }
    v
}
/// An NiAVObject head: name, no extra or controller, identity transform, no properties.
fn av(v: &mut Vec<u8>) {
    nif_string(v, "n");
    v.extend((-1i32).to_le_bytes());
    v.extend((-1i32).to_le_bytes());
    v.extend(0u16.to_le_bytes());
    for i in 0..16 {
        let f: f32 = if [3, 7, 11, 12].contains(&i) { 1.0 } else { 0.0 };
        v.extend(f.to_le_bytes());
    }
    v.extend(0u32.to_le_bytes());
    v.extend(0u32.to_le_bytes());
}
fn dds_header(w: u32, h: u32, pf: u32, four_cc: &[u8; 4], bits: u32) -> Vec<u8> {
    let mut b = vec![0u8; 136];
    b[0..4].copy_from_slice(b"DDS ");
    b[4..8].copy_from_slice(&124u32.to_le_bytes());
    b[12..16].copy_from_slice(&h.to_le_bytes());
    b[16..20].copy_from_slice(&w.to_le_bytes());
    b[80..84].copy_from_slice(&pf.to_le_bytes());
    b[84..88].copy_from_slice(four_cc);
    b[88..92].copy_from_slice(&bits.to_le_bytes());
    b
}

#[test]
fn a_node_that_is_its_own_child_is_refused() {
    let f = nif_with(
        |v| {
            av(v);
            v.extend(1u32.to_le_bytes());
            v.extend(0i32.to_le_bytes());
            v.extend(0u32.to_le_bytes());
        },
        "NiNode",
        &[0],
    );
    assert!(nif::parse_nif(&f).is_err());
}

#[test]
fn huge_counts_are_refused_without_allocating() {
    let tex = nif_with(
        |v| {
            nif_string(v, "");
            v.extend((-1i32).to_le_bytes());
            v.extend((-1i32).to_le_bytes());
            v.extend(0u16.to_le_bytes());
            v.extend(0u32.to_le_bytes());
            v.extend(u32::MAX.to_le_bytes());
        },
        "NiTexturingProperty",
        &[],
    );
    assert!(nif::parse_nif(&tex).is_err());
    let skin = nif_with(
        |v| {
            v.extend([0u8; 52]);
            v.extend(u32::MAX.to_le_bytes());
            v.extend((-1i32).to_le_bytes());
        },
        "NiSkinData",
        &[],
    );
    assert!(nif::parse_nif(&skin).is_err());
    let mut b = vec![0u8; 12];
    b[0..4].copy_from_slice(&0x100u32.to_le_bytes());
    b[4..8].copy_from_slice(&u32::MAX.to_le_bytes());
    b[8..12].copy_from_slice(&0x2000_0000u32.to_le_bytes());
    assert!(bsa::MwBsaFile::new(b).is_err());
}

#[test]
fn oversized_or_truncated_images_are_refused() {
    assert!(dds::decode_dds(&dds_header(32768, 32768, 4, b"DXT1", 0), None).is_err());
    assert!(dds::decode_dds(&dds_header(64, 64, 4, b"DXT1", 0), None).is_err());
    assert!(dds::decode_dds(&dds_header(30000, 30000, 0x40, b"\0\0\0\0", 32), None).is_err());
    // A truncated uncompressed level reads past the end as zero, as the JS does.
    let small = dds::decode_dds(&dds_header(4, 4, 0x40, b"\0\0\0\0", 32), None).unwrap();
    assert_eq!(small.mips[0].rgba.len(), 64);
    let mut tga = vec![0u8; 18];
    tga[2] = 2;
    tga[12..14].copy_from_slice(&65535u16.to_le_bytes());
    tga[14..16].copy_from_slice(&8192u16.to_le_bytes());
    tga[16] = 32;
    assert!(texture::decode_tga(&tga).is_err());
}

#[test]
fn short_esm_fields_are_refused() {
    assert!(esm::parse_esm(&rec(b"TES3", &sub(b"HEDR", &[0; 4]))).is_err());
    let mut f = rec(b"TES3", &sub(b"HEDR", &[0; 300]));
    f.extend(rec(b"NPC_", &[sub(b"NAME", b"a\0"), sub(b"FLAG", &[1])].concat()));
    assert!(esm::parse_esm(&f).is_err());
}
