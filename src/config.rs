//! Server settings: what can be changed, their limits, and the saved values.
//! Admins edit them in game (menu.rs); the file is `config/beyond_mortal/settings.txt`.
use std::collections::BTreeMap;
use std::sync::RwLock;

/// A number an admin can change. One with the range 0..=1 is a yes/no switch.
pub struct Field {
    pub key: &'static str,
    pub label: &'static str,
    pub default: i32,
    pub min: i32,
    pub max: i32,
}

/// One menu page: an enchantment, a core or the general settings.
pub struct Page {
    pub id: &'static str,
    pub title: &'static str,
    pub category: &'static str,
    /// The enchantment's highest level, 0 for pages that are not enchantments.
    pub levels: i32,
    pub fields: &'static [Field],
}

const fn field(key: &'static str, label: &'static str, default: i32, min: i32, max: i32) -> Field {
    Field { key, label, default, min, max }
}

const fn page(
    id: &'static str,
    title: &'static str,
    category: &'static str,
    levels: i32,
    fields: &'static [Field],
) -> Page {
    Page { id, title, category, levels, fields }
}

#[cfg(test)]
pub const CATEGORIES: [(&str, &str); 7] = [
    ("mining", "Mining and tools"),
    ("combat", "Sword and axe"),
    ("bow", "Bow and crossbow"),
    ("armor", "Armor and special"),
    ("gear", "Trident, rod, shield and mace"),
    ("core", "Limit Breaker cores"),
    ("general", "General"),
];

pub const PAGES: &[Page] = &[
    page("haste", "Haste", "mining", 3, &[]),
    page("motherlode", "Motherlode", "mining", 1, &[field("limit", "Most ores", 64, 2, 256)]),
    page("lumberjacks_wrath", "Lumberjack's Wrath", "mining", 1, &[
        field("limit", "Most logs", 128, 2, 512),
        field("leaves", "Clears the tree's leaves and roots", 1, 0, 1),
    ]),
    page("earthshaker", "Earthshaker", "mining", 1, &[field("radius", "Radius (1 = 3x3)", 1, 1, 3)]),
    page("dragons_breath_forge", "Dragon's Breath Forge", "mining", 1, &[]),
    page("void_pocket", "Void Pocket", "mining", 1, &[]),
    page("reapers_sweep", "Reaper's Sweep", "mining", 1, &[field("radius", "Radius (2 = 5x5)", 2, 1, 5)]),
    page("sages_insight", "Sage's Insight", "mining", 3, &[]),
    page("bloodthirst", "Bloodthirst", "combat", 3, &[field("heal", "Half hearts healed per level", 1, 1, 10)]),
    page("winters_bite", "Winter's Bite", "combat", 3, &[]),
    page("serpents_kiss", "Serpent's Kiss", "combat", 3, &[]),
    page("skyfall", "Skyfall", "combat", 3, &[field("chance", "Lightning chance % per level", 5, 1, 33)]),
    page("final_verdict", "Final Verdict", "combat", 3, &[
        field("bonus", "Extra damage % per level", 20, 1, 100),
        field("below", "Target health below %", 30, 1, 100),
    ]),
    page("headhunter", "Headhunter", "combat", 3, &[field("chance", "Chance % per level", 5, 1, 33)]),
    page("cornered_beast", "Cornered Beast", "combat", 3, &[
        field("bonus", "Extra damage % per level", 20, 1, 100),
        field("below", "Your health below %", 35, 1, 100),
    ]),
    page("starburst", "Starburst", "bow", 1, &[field("power", "Explosion size", 2, 1, 6)]),
    page("seekers_eye", "Seeker's Eye", "bow", 1, &[field("range", "Homing range", 8, 2, 24)]),
    page("arrow_storm", "Arrow Storm", "bow", 1, &[]),
    page("blink_shot", "Blink Shot", "bow", 1, &[field("cooldown", "Cooldown seconds", 5, 0, 60)]),
    page("deadeye", "Deadeye", "bow", 3, &[field("bonus", "Most extra damage % per level", 15, 1, 100)]),
    page("skyhook", "Skyhook", "bow", 3, &[]),
    page("owl_sight", "Owl Sight", "armor", 1, &[]),
    page("tidecaller", "Tidecaller", "armor", 1, &[]),
    page("titans_heart", "Titan's Heart", "armor", 3, &[]),
    page("phantom_step", "Phantom Step", "armor", 3, &[field("chance", "Dodge % per level", 5, 1, 33)]),
    page("moon_leap", "Moon Leap", "armor", 2, &[]),
    page("windrunner", "Windrunner", "armor", 3, &[]),
    page("meteor_crash", "Meteor Crash", "armor", 3, &[
        field("damage", "Damage per level", 2, 0, 20),
        field("radius", "Base radius", 2, 1, 8),
        field("players", "Hurts other players", 0, 0, 1),
    ]),
    page("comet_wings", "Comet Wings", "armor", 3, &[]),
    page("soulbound", "Soulbound", "armor", 1, &[]),
    page("maelstrom", "Maelstrom", "gear", 3, &[field("radius", "Base pull radius", 4, 1, 10)]),
    page("tidal_rush", "Tidal Rush", "gear", 3, &[]),
    page("grapple", "Grapple", "gear", 1, &[]),
    page("anglers_fortune", "Angler's Fortune", "gear", 3, &[field("chance", "Extra catch % per level", 15, 1, 33)]),
    page("bulwark", "Bulwark", "gear", 2, &[]),
    page("retaliation", "Retaliation", "gear", 3, &[field("damage", "Damage per level", 1, 1, 10)]),
    page("quake", "Quake", "gear", 3, &[]),
    page("sky_step", "Sky Step", "armor", 1, &[]),
    page("magnetism", "Magnetism", "armor", 3, &[field("radius", "Base radius", 3, 1, 10)]),
    page("ascension", "Ascension Core", "core", 0, &[
        field("max", "Highest level it can reach", 10, 2, 20),
        field("cost", "Anvil level cost", 30, 1, 39),
    ]),
    page("paradox", "Paradox Core", "core", 0, &[field("cost", "Anvil level cost", 10, 1, 39)]),
    page("boundless", "Boundless Core", "core", 0, &[
        field("cost", "Anvil level cost", 10, 1, 39),
        field("cap", "Highest anvil cost after it", 39, 1, 39),
    ]),
    page("general", "General", "general", 0, &[
        field("effects", "Particles and sounds", 1, 0, 1),
        field("cape", "Mortal's Crown red cape", 1, 0, 1),
        field("battle_axe", "Combat enchantments for the Battle Axe achievement", 3, 1, 8),
        field("hostile_only", "Homing and shockwave hit hostile mobs only", 1, 0, 1),
    ]),
];

static VALUES: RwLock<BTreeMap<String, i32>> = RwLock::new(BTreeMap::new());

pub fn find(id: &str) -> Option<&'static Page> {
    PAGES.iter().find(|p| p.id == id)
}

/// The range and default of `page.key`, with the built-in `enabled` and `max_level`.
fn rule(page: &Page, key: &str) -> Option<(i32, i32, i32)> {
    match key {
        "enabled" if page.id != "general" => Some((1, 0, 1)),
        "max_level" if page.levels > 1 => Some((page.levels, 1, page.levels)),
        _ => page
            .fields
            .iter()
            .find(|f| f.key == key)
            .map(|f| (f.default, f.min, f.max)),
    }
}

pub fn get(page: &str, key: &str) -> i32 {
    let Some((default, min, max)) = find(page).and_then(|p| rule(p, key)) else {
        return 0;
    };
    let values = VALUES.read().unwrap_or_else(|e| e.into_inner());
    // Nothing changed by an admin: no key to build.
    if values.is_empty() {
        return default;
    }
    values
        .get(&format!("{page}.{key}"))
        .map_or(default, |v| (*v).clamp(min, max))
}

pub fn enabled(page: &str) -> bool {
    get(page, "enabled") != 0
}

/// The level an enchantment really works at under these settings.
pub fn effective(name: &str, level: u32) -> u32 {
    match find(name) {
        Some(_) if !enabled(name) => 0,
        Some(p) if p.levels > 1 => level.min(get(name, "max_level") as u32),
        _ => level,
    }
}

/// Stores a value if the setting exists, clamped to its range.
pub fn set(page: &str, key: &str, value: i32) {
    if let Some((_, min, max)) = find(page).and_then(|p| rule(p, key)) {
        let mut values = VALUES.write().unwrap_or_else(|e| e.into_inner());
        values.insert(format!("{page}.{key}"), value.clamp(min, max));
    }
}

pub fn reset(page: &str) {
    let prefix = format!("{page}.");
    let mut values = VALUES.write().unwrap_or_else(|e| e.into_inner());
    values.retain(|k, _| !k.starts_with(&prefix));
}

pub fn parse(text: &str) {
    for line in text.lines() {
        if let Some((name, value)) = line.split_once('=')
            && let Some((page, key)) = name.trim().split_once('.')
            && let Ok(value) = value.trim().parse()
        {
            set(page, key, value);
        }
    }
}

pub fn text() -> String {
    let values = VALUES.read().unwrap_or_else(|e| e.into_inner());
    values.iter().map(|(k, v)| format!("{k}={v}\n")).collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn values_are_clamped_and_disabling_removes_levels() {
        parse("earthshaker.radius=99\nskyfall.max_level=2\nunknown.x=1\n");
        assert_eq!(get("earthshaker", "radius"), 3);
        assert_eq!(effective("skyfall", 3), 2);
        set("skyfall", "enabled", 0);
        assert_eq!(effective("skyfall", 3), 0);
        assert!(!text().contains("unknown"));
        reset("skyfall");
        assert_eq!(effective("skyfall", 3), 3);
    }

    #[test]
    fn every_page_has_a_category_and_valid_defaults() {
        for p in PAGES {
            assert!(CATEGORIES.iter().any(|c| c.0 == p.category), "{}", p.id);
            for f in p.fields {
                assert!((f.min..=f.max).contains(&f.default), "{}.{}", p.id, f.key);
            }
        }
    }
}
