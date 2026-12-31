//! Soulbound items wait in the world's data folder, so a restart cannot lose them.
use std::collections::HashSet;

use mod_api::{ConfigPath, ItemStack, PlayerRef, ServerHost, Tag};

fn file(uuid: u128) -> Option<ConfigPath> {
    ConfigPath::new(&format!("soulbound/{uuid:032x}.snbt")).ok()
}

fn read(host: &dyn ServerHost, uuid: u128) -> Vec<String> {
    let bytes = file(uuid).and_then(|f| host.world_data_files().read(&f).ok());
    String::from_utf8_lossy(&bytes.unwrap_or_default())
        .lines()
        .map(str::to_owned)
        .collect()
}

fn write(host: &dyn ServerHost, uuid: u128, lines: &[String]) -> bool {
    file(uuid).is_some_and(|f| {
        host.world_data_files()
            .write(&f, lines.join("\n").as_bytes())
            .is_ok()
    })
}

/// Saves the stacks. False means they were not saved and should drop as usual.
pub fn store(host: &dyn ServerHost, uuid: u128, stacks: &[ItemStack]) -> bool {
    let mut lines = read(host, uuid);
    for stack in stacks {
        let Some(nbt) = stack.to_nbt(host) else {
            return false;
        };
        lines.push(mod_api::to_snbt(&Tag::Compound(nbt)));
    }
    write(host, uuid, &lines)
}

/// Puts saved stacks into free slots; what does not fit stays saved for the next respawn.
pub fn give_back(host: &mut dyn ServerHost, player: PlayerRef, uuid: u128) -> bool {
    let lines = read(host, uuid);
    if lines.is_empty() {
        return false;
    }
    let used: HashSet<u32> = player
        .inventory_slots(host)
        .unwrap_or_default()
        .into_iter()
        .map(|(slot, _)| slot)
        .collect();
    let mut free = (0..36).filter(|slot| !used.contains(slot));
    let mut left = Vec::new();
    for line in lines {
        let stack = match mod_api::parse_snbt(&line) {
            Ok(Tag::Compound(nbt)) => ItemStack::from_nbt(host, &nbt),
            _ => None,
        };
        let placed = stack.is_some_and(|stack| {
            free.next()
                .is_some_and(|slot| player.set_inventory_slot(host, slot, Some(stack)).is_ok())
        });
        if !placed {
            left.push(line);
        }
    }
    write(host, uuid, &left);
    true
}
