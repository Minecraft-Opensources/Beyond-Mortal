//! The player guide: what each enchantment does, what it goes on and how to get it, the
//! core recipes and the achievements. Open to everyone. No game calls, so it is unit tested.
use crate::config::{self, Page};
use crate::gui::{Action, Button, View, about, button, layout};

pub const MAIN: &str = "guide";
const GET: &str = "guide:get";
const AWARDS: &str = "guide:awards";

/// (screen, core, centre, corners, edges), matching the recipes in data/.
const RECIPES: [(&str, &str, &str, &str, &str); 3] = [
    ("guide:ascension", "ascension", "nether_star", "netherite_ingot", "blaze_rod"),
    ("guide:paradox", "paradox", "ender_eye", "amethyst_block", "echo_shard"),
    ("guide:boundless", "boundless", "anvil", "diamond_block", "emerald_block"),
];

/// What an enchantment goes on, and the items the enchanting table offers it to.
fn goes_on(id: &str) -> (&'static str, &'static str) {
    match id {
        "motherlode" | "dragons_breath_forge" => ("Pickaxes", "Pickaxes"),
        "lumberjacks_wrath" => ("Axes", "Axes"),
        "earthshaker" => ("Pickaxes and shovels", "Pickaxes and shovels"),
        "void_pocket" => ("Mining tools", "Mining tools"),
        "reapers_sweep" => ("Hoes", "Hoes"),
        "haste" => ("Pickaxes, axes, shovels, hoes", "Mining tools"),
        "sages_insight" => ("Weapons and mining tools", "Weapons and mining tools"),
        "skyfall" => ("Swords, axes, spears, maces", "Swords, spears and axes"),
        "bloodthirst" | "winters_bite" | "serpents_kiss" | "final_verdict" | "headhunter"
        | "cornered_beast" => ("Swords, axes, spears, maces", "Swords and spears"),
        "starburst" | "seekers_eye" | "arrow_storm" | "blink_shot" | "deadeye" | "skyhook" => {
            ("Bows and crossbows", "Bows and crossbows")
        }
        "owl_sight" | "tidecaller" => ("Helmets", "Helmets"),
        "titans_heart" | "phantom_step" => ("Chestplates", "Chestplates"),
        "moon_leap" | "meteor_crash" => ("Boots", "Boots"),
        "windrunner" => ("Leggings", "Leggings"),
        "comet_wings" => ("Elytra", ""),
        "maelstrom" | "tidal_rush" => ("Tridents", "Tridents"),
        "grapple" | "anglers_fortune" => ("Fishing rods", "Fishing rods"),
        "bulwark" | "retaliation" => ("Shields", ""),
        "quake" => ("Maces", "Maces"),
        "sky_step" => ("Boots", "Boots"),
        "magnetism" => ("Leggings", "Leggings"),
        "soulbound" => ("Almost anything", ""),
        _ => ("", ""),
    }
}

/// Where an enchantment's book is common in chests, matching tools/gen_data.py.
fn home(id: &str) -> &'static str {
    match id {
        "maelstrom" | "tidal_rush" | "grapple" | "anglers_fortune" | "motherlode" | "lumberjacks_wrath" | "earthshaker" | "reapers_sweep" | "sages_insight"
        | "haste" | "tidecaller" | "windrunner" | "moon_leap" | "winters_bite" | "bloodthirst"
        | "arrow_storm" | "deadeye" => "Overworld",
        "dragons_breath_forge" | "serpents_kiss" | "final_verdict" | "headhunter"
        | "cornered_beast" | "starburst" | "titans_heart" | "meteor_crash" | "bulwark"
        | "retaliation" | "quake" => "Nether",
        _ => "End",
    }
}

/// The numbers, as the server has them set.
fn detail(id: &str) -> Vec<String> {
    let n = |key: &str| config::get(id, key);
    match id {
        "maelstrom" => vec!["Throw it: mobs near the hit are pulled in".into()],
        "tidal_rush" => vec!["Dolphin's grace while in water".into()],
        "grapple" => vec!["Cast at a block or mob, then reel in".into()],
        "anglers_fortune" => vec![format!("{}% per level for a second catch", n("chance"))],
        "bulwark" | "retaliation" => vec!["Works when your shield blocks a hit".into()],
        "quake" => vec!["Strike after falling a short way".into()],
        "sky_step" => vec!["Press jump again in the air".into()],
        "magnetism" => vec!["Sneak to switch it off".into()],
        "haste" => vec!["Haste I / II / III while held".into()],
        "motherlode" => vec![format!("Up to {} ores. Sneak to mine one", n("limit"))],
        "lumberjacks_wrath" => vec![
            format!("Natural trees only, up to {} logs", n("limit")),
            "Player builds are never felled".into(),
        ],
        "earthshaker" => vec![format!("{0}x{0} area. Sneak to dig one", 2 * n("radius") + 1)],
        "reapers_sweep" => vec![format!("{0}x{0} of ripe crops", 2 * n("radius") + 1)],
        "sages_insight" => vec!["1.25x / 1.5x / 1.75x XP".into()],
        "bloodthirst" => vec![format!("Heals {} half hearts per level", n("heal"))],
        "winters_bite" => vec!["Slowness II for 2 / 3 / 4 s".into()],
        "serpents_kiss" => vec!["Poison for 3 / 5 / 7 s".into()],
        "skyfall" => vec![format!("{}% chance per level", n("chance"))],
        "final_verdict" => vec![format!("+{}% per level below {}% health", n("bonus"), n("below"))],
        "headhunter" => vec![format!("{}% chance per level", n("chance"))],
        "cornered_beast" => vec![format!("+{}% per level below {}% of your health", n("bonus"), n("below"))],
        "blink_shot" => vec![format!("{} s cooldown", n("cooldown"))],
        "deadeye" => vec![format!("Up to +{}% per level at 40 blocks", n("bonus"))],
        "titans_heart" => vec!["+2 hearts per level".into()],
        "phantom_step" => vec![format!("{}% chance per level", n("chance"))],
        "meteor_crash" => vec!["Land from high enough to take damage".into()],
        _ => Vec::new(),
    }
}

fn numeral(level: i32) -> &'static str {
    ["I", "II", "III"].get((level - 1).max(0) as usize).copied().unwrap_or("III")
}

fn entry(slot: usize, page: &'static Page, have: &[&str]) -> Button {
    let on = config::enabled(page.id);
    let (_, text) = about(page.id);
    let (fits, table) = goes_on(page.id);
    let max = if page.levels > 1 { config::get(page.id, "max_level") } else { 1 };
    // A plain book until the player collects it, then an enchanted one. Grey when switched off.
    let collected = have.contains(&page.id);
    let icon = match (on, collected) {
        (false, _) => "gray_dye",
        (true, true) => "enchanted_book",
        (true, false) => "book",
    };
    let mut b = button(slot, icon, page.title, if on { "gold" } else { "gray" }, Action::Nothing);
    b.glint = on && collected;
    if collected {
        b.name = format!("\u{2714} {}", page.title);
        b.color = "green";
    }
    b.lore.push(if collected { "Collected".into() } else { "Not collected yet".into() });
    b.lore.push(text.into());
    b.lore.extend(detail(page.id));
    b.lore.push(format!("Goes on: {fits}"));
    b.lore.push(format!("Highest level: {}", numeral(max)));
    if table.is_empty() {
        b.lore.push("Get: enchanted book + anvil".into());
        b.lore.push("Books: librarians, structure chests".into());
        b.lore.push("Two equal books make the next level".into());
    } else {
        b.lore.push(format!("Enchanting table: {table}"));
        b.lore.push("Also: librarians, structure chests,".into());
        b.lore.push("fishing, anvil".into());
    }
    b.lore.push(format!("Chest books: common in the {}", home(page.id)));
    if !on {
        b.lore.push("Turned off on this server".into());
    }
    b
}

fn info(slot: usize, icon: &'static str, name: &str, color: &'static str, lore: &[&str]) -> Button {
    let mut b = button(slot, icon, name, color, Action::Nothing);
    b.lore = lore.iter().map(|l| (*l).to_owned()).collect();
    b
}

fn link(slot: usize, icon: &'static str, name: &str, text: &str, to: &'static str) -> Button {
    let mut b = button(slot, icon, name, "gold", Action::Open(to));
    b.lore = vec![text.into(), "Click to open".into()];
    b
}

/// Back and close along the bottom row.
fn with_footer(mut buttons: Vec<Button>, rows: u8, title: &str) -> View {
    let bar = 9 * usize::from(rows - 1);
    buttons.push(button(bar, "arrow", "Back", "yellow", Action::Open(MAIN)));
    buttons.push(button(bar + 8, "barrier", "Close", "red", Action::Close));
    View { rows, title: title.into(), buttons }
}

/// Every enchantment and core on one screen.
fn main_view(operator: bool, have: &[&str]) -> View {
    let mut buttons: Vec<Button> = layout()
        .into_iter()
        .map(|(slot, p)| {
            if p.category != "core" {
                return entry(slot, p, have);
            }
            let (icon, text) = about(p.id);
            link(slot, icon, p.title, text, RECIPES.iter().find(|r| r.1 == p.id).map_or(MAIN, |r| r.0))
        })
        .collect();
    buttons.push(link(45, "knowledge_book", "How to get enchantments", "Table, villagers, loot", GET));
    buttons.push(link(46, "netherite_helmet", "Achievements and crown", "The final reward", AWARDS));
    let total = layout().iter().filter(|(_, p)| p.category != "core").count();
    let got = layout().iter().filter(|(_, p)| have.contains(&p.id)).count();
    let count = format!("Collected {got} of {total}");
    buttons.push(info(49, "oak_sign", &count, "yellow", &["Hover over an item to read about it"]));
    buttons.push(button(53, "barrier", "Close", "red", Action::Close));
    if operator {
        let mut settings = link(52, "comparator", "Current settings", "Operators only", "main");
        settings.color = "red";
        buttons.push(settings);
    }
    View { rows: 6, title: "Beyond Mortal guide".into(), buttons }
}

/// A crafting grid: corners, edges and centre where they go, then the result.
fn recipe_view(core: &str, centre: &'static str, corner: &'static str, edge: &'static str) -> View {
    let grid = [2, 3, 4, 11, 12, 13, 20, 21, 22];
    let mut buttons: Vec<Button> = grid
        .iter()
        .enumerate()
        .map(|(i, &slot)| {
            let item = match i {
                4 => centre,
                0 | 2 | 6 | 8 => corner,
                _ => edge,
            };
            info(slot, item, &words(item), "white", &[])
        })
        .collect();
    buttons.push(info(14, "crafting_table", "Crafting table", "gray", &["Arrange like this"]));
    let title = config::find(core).map_or("", |p| p.title);
    let cost = config::get(core, "cost");
    let use_text = match core {
        "ascension" => "Raises maxed enchantments by one",
        "paradox" => "Then add conflicting enchantments",
        _ => "Anvil costs stay affordable",
    };
    let mut result = info(16, "echo_shard", title, "light_purple", &[use_text]);
    result.glint = true;
    result.lore.push("Put your item and the core in an anvil".into());
    result.lore.push(format!("Costs {cost} levels"));
    if core == "ascension" {
        result.lore.push(format!("Highest level: {}", config::get(core, "max")));
    }
    if !config::enabled(core) {
        result.lore.push("Turned off on this server".into());
    }
    buttons.push(result);
    with_footer(buttons, 4, title)
}

fn words(item: &str) -> String {
    let mut name = item.replace('_', " ");
    if let Some(first) = name.get_mut(0..1) {
        first.make_ascii_uppercase();
    }
    name
}

fn get_view() -> View {
    let buttons = vec![
        info(10, "enchanting_table", "Enchanting table", "gold", &[
            "New enchantments are offered with vanilla ones",
            "15 bookshelves give the best offers",
        ]),
        info(11, "emerald", "Librarian villagers", "gold", &["Some sell their enchanted books"]),
        info(12, "chest", "Overworld chests", "green", &[
            "Dungeons, mineshafts, temples, strongholds,",
            "shipwrecks, trial chambers, mansions and more",
        ]),
        info(13, "netherrack", "Nether chests", "red", &["Fortresses, bastions, ruined portals"]),
        info(14, "end_stone", "End chests", "light_purple", &["End cities have the best odds",
            "Each dimension has its own common books"]),
        info(15, "fishing_rod", "Fishing", "aqua", &["A rare treasure catch"]),
        info(16, "anvil", "Anvil", "gold", &["Put an enchanted book on your item"]),
    ];
    with_footer(buttons, 3, "How to get enchantments")
}

fn awards_view() -> View {
    let needed = format!("Hold an axe with {} combat enchantments", config::get("general", "battle_axe"));
    let buttons = vec![
        info(10, "enchanted_book", "One per enchantment", "gold", &["Hold the item or its book"]),
        info(11, "echo_shard", "One per core", "gold", &["Craft the core"]),
        info(12, "netherite_axe", "Battle Axe", "gold", &[&needed, "Efficiency and the like do not count"]),
        info(14, "nether_star", "Beyond Mortal", "light_purple", &["Earn every other achievement"]),
        info(16, "netherite_helmet", "Mortal's Crown", "gold", &[
            "The reward for Beyond Mortal, given once",
            "A gold ring and a red cape of light",
        ]),
    ];
    with_footer(buttons, 3, "Achievements and crown")
}

/// Whether a screen belongs to the guide, which anyone may use.
pub fn is_guide(screen: &str) -> bool {
    screen.starts_with(MAIN)
}

/// `have` holds the ids of the enchantments this player has collected.
pub fn view(screen: &str, operator: bool, have: &[&str]) -> View {
    if let Some((_, core, centre, corner, edge)) = RECIPES.iter().find(|r| r.0 == screen) {
        return recipe_view(core, centre, corner, edge);
    }
    match screen {
        GET => get_view(),
        AWARDS => awards_view(),
        _ => main_view(operator, have),
    }
}

/// Every guide screen.
#[cfg(test)]
pub fn screens() -> Vec<&'static str> {
    let mut all = vec![MAIN, GET, AWARDS];
    all.extend(RECIPES.iter().map(|r| r.0));
    all
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::config::PAGES;

    #[test]
    fn every_enchantment_is_explained() {
        for p in PAGES.iter().filter(|p| p.levels > 0) {
            assert!(!goes_on(p.id).0.is_empty(), "{}", p.id);
        }
    }

    #[test]
    fn shown_recipes_match_the_data_files() {
        for (_, core, centre, corner, edge) in RECIPES {
            let path = format!("{}/data/beyond_mortal/recipe/{core}_core.json", env!("CARGO_MANIFEST_DIR"));
            let text = std::fs::read_to_string(path).unwrap();
            for (key, item) in [("C", corner), ("E", edge), ("M", centre)] {
                assert!(text.contains(&format!("\"{key}\": \"minecraft:{item}\"")), "{core} {key}");
            }
        }
    }

    #[test]
    fn the_first_screen_shows_every_enchantment_and_core() {
        let names: Vec<String> = view(MAIN, false, &[]).buttons.into_iter().map(|b| b.name).collect();
        for p in PAGES.iter().filter(|p| p.category != "general") {
            assert!(names.iter().any(|n| n == p.title), "{}", p.id);
        }
    }

    #[test]
    fn book_homes_match_the_chest_tables() {
        for dimension in ["Overworld", "Nether", "End"] {
            let path = format!(
                "{}/data/beyond_mortal/loot_table/chest_book_{}.json",
                env!("CARGO_MANIFEST_DIR"),
                dimension.to_lowercase()
            );
            let text = std::fs::read_to_string(path).unwrap();
            let common: Vec<&str> = text
                .split("\"minecraft:item\"")
                .filter(|entry| entry.contains("\"weight\": 10"))
                .collect();
            for p in PAGES.iter().filter(|p| p.levels > 0) {
                let listed = common.iter().any(|e| e.contains(&format!(":{}\"", p.id)));
                assert_eq!(listed, home(p.id) == dimension, "{} {dimension}", p.id);
            }
        }
    }

    #[test]
    fn collected_enchantments_are_ticked_and_counted() {
        let names: Vec<String> = view(MAIN, false, &["skyfall"]).buttons.into_iter().map(|b| b.name).collect();
        assert!(names.iter().any(|n| n == "\u{2714} Skyfall"));
        assert!(names.iter().any(|n| n == "Collected 1 of 39"));
    }

    #[test]
    fn a_book_turns_enchanted_once_collected() {
        let icon = |have: &[&str]| {
            view(MAIN, false, have).buttons.into_iter().find(|b| b.name.ends_with("Skyfall")).unwrap().icon
        };
        assert_eq!(icon(&[]), "book");
        assert_eq!(icon(&["skyfall"]), "enchanted_book");
    }

    #[test]
    fn only_operators_see_the_settings_button() {
        let has = |op| view(MAIN, op, &[]).buttons.iter().any(|b| b.left == Action::Open("main"));
        assert!(has(true) && !has(false));
    }
}
