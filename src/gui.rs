//! The chest-style settings menu: what each screen shows and what a click means.
//! Vanilla containers, so players need no client mod. No game calls, so it is unit tested.
use crate::config::{self, CATEGORIES, Field, PAGES, Page};

#[derive(Clone, Debug, PartialEq)]
pub enum Action {
    Open(&'static str),
    Toggle(&'static str),
    Step { page: &'static str, key: &'static str, by: i32 },
    Reset(&'static str),
    Close,
    Nothing,
}

pub struct Button {
    pub slot: usize,
    pub icon: &'static str,
    pub name: String,
    pub lore: Vec<String>,
    pub color: &'static str,
    pub glint: bool,
    pub count: i32,
    pub left: Action,
    pub right: Action,
}

pub struct View {
    pub rows: u8,
    pub title: String,
    pub buttons: Vec<Button>,
}

/// Icon and one-line description of each page and category.
const ABOUT: &[(&str, &str, &str)] = &[
    ("mining", "diamond_pickaxe", "Ores, trees and harvests"),
    ("combat", "diamond_sword", "Melee enchantments"),
    ("bow", "bow", "Arrows with a twist"),
    ("armor", "diamond_chestplate", "Worn and kept powers"),
    ("core", "nether_star", "Push past vanilla limits"),
    ("general", "comparator", "Effects and targeting"),
    ("motherlode", "diamond_ore", "Breaks a whole ore vein"),
    ("lumberjacks_wrath", "iron_axe", "Fells a whole natural tree"),
    ("earthshaker", "iron_shovel", "Digs a wide square"),
    ("dragons_breath_forge", "blast_furnace", "Drops come out smelted"),
    ("void_pocket", "ender_chest", "Drops go to your inventory"),
    ("reapers_sweep", "diamond_hoe", "Harvests and replants an area"),
    ("sages_insight", "experience_bottle", "More XP from ores and mobs"),
    ("bloodthirst", "beetroot", "Heals you on hit"),
    ("winters_bite", "blue_ice", "Slows the target"),
    ("serpents_kiss", "spider_eye", "Poisons the target"),
    ("skyfall", "lightning_rod", "A chance of lightning"),
    ("final_verdict", "netherite_axe", "More damage to weakened targets"),
    ("headhunter", "skeleton_skull", "A chance to drop mob heads"),
    ("cornered_beast", "bone", "More damage when you are hurt"),
    ("starburst", "firework_rocket", "Arrows explode, blocks stay"),
    ("seekers_eye", "ender_eye", "Arrows curve toward mobs"),
    ("arrow_storm", "spectral_arrow", "Fires extra arrows"),
    ("blink_shot", "ender_pearl", "Teleports you to the arrow"),
    ("deadeye", "spyglass", "More damage at long range"),
    ("skyhook", "shulker_shell", "Lifts the target"),
    ("owl_sight", "golden_carrot", "Night vision"),
    ("tidecaller", "turtle_helmet", "Water breathing"),
    ("titans_heart", "golden_apple", "Extra hearts"),
    ("phantom_step", "phantom_membrane", "A chance to avoid damage"),
    ("moon_leap", "rabbit_foot", "Higher jumps"),
    ("windrunner", "feather", "Faster running"),
    ("meteor_crash", "magma_block", "Shockwave when you land hard"),
    ("comet_wings", "elytra", "Faster gliding"),
    ("soulbound", "totem_of_undying", "Kept when you die"),
    ("ascension", "nether_star", "Raises enchantments past their maximum"),
    ("paradox", "end_crystal", "Combines conflicting enchantments"),
    ("boundless", "anvil", "No more 'Too Expensive!'"),
];

pub fn about(id: &str) -> (&'static str, &'static str) {
    ABOUT
        .iter()
        .find(|a| a.0 == id)
        .map_or(("paper", ""), |a| (a.1, a.2))
}

pub fn button(slot: usize, icon: &'static str, name: impl Into<String>, color: &'static str, action: Action) -> Button {
    Button {
        slot,
        icon,
        name: name.into(),
        lore: Vec::new(),
        color,
        glint: false,
        count: 1,
        left: action.clone(),
        right: action,
    }
}

fn main_view() -> View {
    let slots = [10, 11, 12, 13, 14, 16];
    let mut buttons: Vec<Button> = CATEGORIES
        .iter()
        .zip(slots)
        .map(|((id, title), slot)| {
            let (icon, text) = about(id);
            let mut b = button(slot, icon, *title, "gold", Action::Open(id));
            b.lore = vec![text.into(), "Click to open".into()];
            b
        })
        .collect();
    buttons.push(button(22, "barrier", "Close", "red", Action::Close));
    View { rows: 3, title: "Beyond Mortal".into(), buttons }
}

fn category_view(id: &'static str, title: &str) -> View {
    let mut buttons: Vec<Button> = PAGES
        .iter()
        .filter(|p| p.category == id)
        .enumerate()
        .map(|(i, p)| {
            let on = config::enabled(p.id);
            let (icon, text) = about(p.id);
            // Two rows of seven, inside a one-slot border.
            let slot = 10 + i % 7 + 9 * (i / 7);
            let icon = if on { icon } else { "gray_dye" };
            let mut b = button(slot, icon, p.title, if on { "green" } else { "gray" }, Action::Nothing);
            b.glint = on;
            b.lore = vec![
                text.into(),
                if on { "Status: ON".into() } else { "Status: OFF".into() },
                "Left-click: turn on or off".into(),
                "Right-click: settings".into(),
            ];
            b.left = Action::Toggle(p.id);
            b.right = Action::Open(p.id);
            b
        })
        .collect();
    buttons.push(button(27, "arrow", "Back", "yellow", Action::Open("main")));
    buttons.push(button(35, "barrier", "Close", "red", Action::Close));
    View { rows: 4, title: title.into(), buttons }
}

/// The rows of a settings page: the switch, the level cap, then the page's own numbers.
fn settings(page: &'static Page) -> Vec<(&'static str, &'static str, i32, i32)> {
    let mut rows = Vec::new();
    if page.id != "general" {
        rows.push(("enabled", "Enabled", 0, 1));
    }
    if page.levels > 1 {
        rows.push(("max_level", "Highest working level", 1, page.levels));
    }
    rows.extend(page.fields.iter().map(|f: &Field| (f.key, f.label, f.min, f.max)));
    rows
}

fn page_view(page: &'static Page) -> View {
    let rows = settings(page);
    let mut buttons = Vec::new();
    for (i, (key, label, min, max)) in rows.iter().copied().enumerate() {
        let at = 9 * i;
        let value = config::get(page.id, key);
        if (min, max) == (0, 1) {
            let on = value != 0;
            let flip = Action::Step { page: page.id, key, by: if on { -1 } else { 1 } };
            let icon = if on { "lime_dye" } else { "gray_dye" };
            let color = if on { "green" } else { "gray" };
            let state = if on { "ON" } else { "OFF" };
            let mut b = button(at + 4, icon, format!("{label}: {state}"), color, flip);
            b.lore = vec!["Click to switch".into()];
            buttons.push(b);
            continue;
        }
        let step = |slot, icon, name: &str, color, by| {
            let mut b = button(slot, icon, name, color, Action::Step { page: page.id, key, by });
            b.right = Action::Step { page: page.id, key, by: by * 10 };
            b.lore = vec!["Right-click: by 10".into()];
            b
        };
        buttons.push(step(at + 2, "red_concrete", "-1", "red", -1));
        let mut shown = button(at + 4, "paper", format!("{label}: {value}"), "aqua", Action::Nothing);
        shown.lore = vec![format!("From {min} to {max}")];
        shown.count = value.clamp(1, 9999);
        buttons.push(shown);
        buttons.push(step(at + 6, "lime_concrete", "+1", "green", 1));
    }
    let bar = 9 * rows.len().max(1);
    let back = if page.id == "general" { "main" } else { page.category };
    let (icon, text) = about(page.id);
    let mut head = button(bar + 4, icon, page.title, "gold", Action::Nothing);
    head.lore = vec![text.into(), "Changes save at once".into()];
    buttons.push(button(bar, "arrow", "Back", "yellow", Action::Open(back)));
    buttons.push(head);
    buttons.push(button(bar + 6, "water_bucket", "Restore defaults", "aqua", Action::Reset(page.id)));
    buttons.push(button(bar + 8, "barrier", "Close", "red", Action::Close));
    View { rows: rows.len() as u8 + 1, title: page.title.into(), buttons }
}

/// The screen for "main", a category or a page.
pub fn view(name: &str) -> View {
    if let Some((id, title)) = CATEGORIES.iter().find(|c| c.0 == name && c.0 != "general") {
        return category_view(id, title);
    }
    config::find(name).map_or_else(main_view, page_view)
}

fn quote(text: &str) -> String {
    format!("\"{}\"", text.replace('\\', "\\\\").replace('"', "\\\""))
}

fn line(text: &str, color: &str) -> String {
    format!(r#"{{"text":{},"color":"{color}","italic":false}}"#, quote(text))
}

/// The button as item data in text form.
pub fn item(b: &Button) -> String {
    let lore: Vec<String> = b.lore.iter().map(|l| line(l, "gray")).collect();
    let glint = if b.glint { "true" } else { "false" };
    format!(
        r#"{{"id":"minecraft:{}","count":{},"components":{{"minecraft:custom_name":{},"minecraft:lore":[{}],"minecraft:enchantment_glint_override":{glint},"minecraft:tooltip_display":{{"hidden_components":["minecraft:attribute_modifiers","minecraft:enchantments","minecraft:stored_enchantments"]}}}}}}"#,
        b.icon,
        b.count.min(99),
        line(&b.name, b.color),
        lore.join(",")
    )
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::collections::HashSet;

    fn names() -> Vec<&'static str> {
        let mut names = vec!["main"];
        names.extend(CATEGORIES.iter().map(|c| c.0));
        names.extend(PAGES.iter().map(|p| p.id));
        names
    }

    #[test]
    fn every_screen_fits_and_its_items_parse() {
        let settings = names().into_iter().map(|n| (n, view(n)));
        let guides = crate::guide::screens().into_iter().map(|n| (n, crate::guide::view(n, true)));
        for (name, view) in settings.chain(guides) {
            assert!((1..=6).contains(&view.rows), "{name}");
            let mut used = HashSet::new();
            for b in &view.buttons {
                assert!(b.slot < 9 * usize::from(view.rows), "{name} {}", b.slot);
                assert!(used.insert(b.slot), "{name} uses slot {} twice", b.slot);
                assert!(mod_api::parse_snbt(&item(b)).is_ok(), "{name} {}", b.name);
            }
        }
    }

    #[test]
    fn every_page_has_an_icon() {
        for name in names().into_iter().skip(1) {
            assert!(!about(name).1.is_empty(), "{name}");
        }
    }
}
