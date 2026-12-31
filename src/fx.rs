//! The particle burst and sound each enchantment shows when it triggers.
//! The ones that need no code are in tools/gen_data.py.
use std::sync::OnceLock;

use crate::config;
use mod_api::{LevelRef, ParticleKey, ParticleOptions, Registrar, ServerHost, SoundSource};

/// (enchantment, particle, count, sound, pitch)
const TABLE: [(&str, &str, i32, &str, f32); 47] = [
    ("winters_bite", "snowflake", 25, "block.glass.break", 1.0),
    ("serpents_kiss", "item_slime", 20, "entity.spider.ambient", 1.0),
    ("skyfall", "electric_spark", 40, "item.trident.thunder", 1.0),
    ("skyhook", "gust", 3, "entity.wind_charge.wind_burst", 1.0),
    ("titans_heart", "heart", 3, "block.beacon.power_select", 1.0),
    ("moon_leap", "end_rod", 8, "entity.rabbit.jump", 1.0),
    ("windrunner", "cloud", 3, "", 1.0),
    ("tidecaller", "nautilus", 6, "", 1.0),
    ("owl_sight", "glow", 4, "", 1.0),
    ("owl_eyes", "dust", 1, "", 1.0),
    ("haste", "wax_off", 3, "", 1.0),
    ("maelstrom", "bubble_pop", 40, "item.trident.riptide_1", 1.0),
    ("tidal_rush", "nautilus", 4, "", 1.0),
    ("grapple", "crit", 10, "entity.fishing_bobber.retrieve", 0.6),
    ("anglers_fortune", "happy_villager", 15, "entity.player.levelup", 1.5),
    ("bulwark", "poof", 12, "item.shield.block", 0.8),
    ("retaliation", "damage_indicator", 8, "enchant.thorns.hit", 1.0),
    ("quake", "large_smoke", 40, "item.mace.smash_ground_heavy", 1.0),
    ("sky_step", "cloud", 15, "entity.breeze.jump", 1.2),
    ("magnetism", "enchant", 4, "", 1.0),
    ("crown", "dust", 1, "", 1.0),
    ("crown_flame", "small_flame", 1, "", 1.0),
    ("crown_shine", "wax_on", 1, "", 1.0),
    ("motherlode", "crit", 25, "block.amethyst_block.chime", 1.0),
    ("lumberjacks_wrath", "happy_villager", 25, "item.axe.strip", 0.7),
    ("earthshaker", "poof", 30, "entity.generic.explode", 1.4),
    ("dragons_breath_forge", "flame", 15, "block.blastfurnace.fire_crackle", 1.0),
    ("void_pocket", "portal", 3, "", 1.0),
    ("reapers_sweep", "happy_villager", 30, "item.crop.plant", 1.0),
    ("sages_insight", "enchant", 30, "entity.experience_orb.pickup", 0.8),
    ("bloodthirst", "heart", 3, "entity.generic.drink", 0.8),
    ("final_verdict", "damage_indicator", 10, "block.anvil.land", 1.6),
    ("cornered_beast", "angry_villager", 6, "entity.ravager.roar", 1.3),
    ("headhunter", "soul", 20, "entity.wither.ambient", 1.6),
    ("starburst", "firework", 40, "entity.firework_rocket.large_blast", 1.0),
    ("seekers_eye", "end_rod", 2, "", 1.0),
    ("arrow_storm", "cloud", 6, "entity.breeze.shoot", 1.2),
    ("blink_shot", "portal", 50, "entity.enderman.teleport", 1.0),
    ("deadeye", "crit", 20, "entity.arrow.hit_player", 0.6),
    ("phantom_step", "large_smoke", 12, "entity.phantom.flap", 1.4),
    ("meteor_crash", "cloud", 8, "entity.generic.explode", 0.6),
    ("comet_wings", "flame", 8, "", 1.0),
    ("soulbound", "totem_of_undying", 40, "item.totem.use", 1.4),
    ("core_ascension", "totem_of_undying", 80, "ui.toast.challenge_complete", 1.0),
    ("core_paradox", "portal", 120, "entity.illusioner.cast_spell", 0.8),
    ("core_boundless", "firework", 60, "entity.player.levelup", 0.7),
    ("core_glow", "end_rod", 20, "block.beacon.activate", 1.4),
];

static KEYS: OnceLock<Vec<ParticleKey>> = OnceLock::new();

pub fn register(r: &mut dyn Registrar) {
    let keys = TABLE
        .iter()
        .map(|(_, particle, ..)| r.particle_key(&format!("minecraft:{particle}")))
        .collect();
    let _ = KEYS.set(keys);
}

fn row(name: &str) -> Option<usize> {
    TABLE.iter().position(|(n, ..)| *n == name)
}

/// Particles only, at a point.
pub fn particles(host: &mut dyn ServerHost, level: LevelRef, at: [f64; 3], name: &str) {
    if config::get("general", "effects") == 0 {
        return;
    }
    let Some(i) = row(name) else { return };
    if let Some(key) = KEYS.get().and_then(|keys| keys.get(i)) {
        let options = ParticleOptions::simple(*key);
        level.send_particles(host, &options, None, at, [0.4; 3], 0.05, TABLE[i].2);
    }
}

/// The enchantment's particles and sound at a point.
pub fn play(host: &mut dyn ServerHost, level: LevelRef, at: [f64; 3], name: &str) {
    if config::get("general", "effects") == 0 {
        return;
    }
    particles(host, level, at, name);
    let Some((.., sound, pitch)) = row(name).map(|i| TABLE[i]) else {
        return;
    };
    if !sound.is_empty() {
        level.play_sound(
            host,
            &format!("minecraft:{sound}"),
            at,
            SoundSource::Players,
            0.6,
            pitch,
        );
    }
}

/// Where two eyes glow: just in front of the face, either side of the nose.
fn eye_points(eye: [f64; 3], view: [f64; 3]) -> [[f64; 3]; 2] {
    let flat = (view[0] * view[0] + view[2] * view[2]).sqrt();
    let right = if flat < 1e-6 {
        [1.0, 0.0, 0.0]
    } else {
        [-view[2] / flat, 0.0, view[0] / flat]
    };
    [-0.12, 0.12].map(|side| std::array::from_fn(|i| eye[i] + view[i] * 0.3 + right[i] * side))
}

/// Owl Sight's glowing eyes.
pub fn eyes(host: &mut dyn ServerHost, level: LevelRef, eye: [f64; 3], view: [f64; 3]) {
    if config::get("general", "effects") == 0 {
        return;
    }
    if let Some(key) = row("owl_eyes").and_then(|i| KEYS.get()?.get(i)) {
        let options = ParticleOptions::dust(*key, [1.0, 1.0, 1.0], 0.3);
        for at in eye_points(eye, view) {
            level.send_particles(host, &options, None, at, [0.0; 3], 0.0, 1);
        }
    }
}

/// Mortal's Crown: points of gold light turning in a ring.
pub fn ring(host: &mut dyn ServerHost, level: LevelRef, centre: [f64; 3], tick: u64) {
    if config::get("general", "effects") == 0 {
        return;
    }
    let Some(key) = row("crown").and_then(|i| KEYS.get()?.get(i)) else {
        return;
    };
    let options = ParticleOptions::dust(*key, [1.0, 0.8, 0.2], 0.5);
    let turn = (tick % 40) as f64 / 40.0 * std::f64::consts::TAU / 6.0;
    for step in 0..6 {
        let angle = turn + f64::from(step) * std::f64::consts::TAU / 6.0;
        let at = [centre[0] + 0.35 * angle.cos(), centre[1], centre[2] + 0.35 * angle.sin()];
        level.send_particles(host, &options, None, at, [0.0; 3], 0.0, 1);
    }
    if let Some(shine) = row("crown_shine").and_then(|i| KEYS.get()?.get(i)) {
        let angle = (tick % 24) as f64 / 24.0 * std::f64::consts::TAU;
        let at = [centre[0] + 0.35 * angle.cos(), centre[1] + 0.05, centre[2] + 0.35 * angle.sin()];
        level.send_particles(host, &ParticleOptions::simple(*shine), None, at, [0.0; 3], 0.0, 1);
    }
}

/// Mortal's Crown: the red cape, a few flames on its hem while moving, and a gold glint.
pub fn cape(
    host: &mut dyn ServerHost,
    level: LevelRef,
    points: &[[f64; 3]],
    columns: usize,
    moving: bool,
    tick: u64,
) {
    if config::get("general", "effects") == 0 || config::get("general", "cape") == 0 {
        return;
    }
    let keys = ["crown", "crown_flame", "crown_shine"].map(|name| row(name).and_then(|i| KEYS.get()?.get(i)));
    let [Some(dust), Some(flame), Some(shine)] = keys else {
        return;
    };
    let cloth = ParticleOptions::dust(*dust, [0.8, 0.03, 0.05], 0.45);
    for at in points {
        level.send_particles(host, &cloth, None, *at, [0.0; 3], 0.0, 1);
    }
    let step = (tick / 3) as usize;
    if moving {
        // The corners and middle of the hem, in turn.
        let hem = points.len().saturating_sub(columns);
        if let Some(at) = points.get(hem + (step * 2) % columns.max(1)) {
            let fire = ParticleOptions::simple(*flame);
            level.send_particles(host, &fire, None, *at, [0.0; 3], 0.0, 1);
        }
    }
    if step.is_multiple_of(2)
        && let Some(at) = points.get((step * 7) % points.len().max(1))
    {
        let glint = ParticleOptions::simple(*shine);
        level.send_particles(host, &glint, None, *at, [0.0; 3], 0.0, 1);
    }
}

/// The same, around an entity's middle.
pub fn on(host: &mut dyn ServerHost, entity: u32, name: &str) {
    let Some(entity) = host.entity(entity) else {
        return;
    };
    if let (Some(p), Some(level)) = (entity.position(host), entity.level(host)) {
        play(host, level, [p[0], p[1] + 1.0, p[2]], name);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn eyes_sit_either_side_in_front() {
        let [a, b] = eye_points([0.0; 3], [0.0, 0.0, 1.0]);
        assert!((a[2] - 0.3).abs() < 1e-9 && (a[0] + b[0]).abs() < 1e-9 && (a[0] - b[0]).abs() > 0.2);
    }
}
