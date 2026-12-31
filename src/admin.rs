//! Opening the menu, applying what an admin clicked and saving it.
use mod_api::{ConfigPath, Identifier, Host, ItemStack, MenuReplace, PlayerRef, ServerHost, Tag, Text};

use crate::gui::{self, Action, View};
use crate::{config, guide};

/// Settings are for operators only (game masters and above).
pub const LEVEL: u8 = 2;

fn file() -> Option<ConfigPath> {
    ConfigPath::new("beyond_mortal/settings.txt").ok()
}

pub fn load(host: &dyn Host) {
    if let Some(bytes) = file().and_then(|f| host.config_files().read(&f).ok()) {
        config::parse(&String::from_utf8_lossy(&bytes));
    }
}

fn save(host: &dyn Host) -> bool {
    file().is_some_and(|f| host.config_files().write(&f, config::text().as_bytes()).is_ok())
}

/// An admin's open menu: its window and which screen it shows.
#[derive(Clone, Copy)]
pub struct Open {
    pub window: i32,
    pub screen: &'static str,
}

fn items(host: &dyn ServerHost, view: &View) -> Vec<Option<ItemStack>> {
    let mut slots: Vec<Option<ItemStack>> = vec![None; 9 * usize::from(view.rows)];
    for button in &view.buttons {
        if let Ok(Tag::Compound(nbt)) = mod_api::parse_snbt(&gui::item(button)) {
            slots[button.slot] = ItemStack::from_nbt(host, &nbt);
        }
    }
    slots
}

fn operator(host: &dyn ServerHost, player: PlayerRef) -> bool {
    player.permission_level(host).is_some_and(|level| level >= LEVEL)
}

/// The enchantments whose achievement this player has.
fn collected(host: &mut dyn ServerHost, player: PlayerRef) -> Vec<&'static str> {
    gui::layout()
        .into_iter()
        .filter(|(_, page)| page.category != "core")
        .filter(|(_, page)| {
            Identifier::parse(&format!("beyond_mortal:{}", page.id))
                .ok()
                .and_then(|id| player.advancement_progress(host, &id))
                .is_some_and(|progress| progress.done)
        })
        .map(|(_, page)| page.id)
        .collect()
}

fn build(screen: &str, op: bool, have: &[&str]) -> View {
    if guide::is_guide(screen) {
        guide::view(screen, op, have)
    } else {
        gui::view(screen)
    }
}

/// Opens a screen in place of whatever menu the player has.
pub fn show(host: &mut dyn ServerHost, player: PlayerRef, screen: &'static str) -> Option<Open> {
    let op = operator(host, player);
    let have = if guide::is_guide(screen) { collected(host, player) } else { Vec::new() };
    let view = build(screen, op, &have);
    let slots = items(host, &view);
    let title = Text::literal(view.title.clone());
    let window = host
        .open_menu(player.uuid(), view.rows, title, slots, MenuReplace::InPlace)
        .ok()??;
    Some(Open { window, screen })
}

/// What the clicked slot of a screen does.
fn action(screen: &str, op: bool, slot: i32, button: i32) -> Action {
    build(screen, op, &[])
        .buttons
        .into_iter()
        .find(|b| i32::try_from(b.slot) == Ok(slot))
        .map_or(Action::Nothing, |b| if button == 1 { b.right } else { b.left })
}

/// Handles a click and returns the menu the player now has, None once closed.
/// The permission is checked on every settings click, as an operator can be demoted with
/// the menu open.
pub fn click(host: &mut dyn ServerHost, player: PlayerRef, open: Open, slot: i32, button: i32) -> Option<Open> {
    let op = operator(host, player);
    if !op && !guide::is_guide(open.screen) {
        host.close_menu(player.uuid());
        return None;
    }
    match action(open.screen, op, slot, button) {
        Action::Nothing => return Some(open),
        Action::Close => {
            host.close_menu(player.uuid());
            return None;
        }
        // The guide leads to the settings only for operators.
        Action::Open(screen) if !op && !guide::is_guide(screen) => return Some(open),
        Action::Open(screen) => return show(host, player, screen),
        Action::Toggle(page) => {
            config::set(page, "enabled", i32::from(!config::enabled(page)));
        }
        Action::Step { page, key, by } => {
            config::set(page, key, config::get(page, key) + by);
        }
        Action::Reset(page) => config::reset(page),
    }
    if !save(host) {
        let line = Text::literal("Beyond Mortal: the settings could not be saved");
        let _ = player.tell(host, line);
    }
    // Same screen, new values: replace the icons so the cursor stays put.
    let slots = items(host, &gui::view(open.screen));
    let _ = host.menu_set_items(player.uuid(), open.window, slots);
    Some(open)
}
