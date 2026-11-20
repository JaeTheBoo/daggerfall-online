//! Port of src/formats/unity/unityBundle.js: a UnityFS AssetBundle (a DFU `.dfmod`) read whole enough to find a mod's
//! pictures and text: the container (header, block directory, LZ4 or stored blocks read lazily through a small LRU),
//! the SerializedFiles inside (type trees, object tables, externals), the generic type-tree walk, and the Texture2D /
//! Texture2DArray decode to top-down RGBA (raw, DXT1/5, BC7, crunched DXT). LZMA bundles are refused, as in the JS.
//!
//! The JS's byte source is a Uint8Array or a ranged Blob; here it is [`ByteSource`] (a slice, or a file read by range).
//! The JS's object tree is a plain object; here it is [`Value`].

use std::cell::RefCell;
use std::collections::{HashMap, VecDeque};
use std::io::{Read, Seek, SeekFrom};

use crate::bc7::bc7_decode;
use crate::crunch::unpack_unity_crunch;
use crate::dxt::dxt_decode;
use crate::lz4::lz4_block_decompress;
use crate::resample::resample_rgba;

type R<T> = Result<T, String>;

/// A random-access byte source: the bundle in memory, or a file read by range (a multi-gigabyte DREAM set).
pub trait ByteSource {
    fn size(&self) -> u64;
    /// Bytes `a..b`, short at the end.
    fn slice(&self, a: u64, b: u64) -> Vec<u8>;
}

impl ByteSource for [u8] {
    fn size(&self) -> u64 {
        self.len() as u64
    }
    fn slice(&self, a: u64, b: u64) -> Vec<u8> {
        let (a, b) = ((a as usize).min(self.len()), (b as usize).min(self.len()));
        self[a..b.max(a)].to_vec()
    }
}

impl ByteSource for Vec<u8> {
    fn size(&self) -> u64 {
        self.len() as u64
    }
    fn slice(&self, a: u64, b: u64) -> Vec<u8> {
        self.as_slice().slice(a, b)
    }
}

/// A file read by range.
pub struct FileSource {
    file: RefCell<std::fs::File>,
    size: u64,
}

impl FileSource {
    pub fn open(path: &std::path::Path) -> std::io::Result<FileSource> {
        let file = std::fs::File::open(path)?;
        let size = file.metadata()?.len();
        Ok(FileSource { file: RefCell::new(file), size })
    }
}

impl ByteSource for FileSource {
    fn size(&self) -> u64 {
        self.size
    }
    fn slice(&self, a: u64, b: u64) -> Vec<u8> {
        let (a, b) = (a.min(self.size), b.min(self.size).max(a.min(self.size)));
        let mut out = vec![0u8; (b - a) as usize];
        let mut f = self.file.borrow_mut();
        if f.seek(SeekFrom::Start(a)).is_err() || f.read_exact(&mut out).is_err() {
            out.clear(); // a short read is a truncated bundle: the reader's own length checks refuse it
        }
        out
    }
}

// ---- binary reader ---------------------------------------------------

struct Reader<'b> {
    bytes: &'b [u8],
    pos: usize,
    le: bool,
}

macro_rules! num {
    ($name:ident, $t:ty, $n:expr) => {
        fn $name(&mut self) -> R<$t> {
            let b: [u8; $n] = self.take($n)?.try_into().unwrap();
            Ok(if self.le { <$t>::from_le_bytes(b) } else { <$t>::from_be_bytes(b) })
        }
    };
}

impl<'b> Reader<'b> {
    fn new(bytes: &'b [u8], le: bool) -> Self {
        Reader { bytes, pos: 0, le }
    }
    fn take(&mut self, n: usize) -> R<&'b [u8]> {
        if self.pos + n > self.bytes.len() {
            return Err(format!("unity bundle: read of {n} bytes past the end"));
        }
        let v = &self.bytes[self.pos..self.pos + n];
        self.pos += n;
        Ok(v)
    }
    fn u8(&mut self) -> R<u8> {
        if self.pos >= self.bytes.len() {
            return Err("unity bundle: read past the end".into());
        }
        self.pos += 1;
        Ok(self.bytes[self.pos - 1])
    }
    num!(i8, i8, 1);
    num!(u16, u16, 2);
    num!(i16, i16, 2);
    num!(u32, u32, 4);
    num!(i32, i32, 4);
    num!(f32, f32, 4);
    num!(f64, f64, 8);
    num!(i64, i64, 8);
    num!(u64, u64, 8);
    fn cstr(&mut self) -> String {
        let start = self.pos;
        while self.pos < self.bytes.len() && self.bytes[self.pos] != 0 {
            self.pos += 1;
        }
        let s = utf8(&self.bytes[start..self.pos]);
        self.pos += 1; // the terminator
        s
    }
    fn align(&mut self, n: usize) {
        self.pos = (self.pos + n - 1) & !(n - 1);
    }
}

fn utf8(b: &[u8]) -> String {
    String::from_utf8_lossy(b).into_owned()
}

// ---- UnityFS container -------------------------------------------------

const COMPRESSION_MASK: u32 = 0x3f;
const BLOCKS_INFO_AT_END: u32 = 0x80;
const BLOCK_INFO_NEED_PADDING: u32 = 0x200;

fn decompress(src: &[u8], size: usize, flags: u32) -> R<Vec<u8>> {
    match flags & COMPRESSION_MASK {
        0 => {
            // a truncated stored block is corrupt, never a zero-filled tail
            if src.len() < size {
                return Err(format!("unity bundle: stored block holds {} of {size} bytes", src.len()));
            }
            Ok(src[..size].to_vec())
        }
        2 | 3 => lz4_block_decompress(src, size),
        1 => Err("unity bundle: LZMA-compressed bundles are not supported (build the mod with ChunkBasedCompression, or unpack it once)".into()),
        m => Err(format!("unity bundle: unknown compression {m}")),
    }
}

/// parseUnityVersion: "2019.4.40f1" as [2019, 4, 40]; [0, 0, 0] when it does not parse.
pub fn parse_unity_version(s: &str) -> [u32; 3] {
    let mut out = [0u32; 3];
    let mut parts = s.splitn(3, '.');
    for (i, slot) in out.iter_mut().enumerate() {
        let Some(p) = parts.next() else { return [0; 3] };
        let digits: String = p.chars().take_while(|c| c.is_ascii_digit()).collect();
        if digits.is_empty() || (i < 2 && digits.len() != p.len()) {
            return [0; 3];
        }
        *slot = digits.parse().unwrap_or(0);
    }
    out
}

/// usesNewArchiveFlags: the newer archive-flag set (AssetStudio's BundleFile.ReadHeader rule).
pub fn uses_new_archive_flags([a, b, c]: [u32; 3]) -> bool {
    match a {
        _ if a < 2020 => false,
        2020 => b > 3 || (b == 3 && c >= 34),
        2021 => b > 3 || (b == 3 && c >= 2),
        2022 => b > 1 || (b == 1 && c >= 1),
        _ => true,
    }
}

const HEADER_PEEK: u64 = 4096;
/// How many decompressed blocks are kept.
pub const BLOCK_CACHE: usize = 32;

struct Block {
    uncompressed: u32,
    compressed: u32,
    flags: u16,
}

/// The compressed blocks as one uncompressed stream, a block at a time through an LRU.
struct BlockStream<S: ?Sized> {
    blocks: Vec<Block>,
    c_off: Vec<u64>,
    u_off: Vec<u64>,
    cache: RefCell<VecDeque<(usize, std::rc::Rc<Vec<u8>>)>>,
    _s: std::marker::PhantomData<S>,
}

impl<S: ByteSource + ?Sized> BlockStream<S> {
    fn block(&self, src: &S, i: usize) -> R<std::rc::Rc<Vec<u8>>> {
        let mut cache = self.cache.borrow_mut();
        if let Some(k) = cache.iter().position(|(j, _)| *j == i) {
            let hit = cache.remove(k).unwrap();
            let d = hit.1.clone();
            cache.push_back(hit); // touched: youngest again
            return Ok(d);
        }
        let b = &self.blocks[i];
        let d = std::rc::Rc::new(decompress(
            &src.slice(self.c_off[i], self.c_off[i] + b.compressed as u64),
            b.uncompressed as usize,
            b.flags as u32,
        )?);
        cache.push_back((i, d.clone()));
        if cache.len() > BLOCK_CACHE {
            cache.pop_front();
        }
        Ok(d)
    }

    fn read(&self, src: &S, offset: u64, length: u64) -> R<Vec<u8>> {
        let total = *self.u_off.last().unwrap();
        let end = total.min(offset + length);
        let mut out = vec![0u8; end.saturating_sub(offset) as usize];
        if out.is_empty() {
            return Ok(out);
        }
        // the first block holding `offset`, by binary search over the prefix sums
        let (mut lo, mut hi) = (0usize, self.blocks.len() - 1);
        while lo < hi {
            let mid = (lo + hi + 1) >> 1;
            if self.u_off[mid] <= offset {
                lo = mid;
            } else {
                hi = mid - 1;
            }
        }
        let (mut at, mut put) = (offset, 0usize);
        let mut i = lo;
        while i < self.blocks.len() && at < end {
            let d = self.block(src, i)?;
            let from = (at - self.u_off[i]) as usize;
            let n = (d.len() - from).min((end - at) as usize);
            out[put..put + n].copy_from_slice(&d[from..from + n]);
            at += n as u64;
            put += n;
            i += 1;
        }
        Ok(out)
    }
}

/// A file inside the container, undecoded.
#[derive(Clone, Debug)]
pub struct FsFile {
    pub path: String,
    pub flags: u32,
    pub offset: u64,
    pub size: u64,
}

/// readUnityFs: the container's header and its files.
pub struct UnityFs<S: ?Sized> {
    pub signature: String,
    pub version: u32,
    pub unity_version: String,
    pub unity_revision: String,
    pub flags: u32,
    pub files: Vec<FsFile>,
    stream: BlockStream<S>,
}

impl<S: ByteSource + ?Sized> UnityFs<S> {
    pub fn open(src: &S) -> R<UnityFs<S>> {
        let peek = src.slice(0, src.size().min(HEADER_PEEK));
        let mut r = Reader::new(&peek, false);
        let signature = r.cstr();
        if signature != "UnityFS" {
            return Err(format!("unity bundle: not a UnityFS archive (signature {signature:?})"));
        }
        let version = r.u32()?;
        let unity_version = r.cstr();
        let unity_revision = r.cstr();
        r.i64()?; // the whole bundle's size
        let compressed_info = r.u32()? as u64;
        let uncompressed_info = r.u32()? as usize;
        let flags = r.u32()?;
        let engine = parse_unity_version(&unity_revision);
        let new_flags = uses_new_archive_flags(engine);
        if version >= 7 || (engine[0] == 2019 && (engine[1] > 4 || (engine[1] == 4 && engine[2] >= 15))) {
            r.align(16);
        }
        let start = r.pos as u64;
        let mut pos = start;
        let info_bytes = if flags & BLOCKS_INFO_AT_END != 0 {
            src.slice(src.size().saturating_sub(compressed_info), src.size())
        } else {
            pos = start + compressed_info;
            src.slice(start, start + compressed_info)
        };
        if (info_bytes.len() as u64) < compressed_info {
            return Err("unity bundle: the block directory runs past the end".into());
        }
        let info_raw = decompress(&info_bytes, uncompressed_info, flags)?;
        let mut info = Reader::new(&info_raw, false);
        info.take(16)?; // the uncompressed data hash
        let block_count = info.i32()?;
        let mut blocks = Vec::new();
        for _ in 0..block_count {
            blocks.push(Block { uncompressed: info.u32()?, compressed: info.u32()?, flags: info.u16()? });
        }
        let node_count = info.i32()?;
        let mut files = Vec::new();
        for _ in 0..node_count {
            let offset = info.i64()? as u64;
            let size = info.i64()? as u64;
            let flags = info.u32()?;
            files.push(FsFile { path: info.cstr(), flags, offset, size });
        }
        if new_flags && flags & BLOCK_INFO_NEED_PADDING != 0 {
            pos = (pos + 15) & !15;
        }
        if flags & BLOCKS_INFO_AT_END != 0 {
            pos = start;
        }
        let (mut c, mut u) = (pos, 0u64);
        let (mut c_off, mut u_off) = (Vec::new(), Vec::new());
        for b in &blocks {
            c_off.push(c);
            u_off.push(u);
            c += b.compressed as u64;
            u += b.uncompressed as u64;
        }
        u_off.push(u);
        let stream =
            BlockStream { blocks, c_off, u_off, cache: RefCell::new(VecDeque::new()), _s: std::marker::PhantomData };
        Ok(UnityFs { signature, version, unity_version, unity_revision, flags, files, stream })
    }

    /// A file's bytes `offset..offset + length` (not held to the file's end, as the JS's), decompressing only the
    /// blocks that span it.
    pub fn read(&self, src: &S, file: &FsFile, offset: u64, length: u64) -> R<Vec<u8>> {
        if self.stream.blocks.is_empty() {
            return Ok(Vec::new());
        }
        self.stream.read(src, file.offset + offset, length)
    }
}

// ---- SerializedFile ----------------------------------------------------

/// COMMON_STRINGS: the common-string table a type tree's names index with the high bit set (the 2019 extent).
pub fn common_string(off: u32) -> Option<&'static str> {
    COMMON_STRINGS.iter().find(|(k, _)| *k == off).map(|(_, v)| *v)
}

include!("unity_strings.rs");

const ALIGN_FLAG: i32 = 0x4000;

/// One type-tree node.
#[derive(Clone, Debug)]
pub struct TypeNode {
    pub version: u16,
    pub level: u8,
    pub type_flags: u8,
    pub ty: String,
    pub name: String,
    pub byte_size: i32,
    pub index: i32,
    pub meta_flag: i32,
    pub children: Vec<TypeNode>,
}

fn read_type_tree_blob(r: &mut Reader, version: u32) -> R<TypeNode> {
    let node_count = r.i32()?.max(0) as usize;
    let string_size = r.i32()?.max(0) as usize;
    let node_size = if version >= 19 { 32 } else { 24 };
    let nb = r.take(node_size * node_count)?;
    let strings = r.take(string_size)?;
    let le = r.le;
    let mut nr = Reader::new(nb, le);
    let str_of = |v: u32| -> String {
        if v & 0x8000_0000 == 0 {
            let v = v as usize;
            let mut end = v;
            while end < strings.len() && strings[end] != 0 {
                end += 1;
            }
            utf8(&strings[v.min(strings.len())..end.max(v.min(strings.len()))])
        } else {
            let off = v & 0x7fff_ffff;
            common_string(off).map_or_else(|| off.to_string(), |s| s.to_string())
        }
    };
    // flat nodes with levels, then the tree by the levels (the JS's stack walk)
    let mut flat = Vec::with_capacity(node_count);
    for i in 0..node_count {
        nr.pos = i * node_size;
        let version = nr.u16()?;
        let level = nr.u8()?;
        let type_flags = nr.u8()?;
        let ty = str_of(nr.u32()?);
        let name = str_of(nr.u32()?);
        let (byte_size, index, meta_flag) = (nr.i32()?, nr.i32()?, nr.i32()?);
        flat.push(TypeNode { version, level, type_flags, ty, name, byte_size, index, meta_flag, children: Vec::new() });
    }
    // A child is any later node one level deeper up to the next node at or above its parent's level.
    fn build(flat: &mut std::iter::Peekable<std::vec::IntoIter<TypeNode>>, level: i32) -> Vec<TypeNode> {
        let mut out: Vec<TypeNode> = Vec::new();
        while let Some(n) = flat.peek() {
            if (n.level as i32) <= level {
                break;
            }
            let mut n = flat.next().unwrap();
            let me = n.level as i32;
            n.children = build(flat, me);
            out.push(n);
        }
        out
    }
    let mut it = flat.into_iter().peekable();
    build(&mut it, -1).into_iter().next().ok_or_else(|| "unity bundle: an empty type tree".to_string())
}

/// Whether a file's first bytes are a SerializedFile header whose recorded size is `size`.
fn looks_serialized(head: &[u8], size: u64) -> bool {
    if head.len() < 20 {
        return false;
    }
    let be32 = |o: usize| u32::from_be_bytes(head[o..o + 4].try_into().unwrap());
    let version = be32(8);
    if !(5..=40).contains(&version) {
        return false;
    }
    if version >= 22 {
        if head.len() < 48 {
            return false;
        }
        return i64::from_be_bytes(head[24..32].try_into().unwrap()) as u64 == size;
    }
    be32(4) as u64 == size
}

/// A type in the file's table.
#[derive(Clone, Debug)]
pub struct SerializedType {
    pub class_id: i32,
    pub script_type_index: i16,
    pub node: TypeNode,
}

/// An object in the file's table: `byte_start` is from the file's own start.
#[derive(Clone, Debug)]
pub struct SerializedObject {
    pub path_id: i64,
    pub class_id: i32,
    pub byte_start: u64,
    pub byte_size: u32,
    pub type_index: Option<usize>,
}

/// An external file a pointer's m_FileID names.
#[derive(Clone, Debug, PartialEq)]
pub struct External {
    pub path: String,
    pub ty: i32,
    pub guid: Option<String>,
}

/// readSerializedFile: header, type table, object table, externals.
#[derive(Clone, Debug)]
pub struct SerializedFile {
    pub name: String,
    pub version: u32,
    pub unity_version: String,
    pub target_platform: i32,
    pub little_endian: bool,
    pub metadata_size: u32,
    pub file_size: u64,
    pub data_offset: u64,
    pub types: Vec<SerializedType>,
    pub objects: Vec<SerializedObject>,
    pub externals: Vec<External>,
}

impl SerializedFile {
    /// `read(offset, length)` reads the file's own bytes (short at its end).
    pub fn parse(size: u64, read: &dyn Fn(u64, u64) -> R<Vec<u8>>, name: &str) -> R<SerializedFile> {
        let head_bytes = read(0, size.min(48))?;
        let mut head = Reader::new(&head_bytes, false);
        let mut metadata_size = head.u32()?;
        head.u32()?;
        let header_version = head.u32()?;
        if header_version >= 22 {
            head.u32()?;
            head.u8()?;
            head.take(3)?;
            metadata_size = head.u32()?;
        }
        let header_size = if header_version >= 22 { 48 } else { 20 };
        let bytes = read(0, size.min(header_size + metadata_size as u64 + 64))?;
        let mut r = Reader::new(&bytes, false);
        let mut metadata_size = r.u32()?;
        let mut file_size = r.u32()? as u64;
        let version = r.u32()?;
        let mut data_offset = r.u32()? as u64;
        if version < 9 {
            return Err(format!("unity bundle: SerializedFile version {version} is older than this reader"));
        }
        let little_endian = r.u8()? == 0;
        r.take(3)?;
        if version >= 22 {
            metadata_size = r.u32()?;
            file_size = r.i64()? as u64;
            data_offset = r.i64()? as u64;
            r.i64()?;
        }
        r.le = little_endian;
        let unity_version = r.cstr();
        let target_platform = r.i32()?;
        let enable_type_tree = r.u8()? != 0;
        if !enable_type_tree {
            return Err(format!(
                "unity bundle: {name} carries no type tree; this reader takes the object layout from it"
            ));
        }
        if version < 14 {
            return Err(format!(
                "unity bundle: SerializedFile {version} (Unity 5.0 or older) is older than this reader"
            ));
        }
        let type_count = r.i32()?;
        let mut types = Vec::new();
        for _ in 0..type_count {
            let class_id = r.i32()?;
            if version >= 16 {
                r.u8()?; // isStrippedType
            }
            let script_type_index = if version >= 17 { r.i16()? } else { -1 };
            if (version < 16 && class_id < 0) || (version >= 16 && class_id == 114) {
                r.take(16)?;
            }
            r.take(16)?; // oldTypeHash
            let node = read_type_tree_blob(&mut r, version)?;
            if version >= 21 {
                let n = r.i32()?.max(0) as usize;
                r.take(4 * n)?; // typeDependencies
            }
            types.push(SerializedType { class_id, script_type_index, node });
        }
        let object_count = r.i32()?;
        let mut objects = Vec::new();
        for _ in 0..object_count {
            r.align(4);
            let path_id = r.i64()?;
            let byte_start = if version >= 22 { r.i64()? as u64 } else { r.u32()? as u64 };
            let byte_size = r.u32()?;
            let type_id = r.i32()?;
            let (class_id, type_index) = if version < 16 {
                let c = r.u16()? as i32;
                (c, types.iter().position(|t| t.class_id == type_id))
            } else {
                let t = types.get(type_id as usize).ok_or("unity bundle: an object's type is not in the table")?;
                (t.class_id, Some(type_id as usize))
            };
            if version < 17 {
                r.i16()?;
            }
            if version == 15 || version == 16 {
                r.u8()?;
            }
            objects.push(SerializedObject {
                path_id,
                class_id,
                byte_start: data_offset + byte_start,
                byte_size,
                type_index,
            });
        }
        // the files a pointer's m_FileID names; a reader that stops short leaves the list empty
        let mut ext_reader = || -> R<Vec<External>> {
            let mut out = Vec::new();
            let script_types = r.i32()?;
            for _ in 0..script_types {
                r.i32()?;
                r.align(4);
                r.i64()?;
            }
            let count = r.i32()?;
            for _ in 0..count {
                r.cstr(); // tempEmpty
                let guid: String = r.take(16)?.iter().map(|b| format!("{b:02x}")).collect();
                let ty = r.i32()?;
                out.push(External { path: r.cstr(), ty, guid: Some(guid) });
            }
            Ok(out)
        };
        let externals = ext_reader().unwrap_or_default();
        Ok(SerializedFile {
            name: name.to_string(),
            version,
            unity_version,
            target_platform,
            little_endian,
            metadata_size,
            file_size,
            data_offset,
            types,
            objects,
            externals,
        })
    }

    fn node_of(&self, o: &SerializedObject) -> R<&TypeNode> {
        o.type_index.map(|i| &self.types[i].node).ok_or_else(|| "unity bundle: object has no type tree".to_string())
    }
}

/// A value the type-tree walk reads: the JS's primitives (BigInt for 64-bit), strings, byte runs, arrays, classes.
#[derive(Clone, Debug, PartialEq)]
pub enum Value {
    Bool(bool),
    Int(i64),
    UInt(u64),
    Float(f64),
    Str(String),
    Bytes(Vec<u8>),
    Array(Vec<Value>),
    Object(Vec<(String, Value)>),
}

impl Value {
    /// A class's field.
    pub fn get(&self, k: &str) -> Option<&Value> {
        match self {
            Value::Object(f) => f.iter().find(|(n, _)| n == k).map(|(_, v)| v),
            _ => None,
        }
    }
    /// A number as the JS's Number() reads it.
    pub fn num(&self) -> Option<f64> {
        match *self {
            Value::Int(v) => Some(v as f64),
            Value::UInt(v) => Some(v as f64),
            Value::Float(v) => Some(v),
            Value::Bool(b) => Some(b as u8 as f64),
            _ => None,
        }
    }
    pub fn str(&self) -> Option<&str> {
        match self {
            Value::Str(s) => Some(s),
            _ => None,
        }
    }
    pub fn bytes(&self) -> Option<&[u8]> {
        match self {
            Value::Bytes(b) => Some(b),
            _ => None,
        }
    }
    fn field_num(&self, k: &str) -> Option<f64> {
        self.get(k).and_then(Value::num)
    }
}

fn read_value(node: &TypeNode, r: &mut Reader) -> R<Value> {
    let mut align = node.meta_flag & ALIGN_FLAG != 0;
    let v = match node.ty.as_str() {
        "bool" => Value::Bool(r.u8()? != 0),
        "SInt8" => Value::Int(r.i8()? as i64),
        "UInt8" | "char" => Value::Int(r.u8()? as i64),
        "short" | "SInt16" => Value::Int(r.i16()? as i64),
        "UInt16" | "unsigned short" => Value::Int(r.u16()? as i64),
        "int" | "SInt32" => Value::Int(r.i32()? as i64),
        "UInt32" | "unsigned int" | "Type*" => Value::Int(r.u32()? as i64),
        "long long" | "SInt64" => Value::Int(r.i64()?),
        "UInt64" | "unsigned long long" | "FileSize" => Value::UInt(r.u64()?),
        "float" => Value::Float(r.f32()? as f64),
        "double" => Value::Float(r.f64()?),
        "string" => {
            let n = r.i32()?;
            let raw = r.take(n.max(0) as usize)?;
            align = true;
            // a TextAsset's m_Script may be binary (a mod's DLL rides in one): it stays bytes
            if node.name == "m_Script" {
                Value::Bytes(raw.to_vec())
            } else {
                Value::Str(utf8(raw))
            }
        }
        "TypelessData" => {
            let n = r.i32()?;
            Value::Bytes(r.take(n.max(0) as usize)?.to_vec())
        }
        _ if node.children.first().is_some_and(|c| c.ty == "Array") => {
            let arr = &node.children[0];
            if arr.meta_flag & ALIGN_FLAG != 0 {
                align = true;
            }
            let n = r.i32()?;
            if n < 0 {
                return Err("unity bundle: negative array length".into());
            }
            let n = n as usize;
            // every element takes at least a byte: a count past what remains is corrupt, refused before allocating
            if n > r.bytes.len().saturating_sub(r.pos) {
                return Err(format!(
                    "unity bundle: array length {n} exceeds the {} bytes that remain",
                    r.bytes.len().saturating_sub(r.pos)
                ));
            }
            let sub = arr.children.get(1).ok_or("unity bundle: an array with no element type")?;
            if (sub.ty == "UInt8" || sub.ty == "char") && sub.meta_flag & ALIGN_FLAG == 0 {
                Value::Bytes(r.take(n)?.to_vec())
            } else {
                let mut out = Vec::with_capacity(n);
                for _ in 0..n {
                    out.push(read_value(sub, r)?);
                }
                Value::Array(out)
            }
        }
        _ => {
            let mut f = Vec::with_capacity(node.children.len());
            for c in &node.children {
                f.push((c.name.clone(), read_value(c, r)?));
            }
            Value::Object(f)
        }
    };
    if align {
        r.align(4);
    }
    Ok(v)
}

fn read_object_head(prefix: &[u8], node: &TypeNode, le: bool, stop_at: &str) -> Option<Value> {
    let mut r = Reader::new(prefix, le);
    let mut f = Vec::new();
    for c in &node.children {
        if c.name == stop_at {
            break;
        }
        f.push((c.name.clone(), read_value(c, &mut r).ok()?));
    }
    Some(Value::Object(f))
}

fn read_object(bytes: &[u8], size: usize, node: &TypeNode, le: bool) -> R<Value> {
    let mut r = Reader::new(bytes, le);
    let v = read_value(node, &mut r)?;
    if r.pos != size {
        return Err(format!("unity bundle: {} read {} of {size} bytes", node.ty, r.pos));
    }
    Ok(v)
}

// ---- the objects a mod carries ------------------------------------------

/// CLASS_ID.
pub mod class_id {
    pub const TEXTURE2D: i32 = 28;
    pub const TEXT_ASSET: i32 = 49;
    pub const ASSET_BUNDLE: i32 = 142;
    pub const TEXTURE2D_ARRAY: i32 = 187;
}

/// TEXTURE_FORMAT: Unity's TextureFormat values this reader decodes.
pub mod texture_format {
    pub const ALPHA8: i64 = 1;
    pub const RGB24: i64 = 3;
    pub const RGBA32: i64 = 4;
    pub const ARGB32: i64 = 5;
    pub const DXT1: i64 = 10;
    pub const DXT5: i64 = 12;
    pub const BC7: i64 = 25;
    pub const DXT1_CRUNCHED: i64 = 28;
    pub const DXT5_CRUNCHED: i64 = 29;
}

/// A picture, top row first.
#[derive(Clone, Debug, PartialEq)]
pub struct Rgba {
    pub width: usize,
    pub height: usize,
    pub data: Vec<u8>,
}

/// The `.resS` resolver: (path, offset, size) to bytes.
pub type Resource<'r> = &'r dyn Fn(&str, u64, u64) -> R<Vec<u8>>;

fn flip(px: &[u8], width: usize, height: usize) -> Vec<u8> {
    let row = width * 4;
    let mut out = vec![0u8; width * height * 4];
    for y in 0..height {
        out[(height - 1 - y) * row..(height - y) * row].copy_from_slice(&px[y * row..(y + 1) * row]);
    }
    out
}

fn mip_bytes(format: i64, w: usize, h: usize) -> usize {
    use texture_format::*;
    let blocks = w.div_ceil(4).max(1) * h.div_ceil(4).max(1);
    match format {
        DXT1 => blocks * 8,
        DXT5 | BC7 => blocks * 16,
        RGBA32 | ARGB32 => w * h * 4,
        RGB24 => w * h * 3,
        ALPHA8 => w * h,
        _ => 0,
    }
}

fn tex_wh(tex: &Value) -> (i64, i64) {
    (tex.field_num("m_Width").unwrap_or(0.0) as i64, tex.field_num("m_Height").unwrap_or(0.0) as i64)
}

/// mipLevelFor: the first mip no larger than `max_size` on its longer side, within the chain the texture carries.
pub fn mip_level_for(tex: &Value, max_size: f64) -> u32 {
    let count = tex.field_num("m_MipCount").or_else(|| tex.field_num("mipCount")).unwrap_or(1.0).max(1.0) as u32;
    let (w, h) = tex_wh(tex);
    let mut level = 0;
    while level < count - 1 && ((w >> level).max(h >> level) as f64) > max_size {
        level += 1;
    }
    level
}

/// mipSpan: where mip `level` starts in the image data, and its byte size.
pub fn mip_span(tex: &Value, level: u32) -> (usize, usize) {
    let f = tex.field_num("m_TextureFormat").unwrap_or(0.0) as i64;
    let (w, h) = tex_wh(tex);
    let at = |i: u32| ((w >> i).max(1) as usize, (h >> i).max(1) as usize);
    let offset = (0..level).map(|i| mip_bytes(f, at(i).0, at(i).1)).sum();
    (offset, mip_bytes(f, at(level).0, at(level).1))
}

fn name_of(tex: &Value) -> &str {
    tex.get("m_Name").and_then(Value::str).unwrap_or("")
}

/// The image data inline, else the stream's bytes `extra..extra + len` (None: its whole size).
fn stream_of(tex: &Value, resource: Option<Resource>, span: Option<(usize, usize)>) -> R<Option<Vec<u8>>> {
    let inline = tex.get("image data").and_then(Value::bytes).filter(|b| !b.is_empty());
    if let Some(b) = inline {
        return Ok(Some(match span {
            Some((o, n)) => b[o.min(b.len())..(o + n).min(b.len())].to_vec(),
            None => b.to_vec(),
        }));
    }
    let Some(st) = tex.get("m_StreamData") else { return Ok(None) };
    let size = st.field_num("size").unwrap_or(0.0);
    if size.is_nan() || size <= 0.0 {
        return Ok(None);
    }
    let path = st.get("path").and_then(Value::str).unwrap_or("");
    let Some(resource) = resource else {
        return Err(format!("unity bundle: {} streams from {path} and no resource resolver was given", name_of(tex)));
    };
    let offset = st.field_num("offset").unwrap_or(0.0) as u64;
    Ok(Some(match span {
        Some((o, n)) => resource(path, offset + o as u64, n as u64)?,
        None => resource(path, offset, size as u64)?,
    }))
}

/// decodeTexture2D: a parsed Texture2D as RGBA8, top row first, at the mip `max_size` asks for.
pub fn decode_texture2d(tex: &Value, resource: Option<Resource>, max_size: f64) -> R<Rgba> {
    use texture_format::*;
    let format = tex.field_num("m_TextureFormat").unwrap_or(0.0) as i64;
    let name = name_of(tex);
    if format == DXT1_CRUNCHED || format == DXT5_CRUNCHED {
        let crn = stream_of(tex, resource, None)?
            .filter(|b| !b.is_empty())
            .ok_or_else(|| format!("unity bundle: {name} carries no image data"))?;
        let u = unpack_unity_crunch(&crn, mip_level_for(tex, max_size) as usize)?;
        let (w, h) = (u.width as usize, u.height as usize);
        let px = dxt_decode(&u.blocks, w, h, u.dxt5)?;
        return Ok(Rgba { width: w, height: h, data: flip(&px, w, h) });
    }
    let level = mip_level_for(tex, max_size);
    let (mo, ms) = mip_span(tex, level);
    let (tw, th) = tex_wh(tex);
    let (width, height) = ((tw >> level).max(1) as usize, (th >> level).max(1) as usize);
    let src = stream_of(tex, resource, (level > 0).then_some((mo, ms)))?
        .ok_or_else(|| format!("unity bundle: {name} carries no image data"))?;
    let n = width * height;
    let raw_bpp = match format {
        RGBA32 | ARGB32 => 4,
        RGB24 => 3,
        ALPHA8 => 1,
        _ => 0,
    };
    if raw_bpp > 0 && src.len() < n * raw_bpp {
        return Err(format!(
            "unity bundle: {name} carries {} bytes for {width}x{height} at {raw_bpp} bytes a texel",
            src.len()
        ));
    }
    let rgba: Vec<u8> = match format {
        RGBA32 => src[..n * 4].to_vec(),
        ARGB32 => src[..n * 4].chunks(4).flat_map(|p| [p[1], p[2], p[3], p[0]]).collect(),
        RGB24 => src[..n * 3].chunks(3).flat_map(|p| [p[0], p[1], p[2], 255]).collect(),
        ALPHA8 => src[..n].iter().flat_map(|&a| [0, 0, 0, a]).collect(),
        DXT1 => dxt_decode(&src, width, height, false)?,
        DXT5 => dxt_decode(&src, width, height, true)?,
        BC7 => bc7_decode(&src, width, height)?,
        _ => return Err(format!("unity bundle: {name} is TextureFormat {format}, which this reader does not decode")),
    };
    Ok(Rgba { width, height, data: flip(&rgba, width, height) })
}

/// GRAPHICS_FORMAT: a Texture2DArray's GraphicsFormat as the TextureFormat decode it shares.
fn graphics_format(f: i64) -> Option<i64> {
    use texture_format::*;
    match f {
        4 | 8 => Some(RGBA32),
        96 | 97 => Some(DXT1),
        100 | 101 => Some(DXT5),
        108 | 109 => Some(BC7),
        _ => None,
    }
}

/// decodeTextureArray: every slice of a Texture2DArray, mip 0, top row first.
pub fn decode_texture_array(arr: &Value, resource: Option<Resource>) -> R<Vec<Rgba>> {
    let name = name_of(arr);
    let gf = arr.field_num("m_Format").unwrap_or(-1.0) as i64;
    let format = graphics_format(gf)
        .ok_or_else(|| format!("unity bundle: {name} is GraphicsFormat {gf}, which this reader does not decode"))?;
    let data = stream_of(arr, resource, None)?;
    let depth = arr.field_num("m_Depth").unwrap_or(0.0) as i32;
    let data = data.filter(|_| depth != 0).ok_or_else(|| format!("unity bundle: {name} carries no image data"))?;
    let size = arr.field_num("m_DataSize").filter(|&v| v != 0.0).unwrap_or(data.len() as f64);
    let per = (size / depth as f64).floor() as usize;
    let (w, h) = (arr.get("m_Width").cloned(), arr.get("m_Height").cloned());
    (0..depth as usize)
        .map(|i| {
            let slice = data[(i * per).min(data.len())..((i + 1) * per).min(data.len())].to_vec();
            let tex = Value::Object(vec![
                ("m_Name".into(), Value::Str(format!("{name}[{i}]"))),
                ("m_Width".into(), w.clone().unwrap_or(Value::Int(0))),
                ("m_Height".into(), h.clone().unwrap_or(Value::Int(0))),
                ("m_MipCount".into(), Value::Int(1)),
                ("m_TextureFormat".into(), Value::Int(format)),
                ("image data".into(), Value::Bytes(slice)),
            ]);
            decode_texture2d(&tex, None, f64::INFINITY)
        })
        .collect()
}

/// A texture in the bundle's index: its head's fields and where its object lies.
#[derive(Clone, Debug)]
pub struct TextureEntry {
    pub name: String,
    pub width: i64,
    pub height: i64,
    pub format: Option<i64>,
    pub mip_count: Option<i64>,
    pub filter_mode: Option<i64>,
    pub wrap_u: Option<i64>,
    asset: usize,
    object: usize,
}

/// A text asset: its bytes (a manifest's UTF-8 JSON, or a DLL).
#[derive(Clone, Debug)]
pub struct TextAsset {
    pub name: String,
    pub bytes: Vec<u8>,
}

impl TextAsset {
    pub fn text(&self) -> String {
        utf8(&self.bytes)
    }
}

/// A texture array's head.
#[derive(Clone, Debug)]
pub struct ArrayEntry {
    pub name: String,
    pub width: i64,
    pub height: i64,
    pub depth: i64,
    pub format: i64,
    asset: usize,
    object: usize,
}

/// readUnityBundle: the container, its serialized files, and its textures, text assets and texture arrays by name.
pub struct UnityBundle<S: ?Sized> {
    pub fs: UnityFs<S>,
    pub assets: Vec<(usize, SerializedFile)>,
    pub textures: Vec<TextureEntry>,
    pub text_assets: Vec<TextAsset>,
    pub arrays: Vec<ArrayEntry>,
    resources: HashMap<String, usize>,
    pub max_texture_size: f64,
}

fn as_i(v: &Value, k: &str) -> Option<i64> {
    v.field_num(k).map(|f| f as i64)
}

impl<S: ByteSource + ?Sized> UnityBundle<S> {
    /// `known` the texture list a stored index carries ((name, width, height) in object order): used only when it
    /// counts exactly the Texture2D objects the file holds.
    pub fn open(src: &S, max_texture_size: f64, known: Option<&[(String, i64, i64)]>) -> R<UnityBundle<S>> {
        let fs = UnityFs::open(src)?;
        let mut assets = Vec::new();
        let mut resources = HashMap::new();
        for (fi, f) in fs.files.iter().enumerate() {
            if looks_serialized(&fs.read(src, f, 0, 48)?, f.size) {
                let read = |o: u64, n: u64| fs.read(src, f, o, n);
                assets.push((fi, SerializedFile::parse(f.size, &read, &f.path)?));
            } else {
                resources.insert(f.path.clone(), fi);
            }
        }
        let mut b = UnityBundle {
            fs,
            assets,
            textures: Vec::new(),
            text_assets: Vec::new(),
            arrays: Vec::new(),
            resources,
            max_texture_size,
        };
        let mut tex_objects = Vec::new();
        for (ai, (_, a)) in b.assets.iter().enumerate() {
            for (oi, o) in a.objects.iter().enumerate() {
                if o.class_id == class_id::TEXTURE2D {
                    tex_objects.push((ai, oi));
                }
            }
        }
        // the texture arrays, by their heads; one this reader cannot read is not one of the mod's pictures
        for (ai, (_, a)) in b.assets.iter().enumerate() {
            for (oi, o) in a.objects.iter().enumerate() {
                if o.class_id != class_id::TEXTURE2D_ARRAY {
                    continue;
                }
                let Ok(h) = b.head_or_read(src, ai, oi, "image data") else { continue };
                b.arrays.push(ArrayEntry {
                    name: name_of(&h).to_string(),
                    width: as_i(&h, "m_Width").unwrap_or(0),
                    height: as_i(&h, "m_Height").unwrap_or(0),
                    depth: as_i(&h, "m_Depth").unwrap_or(0),
                    format: as_i(&h, "m_Format").unwrap_or(0),
                    asset: ai,
                    object: oi,
                });
            }
        }
        if let Some(known) = known.filter(|k| k.len() == tex_objects.len() && !tex_objects.is_empty()) {
            for (&(ai, oi), (name, width, height)) in tex_objects.iter().zip(known) {
                b.textures.push(TextureEntry {
                    name: name.clone(),
                    width: *width,
                    height: *height,
                    format: None,
                    mip_count: None,
                    filter_mode: None,
                    wrap_u: None,
                    asset: ai,
                    object: oi,
                });
            }
            return Ok(b);
        }
        for ai in 0..b.assets.len() {
            for oi in 0..b.assets[ai].1.objects.len() {
                match b.assets[ai].1.objects[oi].class_id {
                    class_id::TEXTURE2D => {
                        // the index reads each texture's head only and stops at its pixels
                        let t = b.head_or_read(src, ai, oi, "image data")?;
                        let settings = t.get("m_TextureSettings");
                        b.textures.push(TextureEntry {
                            name: name_of(&t).to_string(),
                            width: as_i(&t, "m_Width").unwrap_or(0),
                            height: as_i(&t, "m_Height").unwrap_or(0),
                            format: as_i(&t, "m_TextureFormat"),
                            mip_count: as_i(&t, "m_MipCount"),
                            filter_mode: settings.and_then(|s| as_i(s, "m_FilterMode")),
                            wrap_u: settings.and_then(|s| as_i(s, "m_WrapU")),
                            asset: ai,
                            object: oi,
                        });
                    }
                    class_id::TEXT_ASSET => {
                        let t = b.object_value(src, ai, oi)?;
                        b.text_assets.push(TextAsset {
                            name: name_of(&t).to_string(),
                            bytes: t.get("m_Script").and_then(Value::bytes).unwrap_or(&[]).to_vec(),
                        });
                    }
                    _ => {}
                }
            }
        }
        Ok(b)
    }

    /// An object parsed through its type tree.
    pub fn object_value(&self, src: &S, ai: usize, oi: usize) -> R<Value> {
        let (fi, a) = &self.assets[ai];
        let o = &a.objects[oi];
        let node = a.node_of(o)?;
        let bytes = self.fs.read(src, &self.fs.files[*fi], o.byte_start, o.byte_size as u64)?;
        read_object(&bytes, o.byte_size as usize, node, a.little_endian)
    }

    /// An object's top-level fields before `stop_at`, off the front of its body (2048 bytes); None when the front is
    /// not enough.
    pub fn object_head(&self, src: &S, ai: usize, oi: usize, stop_at: &str) -> R<Option<Value>> {
        let (fi, a) = &self.assets[ai];
        let o = &a.objects[oi];
        let node = a.node_of(o)?;
        let bytes = self.fs.read(src, &self.fs.files[*fi], o.byte_start, (o.byte_size as u64).min(2048))?;
        Ok(read_object_head(&bytes, node, a.little_endian, stop_at))
    }

    fn head_or_read(&self, src: &S, ai: usize, oi: usize, stop_at: &str) -> R<Value> {
        match self.object_head(src, ai, oi, stop_at)? {
            Some(v) => Ok(v),
            None => self.object_value(src, ai, oi),
        }
    }

    /// The bundle's `.resS` streams by path (or its last part).
    pub fn resource(&self, src: &S, path: &str, offset: u64, size: u64) -> R<Vec<u8>> {
        let base = &path[path.rfind('/').map_or(0, |i| i + 1)..];
        let fi = *self
            .resources
            .get(base)
            .or_else(|| self.resources.get(path))
            .ok_or_else(|| format!("unity bundle: resource {path} is not in the container"))?;
        let f = &self.fs.files[fi];
        if offset + size > f.size {
            return Err(format!("unity bundle: {path} stream {offset}+{size} runs past {} bytes", f.size));
        }
        self.fs.read(src, f, offset, size)
    }

    /// A texture decoded no larger than `max_size` (None: the bundle's): the mip that fits, else mip 0 box-filtered.
    pub fn texture_rgba(&self, src: &S, i: usize, max_size: Option<f64>) -> R<Rgba> {
        let t = &self.textures[i];
        let max = max_size.unwrap_or(self.max_texture_size);
        let tex = self.object_value(src, t.asset, t.object)?;
        let res = |p: &str, o: u64, n: u64| self.resource(src, p, o, n);
        let img = decode_texture2d(&tex, Some(&res), max)?;
        let long = img.width.max(img.height) as f64;
        if long <= max {
            return Ok(img);
        }
        let k = max / long;
        let (w, h, data) = resample_rgba(&img.data, img.width, img.height, img.width as f64 * k, img.height as f64 * k);
        Ok(Rgba { width: w, height: h, data })
    }

    /// A texture array's slices.
    pub fn array_layers(&self, src: &S, i: usize) -> R<Vec<Rgba>> {
        let a = &self.arrays[i];
        let v = self.object_value(src, a.asset, a.object)?;
        let res = |p: &str, o: u64, n: u64| self.resource(src, p, o, n);
        decode_texture_array(&v, Some(&res))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn versions_and_flag_sets() {
        assert_eq!(parse_unity_version("2019.4.40f1"), [2019, 4, 40]);
        assert_eq!(parse_unity_version("5.x.x"), [0, 0, 0]);
        assert!(!uses_new_archive_flags([2020, 3, 33]));
        assert!(uses_new_archive_flags([2020, 3, 34]));
        assert!(uses_new_archive_flags([2023, 0, 0]));
    }

    #[test]
    fn lzma_is_refused() {
        assert!(decompress(&[0; 4], 4, 1).unwrap_err().contains("LZMA"));
        assert!(decompress(&[0; 3], 4, 0).is_err());
    }
}
