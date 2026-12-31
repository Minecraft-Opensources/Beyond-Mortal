//! Small reads shared by the enchantments.
use mod_api::{EquipmentSlot, ItemStack, PlayerRef, ServerHost};

pub const NS: &str = "beyond_mortal:";

/// The level of `beyond_mortal:<name>` on a stack, 0 without it.
pub fn level(stack: &ItemStack, name: &str) -> u32 {
    stack
        .enchantments()
        .iter()
        .find(|(id, _)| id.strip_prefix(NS) == Some(name))
        .map_or(0, |(_, level)| crate::config::effective(name, *level))
}

pub fn held(host: &dyn ServerHost, player: PlayerRef) -> Option<ItemStack> {
    let slot = player.selected_slot(host)? as u32;
    let slots = player.inventory_slots(host)?;
    slots.into_iter().find(|(i, _)| *i == slot).map(|(_, stack)| stack)
}

pub fn held_level(host: &dyn ServerHost, player: PlayerRef, name: &str) -> u32 {
    held(host, player).map_or(0, |s| level(&s, name))
}

pub fn worn_level(host: &dyn ServerHost, player: PlayerRef, slot: EquipmentSlot, name: &str) -> u32 {
    host.living(player.entity())
        .and_then(|l| l.equipment(host, slot))
        .map_or(0, |s| level(&s, name))
}
