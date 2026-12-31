//! The particle burst and sound each enchantment shows when it triggers.
//! The ones that need no code are in tools/gen_data.py.
use std::sync::OnceLock;

use crate::config;
use mod_api::{LevelRef, ParticleKey, ParticleOptions, Registrar, ServerHost, SoundSource};

/// (enchantment, particle, count, sound, pitch)
const TABLE: [(&str, &str, i32, &str, f32); 22] = [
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
    ("core", "enchant", 60, "block.enchantment_table.use", 1.0),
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

/// The same, around an entity's middle.
pub fn on(host: &mut dyn ServerHost, entity: u32, name: &str) {
    let Some(entity) = host.entity(entity) else {
        return;
    };
    if let (Some(p), Some(level)) = (entity.position(host), entity.level(host)) {
        play(host, level, [p[0], p[1] + 1.0, p[2]], name);
    }
}
