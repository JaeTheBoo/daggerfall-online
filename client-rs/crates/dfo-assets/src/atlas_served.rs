//! Port of src/world/atlas/atlasServed.js: a block name as the layout would serve it - BLOCKS.BSA's alternate match
//! first (`check_name`), then a record of BLOCKS.BSA stands, and a name past it (an index the world-data door
//! assigned) stands only where the door serves its content. The door's own law (`worldDataServesBlock`) is the
//! caller's `serves`: the world-data replacement layer is not ported.

use crate::blocks::BlocksFile;

/// What the resolve reads of a blocks file: BlocksFile's `checkName`, `getBlockIndex` and `count`.
pub trait BlockNames {
    fn check_name(&self, name: &str) -> String;
    /// A name's index: a record of BLOCKS.BSA below `count`, an index the door assigned at or past it.
    fn block_index(&self, name: &str) -> Option<usize>;
    fn count(&self) -> usize;
}

impl BlockNames for BlocksFile<'_> {
    fn check_name(&self, name: &str) -> String {
        BlocksFile::check_name(self, name)
    }
    fn block_index(&self, name: &str) -> Option<usize> {
        BlocksFile::block_index(self, name)
    }
    fn count(&self) -> usize {
        BlocksFile::count(self)
    }
}

/// `servedBlockOf(blocks)(name)`: the name it serves under, or "" where nothing would read.
pub fn served_block_of(blocks: &dyn BlockNames, name: &str, serves: &dyn Fn(&str) -> bool) -> String {
    let canon = blocks.check_name(name);
    if canon.is_empty() {
        return canon;
    }
    match blocks.block_index(&canon) {
        Some(i) if i < blocks.count() || serves(&canon) => canon,
        _ => String::new(),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    struct Made;
    impl BlockNames for Made {
        fn check_name(&self, name: &str) -> String {
            if name.starts_with("NONE") {
                String::new()
            } else {
                name.replace("ALT", "RMB")
            }
        }
        fn block_index(&self, name: &str) -> Option<usize> {
            match name {
                "A.RMB" => Some(0),
                "PAST.RMB" | "SERVED.RMB" => Some(5),
                _ => None,
            }
        }
        fn count(&self) -> usize {
            2
        }
    }

    #[test]
    fn a_name_is_served_by_the_bsa_or_the_door() {
        let serves = |n: &str| n == "SERVED.RMB";
        assert_eq!(served_block_of(&Made, "A.ALT", &serves), "A.RMB");
        assert_eq!(served_block_of(&Made, "SERVED.RMB", &serves), "SERVED.RMB");
        assert_eq!(served_block_of(&Made, "PAST.RMB", &serves), "");
        assert_eq!(served_block_of(&Made, "GONE.RMB", &serves), "");
        assert_eq!(served_block_of(&Made, "NONE.RMB", &serves), "");
    }
}
