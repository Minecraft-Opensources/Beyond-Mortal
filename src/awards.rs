//! Beyond Mortal: granted once every other achievement is done. And Battle Axe.
use mod_api::{Identifier, ItemStack, PlayerRef, ServerHost};

use crate::{config, crown};

/// Enchantments made for fighting; tool ones such as Efficiency do not count.
const COMBAT: [&str; 14] = [
    "minecraft:sharpness", "minecraft:smite", "minecraft:bane_of_arthropods", "minecraft:fire_aspect",
    "minecraft:knockback", "minecraft:looting", "minecraft:sweeping_edge",
    "beyond_mortal:skyfall", "beyond_mortal:bloodthirst", "beyond_mortal:final_verdict",
    "beyond_mortal:headhunter", "beyond_mortal:cornered_beast", "beyond_mortal:winters_bite",
    "beyond_mortal:serpents_kiss",
];

fn combat_count<'a>(enchantments: impl Iterator<Item = &'a str>) -> usize {
    enchantments.filter(|id| COMBAT.contains(id)).count()
}

/// Advancement files, matching tools/gen_data.py.
const OTHERS: [&str; 43] = [
    "battle_axe", "haste",
    "maelstrom", "tidal_rush", "grapple", "anglers_fortune", "bulwark", "retaliation", "quake", "sky_step", "magnetism",
    "winters_bite", "serpents_kiss", "skyfall", "titans_heart", "moon_leap", "windrunner",
    "tidecaller", "owl_sight", "motherlode", "lumberjacks_wrath", "earthshaker",
    "dragons_breath_forge", "void_pocket", "reapers_sweep", "bloodthirst", "final_verdict",
    "headhunter", "cornered_beast", "starburst", "seekers_eye", "blink_shot", "deadeye",
    "phantom_step", "meteor_crash", "comet_wings", "soulbound", "sages_insight", "arrow_storm",
    "skyhook", "ascension_core", "paradox_core", "boundless_core",
];

fn id(name: &str) -> Option<Identifier> {
    Identifier::parse(&format!("beyond_mortal:{name}")).ok()
}

pub fn check(host: &mut dyn ServerHost, player: PlayerRef) {
    let mut done = |name: &str| {
        id(name)
            .and_then(|id| player.advancement_progress(host, &id))
            .is_some_and(|progress| progress.done)
    };
    if done("beyond_mortal") {
        // Covers a full inventory at the time, and grants by command.
        crown::reward(host, player);
        return;
    }
    if !OTHERS.iter().all(|name| done(name)) {
        return;
    }
    if let Some(id) = id("beyond_mortal") {
        player.award_advancement(host, &id, None);
        crown::reward(host, player);
    }
}

/// Battle Axe: a held axe with enough combat enchantments.
pub fn battle_axe(host: &mut dyn ServerHost, player: PlayerRef, held: Option<&ItemStack>) {
    let Some(stack) = held else {
        return;
    };
    if !stack.item().id(host).ends_with("_axe") {
        return;
    }
    let list = stack.enchantments();
    let needed = config::get("general", "battle_axe") as usize;
    if combat_count(list.iter().map(|(id, _)| id.as_str())) < needed {
        return;
    }
    let Some(id) = id("battle_axe") else { return };
    if player.advancement_progress(host, &id).is_some_and(|p| !p.done) {
        player.award_advancement(host, &id, None);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn tool_enchantments_do_not_count() {
        let list = ["minecraft:efficiency", "minecraft:unbreaking", "minecraft:sharpness", "beyond_mortal:skyfall"];
        assert_eq!(combat_count(list.into_iter()), 2);
    }
}
