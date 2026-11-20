//! The living world's seams the hosts will call (siteServed.js, remainsGoods.js, questData.js): the quest pack read
//! once from the install's data root, and a site's lay turned into the pieces to put down with the coin claims the
//! home's gold stacks carry (coinOrigin.js `coinMarked` as `{ kind: 'spoil', key }`).

use std::path::{Path, PathBuf};
use std::sync::OnceLock;

use dfo_rulesg::quest_pack::{QuestPack, TABLE_DIR};
use dfo_rulesg::site_served::SiteLay;
use serde_json::Value;

/// The install's data root: the folder beside the binary when it holds the quest pack's folders, else the repo's
/// root (a build run from the tree).
pub fn data_root(exe_dir: Option<&Path>) -> PathBuf {
    exe_dir
        .filter(|d| d.join(TABLE_DIR).is_dir())
        .map(Path::to_path_buf)
        .unwrap_or_else(|| Path::new(env!("CARGO_MANIFEST_DIR")).join("../../.."))
}

/// `loadQuestPack()`, once.
pub fn quest_pack() -> &'static QuestPack {
    static PACK: OnceLock<QuestPack> = OnceLock::new();
    PACK.get_or_init(|| {
        let exe = std::env::current_exe().ok();
        QuestPack::load(&data_root(exe.as_deref().and_then(Path::parent)))
    })
}

/// A gold stack's claim: the slot key of the home's roll entry, if it had one.
#[derive(Clone, Debug, PartialEq)]
pub struct SpoilClaim {
    pub key: Option<String>,
}

/// A site's lay put down: None while the home is asked (lay nothing yet), else the pieces (none where the home
/// refused), each home gold stack's claim registered in `claims`.
pub fn lay(site: SiteLay, claims: &mut Vec<SpoilClaim>) -> Option<Vec<Value>> {
    match site {
        SiteLay::Asking => None,
        SiteLay::Refused => Some(Vec::new()),
        SiteLay::Lay(pieces) => Some(
            pieces
                .into_iter()
                .map(|p| {
                    if let Some(key) = p.coin {
                        claims.push(SpoilClaim { key });
                    }
                    p.item
                })
                .collect(),
        ),
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use dfo_rulesg::site_served::LaidPiece;
    use serde_json::json;

    #[test]
    fn a_lay_registers_its_gold_claims() {
        let mut claims = Vec::new();
        assert_eq!(lay(SiteLay::Asking, &mut claims), None);
        assert_eq!(lay(SiteLay::Refused, &mut claims), Some(vec![]));
        let pieces = vec![
            LaidPiece { item: json!({"name": "gold"}), coin: Some(Some("g1".into())) },
            LaidPiece { item: json!({"name": "dagger"}), coin: None },
        ];
        assert_eq!(lay(SiteLay::Lay(pieces), &mut claims).map(|v| v.len()), Some(2));
        assert_eq!(claims, vec![SpoilClaim { key: Some("g1".into()) }]);
    }

    #[test]
    fn the_tree_is_the_data_root_without_an_install() {
        assert!(data_root(None).join(TABLE_DIR).is_dir());
        assert!(quest_pack().quest_count() > 0);
    }
}
