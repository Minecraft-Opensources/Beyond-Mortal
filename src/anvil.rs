//! The Limit Breaker cores, applied in an anvil.
use std::collections::BTreeMap;

use mod_api::{AnvilUpdateEvent, Compound, ItemStack, Tag};

use crate::config;

const CUSTOM: &str = "minecraft:custom_data";
const STORED: &str = "minecraft:stored_enchantments";
const OWN: &str = "minecraft:enchantments";

/// Vanilla maximum levels of the enchantments the Ascension Core may raise. Fortune and
/// Looting are left out on purpose.
const ASCENDABLE: [(&str, u32); 14] = [
    ("sharpness", 5),
    ("smite", 5),
    ("bane_of_arthropods", 5),
    ("efficiency", 5),
    ("unbreaking", 3),
    ("power", 5),
    ("protection", 4),
    ("fire_protection", 4),
    ("blast_protection", 4),
    ("projectile_protection", 4),
    ("feather_falling", 4),
    ("density", 5),
    ("breach", 4),
    ("impaling", 5),
];

fn components(stack: &ItemStack) -> Compound {
    stack
        .components()
        .map(|c| c.as_nbt().clone())
        .unwrap_or_default()
}

fn custom(stack: &ItemStack) -> Compound {
    match components(stack).get(&CUSTOM.into()) {
        Some(Tag::Compound(data)) => data.clone(),
        _ => Compound::default(),
    }
}

/// Which core a stack is.
pub fn core(stack: &ItemStack) -> Option<String> {
    match custom(stack).get(&"beyond_mortal".into()) {
        Some(Tag::String(name)) => Some(name.to_string_lossy()),
        _ => None,
    }
}

fn marked(stack: &ItemStack, mark: &str) -> bool {
    custom(stack).get(&mark.into()).is_some()
}

fn with_mark(stack: &ItemStack, mark: &str) -> Option<ItemStack> {
    let mut patch = components(stack);
    let mut data = custom(stack);
    data.insert(mark.into(), Tag::Byte(1));
    patch.insert(CUSTOM.into(), Tag::Compound(data));
    let mut out = stack.clone();
    out.set_components(patch).ok()?;
    Some(out)
}

fn with_enchantments(
    stack: &ItemStack,
    component: &str,
    levels: &BTreeMap<String, u32>,
) -> Option<ItemStack> {
    let mut map = Compound::default();
    for (id, level) in levels {
        map.insert(id.as_str().into(), Tag::Int(*level as i32));
    }
    let mut patch = components(stack);
    patch.insert(component.into(), Tag::Compound(map));
    let mut out = stack.clone();
    out.set_components(patch).ok()?;
    Some(out)
}

/// Raises every allowed enchantment already at its vanilla maximum, up to `top`.
pub fn ascend(levels: &mut BTreeMap<String, u32>, top: u32) -> bool {
    let mut changed = false;
    for (id, level) in levels.iter_mut() {
        let max = ASCENDABLE
            .iter()
            .find(|(name, _)| id.strip_prefix("minecraft:") == Some(*name))
            .map(|(_, max)| *max);
        if max.is_some_and(|max| *level >= max && *level < top) {
            *level += 1;
            changed = true;
        }
    }
    changed
}

/// Every enchantment of both, ignoring conflicts; the higher level wins.
pub fn merge(into: &mut BTreeMap<String, u32>, from: Vec<(String, u32)>) -> bool {
    let mut changed = false;
    for (id, level) in from {
        let old = into.entry(id).or_insert(0);
        if level > *old {
            *old = level;
            changed = true;
        }
    }
    changed
}

pub fn update(event: &mut AnvilUpdateEvent<'_>) {
    let update = &mut *event.update;
    let Some(right) = update.right.clone() else {
        return;
    };
    let left = update.left.clone();
    let book = !left.stored_enchantments().is_empty();
    let component = if book { STORED } else { OWN };
    let mut levels: BTreeMap<String, u32> = if book {
        left.stored_enchantments().into_iter().collect()
    } else {
        left.enchantments().into_iter().collect()
    };

    let used = core(&right);
    // A core switched off does nothing in the anvil.
    let result = match used.as_deref() {
        Some(name) if !config::enabled(name) => None,
        Some("ascension") => ascend(&mut levels, config::get("ascension", "max") as u32)
            .then(|| with_enchantments(&left, component, &levels))
            .flatten()
            .map(|out| (out, config::get("ascension", "cost"))),
        Some(name @ ("paradox" | "boundless")) => {
            let mark = format!("bm_{name}");
            (!marked(&left, &mark))
                .then(|| with_mark(&left, &mark))
                .flatten()
                .map(|out| (out, config::get(name, "cost")))
        }
        Some(_) => None,
        // A marked item merges another source's enchantments, conflicts and all.
        None if marked(&left, "bm_paradox") && config::enabled("paradox") => {
            let mut from = right.stored_enchantments();
            if right.item() == left.item() {
                from.extend(right.enchantments());
            }
            let cost = 5 + from.iter().map(|(_, level)| *level as i32).sum::<i32>();
            merge(&mut levels, from)
                .then(|| with_enchantments(&left, component, &levels))
                .flatten()
                .map(|out| (out, cost))
        }
        None => None,
    };

    if let Some((out, cost)) = result {
        update.output = Some(out);
        update.xp_cost = cost;
        update.material_cost = 1;
    }
    // Boundless: never "Too Expensive!".
    let cap = config::get("boundless", "cap");
    if marked(&left, "bm_boundless") && config::enabled("boundless") && update.xp_cost > cap {
        if update.output.is_none() {
            update.output = update.vanilla.output.clone();
        }
        update.xp_cost = cap;
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn levels(list: &[(&str, u32)]) -> BTreeMap<String, u32> {
        list.iter().map(|(id, l)| (id.to_string(), *l)).collect()
    }

    #[test]
    fn ascension_stops_at_ten_and_skips_fortune() {
        let mut l = levels(&[("minecraft:sharpness", 10), ("minecraft:fortune", 3)]);
        assert!(!ascend(&mut l, 10));
        let mut l = levels(&[("minecraft:sharpness", 5), ("minecraft:efficiency", 4)]);
        assert!(ascend(&mut l, 10));
        assert_eq!(l["minecraft:sharpness"], 6);
        assert_eq!(l["minecraft:efficiency"], 4);
    }

    #[test]
    fn merging_keeps_conflicting_enchantments() {
        let mut l = levels(&[("minecraft:infinity", 1)]);
        assert!(merge(&mut l, vec![("minecraft:mending".into(), 1)]));
        assert_eq!(l.len(), 2);
    }
}
