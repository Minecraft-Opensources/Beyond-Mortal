//! Trident, fishing rod, shield, mace and movement enchantments.
use mod_api::{ActiveEffect, EntityRef, EquipmentSlot, ItemStack, PlayerRef, ServerHost};

use crate::{bow, config, fx, util};

/// The level of `name` on the player's main or off hand item whose id ends in `item`.
pub fn in_hands(host: &dyn ServerHost, player: PlayerRef, item: &str, name: &str) -> u32 {
    let matching = |s: &ItemStack| s.item().id(host).ends_with(item);
    let main = util::held(host, player).filter(matching).map_or(0, |s| util::level(&s, name));
    let off = host
        .living(player.entity())
        .and_then(|l| l.equipment(host, EquipmentSlot::OffHand))
        .filter(matching)
        .map_or(0, |s| util::level(&s, name));
    main.max(off)
}

/// The velocity that carries something from `from` toward `to`: faster when farther, with a
/// little lift so it clears the ground.
pub fn pull(from: [f64; 3], to: [f64; 3], strength: f64) -> [f64; 3] {
    let gap = bow::distance(from, to);
    if gap < 0.5 {
        return [0.0; 3];
    }
    let speed = (gap * strength).min(2.0);
    let mut v: [f64; 3] = std::array::from_fn(|i| (to[i] - from[i]) / gap * speed);
    v[1] += 0.25;
    v
}

/// Living things near `at`, except `skip`.
fn mobs_near(host: &dyn ServerHost, me: EntityRef, at: [f64; 3], radius: f64, skip: u32) -> Vec<EntityRef> {
    let Some(level) = me.level(host) else {
        return Vec::new();
    };
    level
        .entities_in(host, at.map(|c| c - radius), at.map(|c| c + radius))
        .unwrap_or_default()
        .into_iter()
        .filter(|e| e.id() != skip && e.id() != me.id())
        .filter(|e| host.living(*e).is_some_and(|l| l.player(host).is_none()))
        .collect()
}

/// Maelstrom: drag everything around the hit toward it.
pub fn maelstrom(host: &mut dyn ServerHost, shooter: PlayerRef, at: [f64; 3], level: u32) {
    let me = shooter.entity();
    let radius = f64::from(config::get("maelstrom", "radius")) + f64::from(level);
    for mob in mobs_near(host, me, at, radius, me.id()) {
        if let Some(p) = mob.position(host) {
            mob.push(host, pull(p, at, 0.25));
        }
    }
    if let Some(world) = me.level(host) {
        fx::play(host, world, at, "maelstrom");
    }
}

/// Grapple: reel yourself to a hook that caught on a block or a creature.
pub fn grapple(host: &mut dyn ServerHost, player: PlayerRef) {
    if in_hands(host, player, "fishing_rod", "grapple") == 0 {
        return;
    }
    let Some(hook) = player.fishing_hook(host) else {
        return;
    };
    let hook_entity = hook.entity();
    let caught = hook.hooked_in(host).is_some()
        || hook_entity.on_ground(host) == Some(true)
        || hook_entity
            .velocity(host)
            .is_some_and(|v| bow::distance(v, [0.0; 3]) < 0.08);
    let me = player.entity();
    if caught
        && let Some(from) = me.position(host)
        && let Some(to) = hook_entity.position(host)
    {
        // A push, not a set velocity: the player's client owns their movement.
        me.push(host, pull(from, to, 0.22));
        fx::on(host, me.id(), "grapple");
    }
}

/// Bulwark throws a blocked attacker back; Retaliation hurts them.
pub fn shield_block(host: &mut dyn ServerHost, blocker: u32, attacker: u32, bulwark: u32, retaliation: u32) {
    let (Some(me), Some(foe)) = (host.entity(blocker), host.entity(attacker)) else {
        return;
    };
    if bulwark > 0
        && let (Some(a), Some(b)) = (me.position(host), foe.position(host))
    {
        let gap = bow::distance(a, b).max(0.5);
        let force = 0.6 * f64::from(bulwark);
        foe.push(host, [(b[0] - a[0]) / gap * force, 0.35, (b[2] - a[2]) / gap * force]);
        fx::on(host, attacker, "bulwark");
    }
    if retaliation > 0 {
        let damage = config::get("retaliation", "damage") as f32 * retaliation as f32;
        foe.hurt(host, "minecraft:thorns", damage, Some(me), Some(me));
        fx::on(host, attacker, "retaliation");
    }
}

/// Quake: a mace brought down from a height launches everything around the target.
pub fn quake(host: &mut dyn ServerHost, player: PlayerRef, victim: u32, level: u32) {
    let me = player.entity();
    let Some(at) = host.entity(victim).and_then(|v| v.position(host)) else {
        return;
    };
    for mob in mobs_near(host, me, at, 2.0 + f64::from(level), victim) {
        // Gentle: the mace's own smash already knocks mobs about.
        mob.push(host, [0.0, 0.15 + 0.1 * f64::from(level), 0.0]);
    }
    if let Some(world) = me.level(host) {
        fx::play(host, world, at, "quake");
    }
}

/// Magnetism: nearby dropped items drift to you.
fn magnetism(host: &mut dyn ServerHost, player: PlayerRef, level: u32) {
    let me = player.entity();
    let (Some(at), Some(world)) = (me.position(host), me.level(host)) else {
        return;
    };
    let radius = f64::from(config::get("magnetism", "radius")) + f64::from(level);
    let near = world
        .entities_in(host, at.map(|c| c - radius), at.map(|c| c + radius))
        .unwrap_or_default();
    for entity in near {
        if entity.kind(host).is_none_or(|k| k.id(host) != "minecraft:item") {
            continue;
        }
        // Items just thrown keep their delay, so dropping things still works.
        let Some(item) = host.item_entity(entity) else {
            continue;
        };
        if item.pickup_delay(host).is_some_and(|d| d > 0) {
            continue;
        }
        if let Some(p) = entity.position(host) {
            entity.set_velocity(host, pull(p, [at[0], at[1] + 0.5, at[2]], 0.12));
        }
    }
}

/// What gear does as time passes: Tidal Rush and Magnetism.
pub fn tick(host: &mut dyn ServerHost, player: PlayerRef, tick: u64) {
    let me = player.entity();
    if tick.is_multiple_of(10) {
        let rush = in_hands(host, player, "trident", "tidal_rush");
        if rush > 0
            && me.is_in_water(host) == Some(true)
            && let Some(key) = host.effect_key("minecraft:dolphins_grace")
            && let Some(living) = host.living(me)
        {
            living.add_effect(host, &ActiveEffect::new(key, 25, rush.min(3) as i32 - 1, false, false, true));
            fx::on(host, me.id(), "tidal_rush");
        }
    }
    if tick.is_multiple_of(4) && player.is_secondary_use_active(host) != Some(true) {
        let level = util::worn_level(host, player, EquipmentSlot::Legs, "magnetism");
        if level > 0 {
            magnetism(host, player, level);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn pulling_heads_toward_the_target_and_is_capped() {
        let v = pull([0.0; 3], [100.0, 0.0, 0.0], 0.25);
        assert!((v[0] - 2.0).abs() < 1e-9 && v[1] > 0.0 && v[2] == 0.0);
        assert_eq!(pull([0.0; 3], [0.1, 0.0, 0.0], 0.25), [0.0; 3]);
    }
}
