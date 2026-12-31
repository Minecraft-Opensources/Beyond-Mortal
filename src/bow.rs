//! Bow and crossbow enchantments, remembered per arrow from the moment it is shot.
use mod_api::{EquipmentSlot, ItemStack, PlayerRef, ServerHost};

use crate::util;

#[derive(Clone, Copy)]
pub struct Shot {
    pub shooter: u128,
    pub from: [f64; 3],
    pub starburst: bool,
    pub seeker: bool,
    pub blink: bool,
    pub deadeye: u32,
    pub storm: bool,
    pub skyhook: bool,
}

/// The bow or crossbow that is shooting: the main hand's, else the off hand's.
fn weapon(host: &dyn ServerHost, shooter: PlayerRef) -> Option<ItemStack> {
    let is_bow = |s: &ItemStack| s.item().id(host).ends_with("bow");
    util::held(host, shooter).filter(is_bow).or_else(|| {
        host.living(shooter.entity())?
            .equipment(host, EquipmentSlot::OffHand)
            .filter(is_bow)
    })
}

pub fn shot(host: &dyn ServerHost, shooter: PlayerRef) -> Option<Shot> {
    let weapon = weapon(host, shooter)?;
    let shot = Shot {
        shooter: shooter.uuid(),
        from: shooter.entity().position(host)?,
        starburst: util::level(&weapon, "starburst") > 0,
        seeker: util::level(&weapon, "seekers_eye") > 0,
        blink: util::level(&weapon, "blink_shot") > 0,
        deadeye: util::level(&weapon, "deadeye"),
        storm: util::level(&weapon, "arrow_storm") > 0,
        skyhook: util::level(&weapon, "skyhook") > 0,
    };
    (shot.starburst || shot.seeker || shot.blink || shot.deadeye > 0 || shot.storm || shot.skyhook).then_some(shot)
}

pub fn distance(a: [f64; 3], b: [f64; 3]) -> f64 {
    (0..3).map(|i| (a[i] - b[i]).powi(2)).sum::<f64>().sqrt()
}

/// Deadeye: up to `percent` per level, reached at 40 blocks, nothing under 10.
pub fn deadeye_bonus(level: u32, percent: i32, blocks: f64) -> f32 {
    let reach = ((blocks - 10.0) / 30.0).clamp(0.0, 1.0) as f32;
    percent as f32 / 100.0 * level as f32 * reach
}

/// Turns `velocity` part of the way toward `target`, keeping its speed.
pub fn steer(velocity: [f64; 3], from: [f64; 3], target: [f64; 3]) -> [f64; 3] {
    let speed = distance(velocity, [0.0; 3]);
    let gap = distance(from, target);
    if speed < 0.1 || gap < 0.5 {
        return velocity;
    }
    // Turn harder the closer it is, so a fast arrow does not fly past.
    let pull = (speed / gap).clamp(0.25, 1.0);
    let mixed: [f64; 3] = std::array::from_fn(|i| {
        velocity[i] / speed * (1.0 - pull) + (target[i] - from[i]) / gap * pull
    });
    let length = distance(mixed, [0.0; 3]).max(1e-6);
    std::array::from_fn(|i| mixed[i] / length * speed)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn deadeye_grows_with_range() {
        assert_eq!(deadeye_bonus(3, 15, 5.0), 0.0);
        assert!((deadeye_bonus(3, 15, 40.0) - 0.45).abs() < 1e-6);
    }

    #[test]
    fn a_close_arrow_turns_straight_to_the_target() {
        let v = steer([3.0, 0.0, 0.0], [0.0; 3], [0.0, 0.0, 2.0]);
        assert!(v[0].abs() < 1e-9 && (v[2] - 3.0).abs() < 1e-9);
    }

    #[test]
    fn steering_keeps_speed() {
        let v = steer([2.0, 0.0, 0.0], [0.0; 3], [0.0, 0.0, 10.0]);
        assert!((distance(v, [0.0; 3]) - 2.0).abs() < 1e-9 && v[2] > 0.0);
    }
}
