//! Break-triggered enchantments: Motherlode, Lumberjack, Earthshaker, Reaper's Sweep,
//! Void Pocket and Dragon's Breath Forge.
use std::collections::HashMap;

use mod_api::{
    BlockDropsEvent, BlockState, BlockUpdateFlags, BreakBlockEvent, Flow, HostBlockStates,
    Identifier, ItemKey, ItemStack, PlayerRef, ServerHost, Text,
};

use crate::{config, fx, search, util};

/// Ores of one group make one vein, so stone and deepslate variants go together.
const ORE_TAGS: [&str; 8] = [
    "minecraft:coal_ores",
    "minecraft:iron_ores",
    "minecraft:copper_ores",
    "minecraft:gold_ores",
    "minecraft:redstone_ores",
    "minecraft:lapis_ores",
    "minecraft:diamond_ores",
    "minecraft:emerald_ores",
];
const OTHER_ORES: [&str; 2] = ["minecraft:nether_quartz_ore", "minecraft:ancient_debris"];
const BUILT_TAGS: [&str; 6] = [
    "minecraft:planks",
    "minecraft:wooden_stairs",
    "minecraft:wooden_slabs",
    "minecraft:wooden_fences",
    "minecraft:doors",
    "minecraft:beds",
];
const SMELTED: [(&str, &str); 13] = [
    ("raw_iron", "iron_ingot"),
    ("raw_gold", "gold_ingot"),
    ("raw_copper", "copper_ingot"),
    ("ancient_debris", "netherite_scrap"),
    ("cobblestone", "stone"),
    ("cobbled_deepslate", "deepslate"),
    ("sand", "glass"),
    ("red_sand", "glass"),
    ("clay_ball", "brick"),
    ("netherrack", "nether_brick"),
    ("cactus", "green_dye"),
    ("wet_sponge", "sponge"),
    ("chorus_fruit", "popped_chorus_fruit"),
];

/// Woods whose logs burn to charcoal, in all four forms.
const WOODS: [&str; 9] = [
    "oak", "spruce", "birch", "jungle", "acacia", "dark_oak", "mangrove", "cherry", "pale_oak",
];

pub type Smelting = HashMap<ItemKey, ItemKey>;

pub fn smelting(host: &dyn ServerHost) -> Smelting {
    let key = |name: &str| {
        let id = Identifier::parse(&format!("minecraft:{name}")).ok()?;
        host.item_key(&id)
    };
    let logs = WOODS.iter().flat_map(|wood| {
        [
            format!("{wood}_log"),
            format!("{wood}_wood"),
            format!("stripped_{wood}_log"),
            format!("stripped_{wood}_wood"),
        ]
    });
    SMELTED
        .iter()
        .map(|(from, to)| ((*from).to_owned(), *to))
        .chain(logs.map(|log| (log, "charcoal")))
        .filter_map(|(from, to)| Some((key(&from)?, key(to)?)))
        .collect()
}

/// Dragon's Breath Forge: swap each drop for its smelted form.
pub fn forge(smelting: &Smelting, event: &mut BlockDropsEvent<'_>) -> bool {
    let mut smelted = false;
    if event
        .tool
        .is_none_or(|tool| util::level(tool, "dragons_breath_forge") == 0)
    {
        return false;
    }
    for drop in event.drops.iter_mut() {
        if let Some(&to) = smelting.get(&drop.stack.item())
            && let Some(stack) = ItemStack::new(to, drop.stack.count())
        {
            drop.stack = stack;
            smelted = true;
        }
    }
    smelted
}

fn in_tag(host: &dyn ServerHost, state: BlockState, tag: &str) -> bool {
    host.block_in_tag(state.block(), tag) == Some(true)
}

fn property(host: &dyn ServerHost, state: BlockState, name: &str) -> Option<String> {
    state
        .property(&host.block_states(), name)
        .ok()
        .flatten()
        .map(str::to_owned)
}

fn ripe(host: &dyn ServerHost, state: BlockState) -> bool {
    let age = property(host, state, "age");
    let is = |id| host.block_key(id) == Some(state.block());
    if is("minecraft:melon") || is("minecraft:pumpkin") {
        // The fruit itself is the harvest; its stem stays.
        true
    } else if is("minecraft:cocoa") {
        age.as_deref() == Some("2")
    } else if is("minecraft:beetroots") || is("minecraft:nether_wart") {
        age.as_deref() == Some("3")
    } else {
        in_tag(host, state, "minecraft:crops") && age.as_deref() == Some("7")
    }
}

/// The other blocks to break with the one at `event.pos`, and the enchantment that asked.
fn extra_blocks(
    host: &dyn ServerHost,
    player: PlayerRef,
    tool: &ItemStack,
    event: &BreakBlockEvent<'_>,
) -> Option<(&'static str, Vec<search::Pos>)> {
    let origin = event.state;
    let level = player.level(host)?;
    let block_at = |p| level.block_state(host, p);
    // A tool too weak for a block would destroy it and drop nothing.
    let harvests = |s| player.has_correct_tool_for_drops(host, s) == Some(true);

    if util::level(tool, "motherlode") > 0 {
        let group = ORE_TAGS.iter().copied().find(|tag| in_tag(host, origin, tag));
        let other = OTHER_ORES
            .iter()
            .any(|id| host.block_key(id) == Some(origin.block()));
        if (group.is_some() || other) && harvests(origin) {
            let limit = config::get("motherlode", "limit") as usize;
            let found = search::vein(event.pos, limit, |p| {
                block_at(p).is_some_and(|s| {
                    harvests(s)
                        && match group {
                            Some(tag) => in_tag(host, s, tag),
                            None => s.block() == origin.block(),
                        }
                })
            });
            return Some(("motherlode", found));
        }
    }

    if util::level(tool, "lumberjacks_wrath") > 0
        && in_tag(host, origin, "minecraft:logs_that_burn")
    {
        let found = search::tree(
            event.pos,
            config::get("lumberjacks_wrath", "limit") as usize,
            |p| block_at(p).is_some_and(|s| s.block() == origin.block()),
            |p| {
                block_at(p).is_some_and(|s| {
                    // Leaves a player places are persistent.
                    in_tag(host, s, "minecraft:leaves")
                        && property(host, s, "persistent").as_deref() == Some("false")
                })
            },
            |p| block_at(p).is_some_and(|s| BUILT_TAGS.iter().any(|t| in_tag(host, s, t))),
        )?;
        return Some(("lumberjacks_wrath", found));
    }

    if util::level(tool, "earthshaker") > 0 {
        let tag = ["minecraft:mineable/pickaxe", "minecraft:mineable/shovel"]
            .into_iter()
            .find(|t| in_tag(host, origin, t))?;
        let eye = player.entity().eye_position(host)?;
        let face = search::facing_axis(eye, event.pos);
        let radius = config::get("earthshaker", "radius");
        let found = search::square(event.pos, face, radius, |p| {
            block_at(p).is_some_and(|s| {
                in_tag(host, s, tag)
                    && harvests(s)
                    && host
                        .block_states()
                        .destroy_speed(s)
                        .is_some_and(|speed| (0.0..=5.0).contains(&speed))
            })
        });
        return Some(("earthshaker", found));
    }

    if util::level(tool, "reapers_sweep") > 0 && ripe(host, origin) {
        let radius = config::get("reapers_sweep", "radius");
        let found = search::square(event.pos, 1, radius, |p| {
            block_at(p).is_some_and(|s| ripe(host, s))
        });
        return Some(("reapers_sweep", found));
    }
    None
}

/// The natural leaves and mangrove roots that go with a felled tree.
fn canopy(
    host: &dyn ServerHost,
    player: PlayerRef,
    origin: search::Pos,
    logs: &[search::Pos],
) -> Vec<search::Pos> {
    let Some(level) = player.level(host) else {
        return Vec::new();
    };
    let block_at = |p| level.block_state(host, p);
    let mut found = search::foliage(logs, |p| {
        let state = block_at(p)?;
        if !in_tag(host, state, "minecraft:leaves")
            || property(host, state, "persistent").as_deref() != Some("false")
        {
            return None;
        }
        property(host, state, "distance")?.parse().ok()
    });
    let roots = host.block_key("minecraft:mangrove_roots");
    found.extend(search::roots(logs, origin, |p| {
        block_at(p).is_some_and(|s| Some(s.block()) == roots)
    }));
    found
}

/// Sets a freshly harvested crop back to age 0.
fn replant(host: &mut dyn ServerHost, player: PlayerRef, pos: search::Pos, crop: BlockState) {
    let Ok(young) = crop.with(&host.block_states(), "age", "0") else {
        return;
    };
    if let Some(level) = player.level(host) {
        let flags = BlockUpdateFlags::NEIGHBORS | BlockUpdateFlags::CLIENTS;
        let _ = level.set_block(host, pos, young, flags);
    }
}

fn show(host: &mut dyn ServerHost, player: PlayerRef, pos: search::Pos, name: &str) {
    if let Some(level) = player.level(host) {
        fx::play(host, level, pos.map(|c| f64::from(c) + 0.5), name);
    }
}

/// Handles the player's break. Our own breaks come back through the hook, so the caller guards.
pub fn break_block(host: &mut dyn ServerHost, player: PlayerRef, event: &BreakBlockEvent<'_>) -> Flow {
    let Some(tool) = util::held(host, player) else {
        return Flow::Continue;
    };
    let pocket = util::level(&tool, "void_pocket") > 0;
    let sneaking = player.is_secondary_use_active(host) != Some(false);
    let extra = (!sneaking)
        .then(|| extra_blocks(host, player, &tool, event))
        .flatten();

    let Some((enchantment, blocks)) = extra else {
        // Void Pocket alone: break it ourselves, into the inventory.
        if pocket && player.destroy_block(host, event.pos, true) {
            show(host, player, event.pos, "void_pocket");
            return Flow::Cancel;
        }
        return Flow::Continue;
    };
    let replanting = enchantment == "reapers_sweep";
    // Read the canopy before the logs go, while the leaf distances still point at them.
    let canopy = if enchantment == "lumberjacks_wrath" && config::get(enchantment, "leaves") != 0 {
        canopy(host, player, event.pos, &blocks)
    } else {
        Vec::new()
    };
    if blocks.len() > 1 {
        show(host, player, event.pos, enchantment);
        if enchantment == "motherlode" {
            let line = format!("Motherlode: {} ores", blocks.len());
            let _ = player.action_bar(host, Text::literal(line));
        }
    }
    for pos in blocks {
        // Stop when the tool breaks.
        if util::held_level(host, player, enchantment) == 0 {
            break;
        }
        let crop = player.level(host).and_then(|l| l.block_state(host, pos));
        if player.destroy_block(host, pos, pocket)
            && replanting
            && let Some(crop) = crop
        {
            replant(host, player, pos, crop);
        }
    }
    if let Some(level) = player.level(host) {
        for pos in canopy {
            // As the player could: no spawn-protected blocks. Drops as usual, no tool wear.
            if player.break_canceled(host, pos) == Some(false) {
                let _ = level.destroy_block(host, pos, true, None, false);
            }
        }
    }
    // The origin is already broken, by the loop.
    Flow::Cancel
}
