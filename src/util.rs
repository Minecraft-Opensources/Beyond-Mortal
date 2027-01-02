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

pub fn equipment(host: &dyn ServerHost, player: PlayerRef, slot: EquipmentSlot) -> Option<ItemStack> {
    host.living(player.entity())?.equipment(host, slot)
}

/// The main hand's stack. Read as equipment: the inventory call copies every slot.
pub fn held(host: &dyn ServerHost, player: PlayerRef) -> Option<ItemStack> {
    equipment(host, player, EquipmentSlot::MainHand)
}

/// What a player holds and wears, read once a tick and shared.
pub struct Worn {
    pub main: Option<ItemStack>,
    pub off: Option<ItemStack>,
    pub head: Option<ItemStack>,
    pub chest: Option<ItemStack>,
    pub legs: Option<ItemStack>,
    pub feet: Option<ItemStack>,
}

impl Worn {
    pub fn read(host: &dyn ServerHost, player: PlayerRef) -> Self {
        let read = |slot| equipment(host, player, slot);
        Worn {
            main: read(EquipmentSlot::MainHand),
            off: read(EquipmentSlot::OffHand),
            head: read(EquipmentSlot::Head),
            chest: read(EquipmentSlot::Chest),
            legs: read(EquipmentSlot::Legs),
            feet: read(EquipmentSlot::Feet),
        }
    }

    /// The level of `name` on a hand item whose id ends in `item`.
    pub fn in_hands(&self, host: &dyn ServerHost, item: &str, name: &str) -> u32 {
        [&self.main, &self.off]
            .into_iter()
            .flatten()
            .map(|stack| match of(Some(stack), name) {
                // The id is only fetched for a stack that has the enchantment.
                level if level > 0 && stack.item().id(host).ends_with(item) => level,
                _ => 0,
            })
            .max()
            .unwrap_or(0)
    }
}

/// The level of `name` on a slot that may be empty.
pub fn of(stack: Option<&ItemStack>, name: &str) -> u32 {
    stack.map_or(0, |s| level(s, name))
}

pub fn held_level(host: &dyn ServerHost, player: PlayerRef, name: &str) -> u32 {
    held(host, player).map_or(0, |s| level(&s, name))
}

pub fn worn_level(host: &dyn ServerHost, player: PlayerRef, slot: EquipmentSlot, name: &str) -> u32 {
    equipment(host, player, slot).map_or(0, |s| level(&s, name))
}
