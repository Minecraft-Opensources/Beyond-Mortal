//! Damage enchantments. The damage hooks cannot read players, so what they need is noted
//! beforehand (on the attack, or each tick) and world effects are queued for the next tick.
use std::collections::{HashMap, HashSet};

use mod_api::{EquipmentSlot, ItemDrop, LivingDropsEvent, ServerHost};

use crate::{config, fx, util};

/// One melee attack: what the attacker's weapon does to this victim.
#[derive(Clone, Copy, Default)]
pub struct Attack {
    pub victim: i32,
    pub bonus: f32,
    pub lifesteal: u32,
    pub skyfall: u32,
}

fn percent(page: &str, key: &str) -> f32 {
    config::get(page, key) as f32 / 100.0
}

pub fn prepare(host: &mut dyn ServerHost, attacker: mod_api::PlayerRef, victim: i32) -> Option<Attack> {
    let weapon = util::held(host, attacker)?;
    let me = attacker.entity();
    let mut attack = Attack {
        victim,
        bonus: 0.0,
        lifesteal: util::level(&weapon, "bloodthirst"),
        skyfall: util::level(&weapon, "skyfall"),
    };
    if let Ok(id) = u32::try_from(victim) {
        for name in ["winters_bite", "serpents_kiss"] {
            if util::level(&weapon, name) > 0 {
                fx::on(host, id, name);
            }
        }
    }
    let low = |host: &dyn ServerHost, e: mod_api::EntityRef, share: f32| {
        host.living(e)
            .and_then(|l| l.health(host).zip(l.max_health(host)))
            .is_some_and(|(now, max)| now < max * share)
    };
    let verdict = util::level(&weapon, "final_verdict");
    if verdict > 0
        && let Ok(id) = u32::try_from(victim)
        && host.entity(id).is_some_and(|v| low(host, v, percent("final_verdict", "below")))
    {
        attack.bonus += percent("final_verdict", "bonus") * verdict as f32;
        fx::on(host, id, "final_verdict");
    }
    let cornered = util::level(&weapon, "cornered_beast");
    if cornered > 0 && low(host, me, percent("cornered_beast", "below")) {
        attack.bonus += percent("cornered_beast", "bonus") * cornered as f32;
        fx::on(host, me.id(), "cornered_beast");
    }
    Some(attack)
}

/// What each player wears that the damage hooks care about, by entity id.
#[derive(Default)]
pub struct Armor {
    /// Shield enchantment levels (bulwark, retaliation) by entity id.
    pub shields: HashMap<i32, (u32, u32)>,
    pub phantom: HashMap<i32, u32>,
    pub meteor: HashMap<i32, u32>,
    pub titan: HashSet<i32>,
    pub moon: HashSet<i32>,
}

impl Armor {
    pub fn note(&mut self, host: &dyn ServerHost, player: mod_api::PlayerRef, id: i32) {
        let bulwark = crate::gear::in_hands(host, player, "shield", "bulwark");
        let retaliation = crate::gear::in_hands(host, player, "shield", "retaliation");
        if bulwark > 0 || retaliation > 0 {
            self.shields.insert(id, (bulwark, retaliation));
        }
        let phantom = util::worn_level(host, player, EquipmentSlot::Chest, "phantom_step");
        let meteor = util::worn_level(host, player, EquipmentSlot::Feet, "meteor_crash");
        if phantom > 0 {
            self.phantom.insert(id, phantom);
        }
        if meteor > 0 {
            self.meteor.insert(id, meteor);
        }
        if util::worn_level(host, player, EquipmentSlot::Chest, "titans_heart") > 0 {
            self.titan.insert(id);
        }
        if util::worn_level(host, player, EquipmentSlot::Feet, "moon_leap") > 0 {
            self.moon.insert(id);
        }
    }
}

/// Headhunter: 5% per level to drop the victim's head.
pub fn headhunter(host: &mut dyn ServerHost, event: &mut LivingDropsEvent<'_>, roll: f32) {
    let head = match event.kind {
        "minecraft:zombie" => "zombie_head",
        "minecraft:skeleton" => "skeleton_skull",
        "minecraft:wither_skeleton" => "wither_skeleton_skull",
        "minecraft:creeper" => "creeper_head",
        "minecraft:piglin" => "piglin_head",
        "minecraft:ender_dragon" => "dragon_head",
        _ => return,
    };
    let Ok(killer) = u32::try_from(event.source.causing) else {
        return;
    };
    let Some(killer) = host.entity(killer).and_then(|e| host.living(e)?.player(host)) else {
        return;
    };
    let level = util::held_level(host, killer, "headhunter");
    if roll >= percent("headhunter", "chance") * level as f32 {
        return;
    }
    let Some(first) = event.drops.first().map(|d| d.position).or_else(|| {
        let id = u32::try_from(event.entity).ok()?;
        host.entity(id)?.position(host)
    }) else {
        return;
    };
    let Ok(id) = mod_api::Identifier::parse(&format!("minecraft:{head}")) else {
        return;
    };
    if let Some(stack) = host.item_key(&id).and_then(|k| mod_api::ItemStack::new(k, 1)) {
        event.drops.push(ItemDrop::new(stack, first, [0.0, 0.2, 0.0], 10));
        if let Ok(victim) = u32::try_from(event.entity) {
            fx::on(host, victim, "headhunter");
        }
    }
}
