//! The player guide: what each enchantment does, what it goes on and how to get it, the
//! core recipes and the achievements. Open to everyone. No game calls, so it is unit tested.
use crate::config::{self, CATEGORIES, PAGES, Page};
use crate::gui::{Action, Button, View, about, button};

pub const MAIN: &str = "guide";
const GET: &str = "guide:get";
const AWARDS: &str = "guide:awards";

/// (screen, category)
const LISTS: [(&str, &str); 4] = [
    ("guide:mining", "mining"),
    ("guide:combat", "combat"),
    ("guide:bow", "bow"),
    ("guide:armor", "armor"),
];

/// (screen, core, centre, corners, edges), matching the recipes in data/.
const RECIPES: [(&str, &str, &str, &str, &str); 3] = [
    ("guide:ascension", "ascension", "nether_star", "netherite_ingot", "blaze_rod"),
    ("guide:paradox", "paradox", "ender_eye", "amethyst_block", "echo_shard"),
    ("guide:boundless", "boundless", "anvil", "diamond_block", "emerald_block"),
];
const CORE_LIST: &str = "guide:cores";

/// What an enchantment goes on, and the items the enchanting table offers it to.
fn goes_on(id: &str) -> (&'static str, &'static str) {
    match id {
        "motherlode" | "dragons_breath_forge" => ("Pickaxes", "Pickaxes"),
        "lumberjacks_wrath" => ("Axes", "Axes"),
        "earthshaker" => ("Pickaxes and shovels", "Pickaxes and shovels"),
        "void_pocket" => ("Mining tools", "Mining tools"),
        "reapers_sweep" => ("Hoes", "Hoes"),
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
        "soulbound" => ("Almost anything", ""),
        _ => ("", ""),
    }
}

/// The numbers, as the server has them set.
fn detail(id: &str) -> Vec<String> {
    let n = |key: &str| config::get(id, key);
    match id {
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

fn entry(slot: usize, page: &'static Page) -> Button {
    let on = config::enabled(page.id);
    let (icon, text) = about(page.id);
    let (fits, table) = goes_on(page.id);
    let max = if page.levels > 1 { config::get(page.id, "max_level") } else { 1 };
    let mut b = button(slot, icon, page.title, if on { "gold" } else { "gray" }, Action::Nothing);
    b.glint = on;
    b.lore.push(text.into());
    b.lore.extend(detail(page.id));
    b.lore.push(format!("Goes on: {fits}"));
    b.lore.push(format!("Highest level: {}", numeral(max)));
    if table.is_empty() {
        b.lore.push("Get: enchanted book (villager, loot) + anvil".into());
    } else {
        b.lore.push(format!("Enchanting table: {table}"));
        b.lore.push("Also: librarians, loot chests, anvil".into());
    }
    if !on {
        b.icon = "gray_dye";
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
fn with_footer(mut buttons: Vec<Button>, rows: u8, title: &str, back: &'static str) -> View {
    let bar = 9 * usize::from(rows - 1);
    buttons.push(button(bar, "arrow", "Back", "yellow", Action::Open(back)));
    buttons.push(button(bar + 8, "barrier", "Close", "red", Action::Close));
    View { rows, title: title.into(), buttons }
}

fn main_view(operator: bool) -> View {
    let mut buttons: Vec<Button> = LISTS
        .iter()
        .zip([10, 11, 12, 13])
        .map(|((screen, category), slot)| {
            let title = CATEGORIES.iter().find(|c| c.0 == *category).map_or("", |c| c.1);
            let (icon, text) = about(category);
            link(slot, icon, title, text, screen)
        })
        .collect();
    buttons.push(link(14, "nether_star", "Limit Breaker cores", "Recipes and use", CORE_LIST));
    buttons.push(link(15, "knowledge_book", "How to get enchantments", "Table, villagers, loot", GET));
    buttons.push(link(16, "netherite_helmet", "Achievements and crown", "The final reward", AWARDS));
    buttons.push(button(22, "barrier", "Close", "red", Action::Close));
    if operator {
        let mut settings = link(26, "comparator", "Server settings", "Operators only", "main");
        settings.color = "red";
        buttons.push(settings);
    }
    View { rows: 3, title: "Beyond Mortal guide".into(), buttons }
}

fn list_view(category: &str) -> View {
    let buttons: Vec<Button> = PAGES
        .iter()
        .filter(|p| p.category == category)
        .enumerate()
        .map(|(i, p)| entry(10 + i % 7 + 9 * (i / 7), p))
        .collect();
    let title = CATEGORIES.iter().find(|c| c.0 == category).map_or("", |c| c.1);
    let mut view = with_footer(buttons, 4, title, MAIN);
    view.buttons.push(info(31, "oak_sign", "Hover over an item", "yellow", &["to read about it"]));
    view
}

fn core_list() -> View {
    let buttons = RECIPES
        .iter()
        .zip([11, 13, 15])
        .map(|((screen, core, ..), slot)| {
            let (icon, text) = about(core);
            let title = config::find(core).map_or("", |p| p.title);
            link(slot, icon, title, text, screen)
        })
        .collect();
    with_footer(buttons, 3, "Limit Breaker cores", MAIN)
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
    with_footer(buttons, 4, title, CORE_LIST)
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
        info(12, "emerald", "Librarian villagers", "gold", &["Some trade their enchanted books"]),
        info(14, "chest", "Loot chests", "gold", &["Structure chests can hold the books"]),
        info(16, "anvil", "Anvil", "gold", &["Put an enchanted book on your item"]),
    ];
    with_footer(buttons, 3, "How to get enchantments", MAIN)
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
    with_footer(buttons, 3, "Achievements and crown", MAIN)
}

/// Whether a screen belongs to the guide, which anyone may use.
pub fn is_guide(screen: &str) -> bool {
    screen.starts_with(MAIN)
}

pub fn view(screen: &str, operator: bool) -> View {
    if let Some((_, category)) = LISTS.iter().find(|l| l.0 == screen) {
        return list_view(category);
    }
    if let Some((_, core, centre, corner, edge)) = RECIPES.iter().find(|r| r.0 == screen) {
        return recipe_view(core, centre, corner, edge);
    }
    match screen {
        CORE_LIST => core_list(),
        GET => get_view(),
        AWARDS => awards_view(),
        _ => main_view(operator),
    }
}

/// Every guide screen.
#[cfg(test)]
pub fn screens() -> Vec<&'static str> {
    let mut all = vec![MAIN, GET, AWARDS, CORE_LIST];
    all.extend(LISTS.iter().map(|l| l.0));
    all.extend(RECIPES.iter().map(|r| r.0));
    all
}

#[cfg(test)]
mod tests {
    use super::*;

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
    fn only_operators_see_the_settings_button() {
        let has = |op| view(MAIN, op).buttons.iter().any(|b| b.left == Action::Open("main"));
        assert!(has(true) && !has(false));
    }
}
