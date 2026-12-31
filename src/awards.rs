//! Beyond Mortal: granted once every other achievement is done.
use mod_api::{Identifier, PlayerRef, ServerHost};

/// Advancement files, matching tools/gen_data.py.
const OTHERS: [&str; 32] = [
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
    if done("beyond_mortal") || !OTHERS.iter().all(|name| done(name)) {
        return;
    }
    if let Some(id) = id("beyond_mortal") {
        player.award_advancement(host, &id, None);
    }
}
