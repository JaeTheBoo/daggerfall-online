//! The enemies a mod adds (`src/characters/enemy/customEnemies.js`): each id's career template (a name and its
//! loader) and the functions that name a custom enemy, the newest asked first.

use std::collections::BTreeMap;

/// A custom career: its name and what loads it.
pub struct CustomCareer {
    pub name: String,
    pub load: Box<dyn Fn() -> serde_json::Value>,
}

/// A function that names an enemy id, or answers None.
pub type EnemyNamer = Box<dyn Fn(f64) -> Option<String>>;

/// The registry (`src/characters/enemy/customEnemies.js`'s module state).
#[derive(Default)]
pub struct CustomEnemies {
    careers: BTreeMap<i64, CustomCareer>,
    names: Vec<EnemyNamer>,
}

impl CustomEnemies {
    /// `registerCustomCareerTemplate`: the career of enemy `id` (a later one replaces it).
    pub fn register_career(&mut self, id: i64, career: CustomCareer) {
        self.careers.insert(id, career);
    }

    /// `customCareerTemplate`.
    pub fn career(&self, id: i64) -> Option<&CustomCareer> {
        self.careers.get(&id)
    }

    /// `customEnemyIds`: the ids with a career, ascending.
    pub fn ids(&self) -> Vec<i64> {
        self.careers.keys().copied().collect()
    }

    /// `registerCustomEnemyName`: a namer asked before every earlier one.
    pub fn register_name(&mut self, f: EnemyNamer) {
        self.names.insert(0, f);
    }

    /// `customEnemyName`: the first non-empty name a namer gives.
    pub fn name(&self, id: f64) -> Option<String> {
        self.names.iter().find_map(|f| f(id).filter(|n| !n.is_empty()))
    }

    /// `clearCustomEnemies`.
    pub fn clear(&mut self) {
        self.careers.clear();
        self.names.clear();
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn newest_namer_first_and_ids_sorted() {
        let mut c = CustomEnemies::default();
        c.register_career(300, CustomCareer { name: "b".into(), load: Box::new(|| serde_json::json!({})) });
        c.register_career(200, CustomCareer { name: "a".into(), load: Box::new(|| serde_json::json!(1)) });
        assert_eq!(c.ids(), vec![200, 300]);
        assert_eq!((c.career(200).map(|k| (k.load)())), Some(serde_json::json!(1)));
        c.register_name(Box::new(|id| (id == 200.0).then(|| "Old".to_owned())));
        c.register_name(Box::new(|id| (id == 200.0).then(String::new)));
        c.register_name(Box::new(|id| (id == 300.0).then(|| "New".to_owned())));
        assert_eq!(c.name(200.0).as_deref(), Some("Old"));
        assert_eq!(c.name(300.0).as_deref(), Some("New"));
        assert_eq!(c.name(1.0), None);
        c.clear();
        assert!(c.ids().is_empty() && c.name(200.0).is_none());
    }
}
