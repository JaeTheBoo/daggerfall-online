//! `src/systems/bookshelf.js`: a library's, guild hall's or temple's bookshelf (DaggerfallBookshelf.cs): ten draws
//! from the shelf books, the untitled ones dropped, and who may read them.

use serde_json::Value;

/// `BOOKSHELF_CAPACITY`.
pub const BOOKSHELF_CAPACITY: usize = 10;
/// `src/world/buildingNames.js` BUILDING_TYPES: Library, GuildHall, Temple.
pub const LIBRARY: f64 = 10.0;
pub const GUILD_HALL: f64 = 11.0;
pub const TEMPLE: f64 = 14.0;
/// The refusal for a non-member (`accessMembersOnly`).
pub const MEMBERS_ONLY_TEXT: &str = "You need to be a member of sufficient rank to access this.";

/// `populateBookshelf(rolls)`: `draw()` is `src/systems/books.js` getShelfBookID; `title(id)` is bookTitle.
pub fn populate_bookshelf(mut draw: impl FnMut() -> Value, title: impl Fn(&Value) -> Option<String>) -> Vec<Value> {
    (0..BOOKSHELF_CAPACITY).map(|_| draw()).filter(|id| title(id).is_some_and(|t| !t.is_empty())).collect()
}

/// `isBookshelfBuilding`.
pub fn is_bookshelf_building(building_type: f64) -> bool {
    building_type == LIBRARY || building_type == GUILD_HALL || building_type == TEMPLE
}

/// `bookshelfAccess`: a guild hall's or temple's shelf needs the guild's library access (`can_access`: None for no
/// guild, else `canAccessLibrary(guild, membership)`). The refusal's text, or None when allowed.
pub fn bookshelf_access(building_type: f64, can_access: Option<bool>) -> Option<&'static str> {
    let guarded = building_type == GUILD_HALL || building_type == TEMPLE;
    (guarded && can_access != Some(true)).then_some(MEMBERS_ONLY_TEXT)
}

/// `bookshelfTitles(books)`.
pub fn bookshelf_titles(books: &[Value], title: impl Fn(&Value) -> Option<String>) -> Vec<String> {
    books.iter().map(|id| title(id).unwrap_or_default()).collect()
}
