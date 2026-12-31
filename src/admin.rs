//! Opening the menu, applying what an admin clicked and saving it.
use mod_api::{ConfigPath, Host, ItemStack, MenuReplace, PlayerRef, ServerHost, Tag, Text};

use crate::gui::{self, Action, View};
use crate::config;

/// Operators only (game masters and above).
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

/// Opens a screen in place of whatever menu the player has.
pub fn show(host: &mut dyn ServerHost, player: PlayerRef, screen: &'static str) -> Option<Open> {
    let view = gui::view(screen);
    let slots = items(host, &view);
    let title = Text::literal(view.title.clone());
    let window = host
        .open_menu(player.uuid(), view.rows, title, slots, MenuReplace::InPlace)
        .ok()??;
    Some(Open { window, screen })
}

/// What the clicked slot of a screen does.
fn action(screen: &str, slot: i32, button: i32) -> Action {
    gui::view(screen)
        .buttons
        .into_iter()
        .find(|b| i32::try_from(b.slot) == Ok(slot))
        .map_or(Action::Nothing, |b| if button == 1 { b.right } else { b.left })
}

/// Handles a click and returns the menu the player now has, None once closed.
/// The permission is checked every time, as an operator can be demoted with the menu open.
pub fn click(host: &mut dyn ServerHost, player: PlayerRef, open: Open, slot: i32, button: i32) -> Option<Open> {
    if player.permission_level(host).is_none_or(|level| level < LEVEL) {
        host.close_menu(player.uuid());
        return None;
    }
    match action(open.screen, slot, button) {
        Action::Nothing => return Some(open),
        Action::Close => {
            host.close_menu(player.uuid());
            return None;
        }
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
