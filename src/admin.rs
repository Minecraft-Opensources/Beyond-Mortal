//! Opening the menu, applying what an admin chose and saving it.
use mod_api::{Compound, ConfigPath, Host, PlayerRef, ServerHost, Tag};

use crate::{config, menu};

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

pub fn show(host: &mut dyn ServerHost, player: PlayerRef, page: &str) {
    if let Ok(Tag::Compound(dialog)) = mod_api::parse_snbt(&menu::build(page)) {
        player.show_dialog(host, &dialog);
    }
}

fn number(tag: &Tag) -> Option<i32> {
    match tag {
        Tag::Byte(v) => Some(i32::from(*v)),
        Tag::Short(v) => Some(i32::from(*v)),
        Tag::Int(v) => Some(*v),
        Tag::Long(v) => i32::try_from(*v).ok(),
        Tag::Float(v) => Some(f32::from_bits(*v).round() as i32),
        Tag::Double(v) => Some(f64::from_bits(*v).round() as i32),
        _ => None,
    }
}

/// A click in the menu. Any client can send these, so the permission is checked every time.
pub fn click(host: &mut dyn ServerHost, player: PlayerRef, id: &str, payload: Option<&Tag>) {
    if player.permission_level(host).is_none_or(|level| level < LEVEL) {
        return;
    }
    let Some(Tag::Compound(data)) = payload else {
        return;
    };
    let data: &Compound = data;
    let Some(Tag::String(page)) = data.get(&"page".into()) else {
        return;
    };
    let page = page.to_string_lossy();
    match id {
        menu::SAVE => {
            for (key, value) in data.iter() {
                if let Some(value) = number(value) {
                    config::set(&page, &key.to_string_lossy(), value);
                }
            }
        }
        menu::RESET => config::reset(&page),
        _ => {}
    }
    if id != menu::OPEN && !save(host) {
        let line = mod_api::Text::literal("Beyond Mortal: the settings could not be saved");
        let _ = player.tell(host, line);
    }
    show(host, player, &page);
}
