"""Writes the data-only enchantments into data/. Run: python tools/gen_data.py"""
import json
from pathlib import Path

ROOT = Path(__file__).resolve().parent.parent
NS = "beyond_mortal"


def save(rel, obj):
    path = ROOT / "data" / rel
    path.parent.mkdir(parents=True, exist_ok=True)
    path.write_text(json.dumps(obj, indent=2) + "\n", encoding="utf-8")


def linear(base, step):
    return {"type": "minecraft:linear", "base": base, "per_level_above_first": step}


def cost(base, step):
    return {"base": base, "per_level_above_first": step}


def enchantment(key, name, max_level, items, slot, effects, weight=2, primary=None):
    data = {
        # A literal name: Horizon ignores a translation's fallback and shows the id instead.
        # Gold sets these apart from vanilla's grey. The code is inside the text because
        # Horizon's item tooltip ignores the style's colour; vanilla reads both.
        "description": {"text": "\u00a76" + name, "color": "gold"},
        "supported_items": items if isinstance(items, list) or ":" in items else f"#minecraft:enchantable/{items}",
        "weight": weight,
        "max_level": max_level,
        "min_cost": cost(10, 10),
        "max_cost": cost(40, 10),
        "anvil_cost": 4,
        "slots": [slot],
        "effects": effects,
    }
    if primary:
        data["primary_items"] = f"#minecraft:enchantable/{primary}"
    save(f"{NS}/enchantment/{key}.json", data)
    return f"{NS}:{key}"


def on_hit(effect):
    """One effect per entry: Horizon skips grouped (all_of) on-hit effects."""
    return {"minecraft:post_attack": [{
        "enchanted": "attacker",
        "affected": "victim",
        "effect": effect,
        "requirements": {"type": "minecraft:damage_source_properties", "predicate": {"is_direct": True}},
    }]}


def mob_effect(effect, seconds, amplifier):
    return {"type": "minecraft:apply_mob_effect", "to_apply": f"minecraft:{effect}",
            "min_duration": seconds, "max_duration": seconds,
            "min_amplifier": amplifier, "max_amplifier": amplifier}


def attribute(key, name, amount, operation="add_value"):
    return {"minecraft:attributes": [{"attribute": f"minecraft:{name}", "amount": amount,
                                      "id": f"{NS}:enchantment.{key}", "operation": operation}]}


keys = [
    enchantment("winters_bite", "Winter's Bite", 3, "weapon", "mainhand",
                on_hit(mob_effect("slowness", linear(2.0, 1.0), 1)), primary="melee_weapon"),
    enchantment("serpents_kiss", "Serpent's Kiss", 3, "weapon", "mainhand",
                on_hit(mob_effect("poison", linear(3.0, 2.0), 0)), primary="melee_weapon"),
    # Lightning is in src/: Horizon does not run a summon effect
    enchantment("skyfall", "Skyfall", 3, "weapon", "mainhand", {}, weight=1, primary="melee_weapon"),
    # +2 hearts per level
    enchantment("titans_heart", "Titan's Heart", 3, "chest_armor", "chest",
                attribute("titans_heart", "max_health", linear(4.0, 4.0)), weight=1),
    enchantment("moon_leap", "Moon Leap", 2, "foot_armor", "feet",
                {"minecraft:attributes": [
                    attribute("moon_leap", "jump_strength", linear(0.12, 0.12))["minecraft:attributes"][0],
                    attribute("moon_leap", "safe_fall_distance", linear(1.5, 1.5))["minecraft:attributes"][0],
                ]}),
    enchantment("windrunner", "Windrunner", 3, "leg_armor", "legs",
                attribute("windrunner", "movement_speed", linear(0.1, 0.1), "add_multiplied_base")),
    # Potion effects are given in src/: Horizon does not run tick effects
    enchantment("tidecaller", "Tidecaller", 1, "head_armor", "head", {}, weight=1),
    enchantment("owl_sight", "Owl Sight", 1, "head_armor", "head", {}, weight=1),
]

# Behaviour is in src/lib.rs
keys += [
    enchantment("motherlode", "Motherlode", 1, "#minecraft:pickaxes", "mainhand", {}, weight=1),
    enchantment("lumberjacks_wrath", "Lumberjack's Wrath", 1, "#minecraft:axes", "mainhand", {}, weight=1),
]


BOWS = ["minecraft:bow", "minecraft:crossbow"]
save(f"{NS}/tags/item/diggers.json", {"values": ["#minecraft:pickaxes", "#minecraft:shovels"]})


def coded(key, name, items, slot, max_level=1, weight=2, primary=None):
    return enchantment(key, name, max_level, items, slot, {}, weight, primary)


keys += [
    coded("maelstrom", "Maelstrom", ["minecraft:trident"], "mainhand", 3),
    coded("tidal_rush", "Tidal Rush", ["minecraft:trident"], "hand", 3),
    coded("grapple", "Grapple", ["minecraft:fishing_rod"], "hand"),
    coded("anglers_fortune", "Angler's Fortune", ["minecraft:fishing_rod"], "hand", 3),
    coded("bulwark", "Bulwark", ["minecraft:shield"], "hand", 2),
    coded("retaliation", "Retaliation", ["minecraft:shield"], "hand", 3),
    coded("quake", "Quake", ["minecraft:mace"], "mainhand", 3),
    coded("sky_step", "Sky Step", "foot_armor", "feet", weight=1),
    coded("magnetism", "Magnetism", "leg_armor", "legs", 3),
    coded("haste", "Haste", "mining", "mainhand", 3),
    coded("earthshaker", "Earthshaker", f"#{NS}:diggers", "mainhand", weight=1),
    coded("dragons_breath_forge", "Dragon's Breath Forge", "#minecraft:pickaxes", "mainhand"),
    coded("void_pocket", "Void Pocket", "mining", "mainhand"),
    coded("reapers_sweep", "Reaper's Sweep", "#minecraft:hoes", "mainhand"),
    coded("bloodthirst", "Bloodthirst", "weapon", "mainhand", 3, primary="melee_weapon"),
    coded("final_verdict", "Final Verdict", "weapon", "mainhand", 3, primary="melee_weapon"),
    coded("headhunter", "Headhunter", "weapon", "mainhand", 3, primary="melee_weapon"),
    coded("cornered_beast", "Cornered Beast", "weapon", "mainhand", 3, primary="melee_weapon"),
    coded("starburst", "Starburst", BOWS, "mainhand", weight=1),
    coded("seekers_eye", "Seeker's Eye", BOWS, "mainhand", weight=1),
    coded("blink_shot", "Blink Shot", BOWS, "mainhand", weight=1),
    coded("deadeye", "Deadeye", BOWS, "mainhand", 3),
    coded("phantom_step", "Phantom Step", "chest_armor", "chest", 3, weight=1),
    coded("meteor_crash", "Meteor Crash", "foot_armor", "feet", 3),
    coded("comet_wings", "Comet Wings", ["minecraft:elytra"], "chest", 3, weight=1),
    coded("soulbound", "Soulbound", "vanishing", "any", weight=1),
    # XP is raised in src/
    enchantment("sages_insight", "Sage's Insight", 3, "#minecraft:enchantable/weapon", "mainhand", {}),
    enchantment("arrow_storm", "Arrow Storm", 1, BOWS, "mainhand", {
        "minecraft:projectile_count": [{"effect": {"type": "minecraft:add", "value": 4}}],
        "minecraft:projectile_spread": [{"effect": {"type": "minecraft:add", "value": 12}}],
    }, weight=1),
    enchantment("skyhook", "Skyhook", 3, BOWS, "mainhand", {"minecraft:post_attack": [{
        "enchanted": "attacker", "affected": "victim",
        "effect": mob_effect("levitation", linear(1.0, 0.5), 1),
    }]}),
]

# Sage's Insight also covers mining tools, so it lists both.
save(f"{NS}/tags/item/sage_items.json", {"values": ["#minecraft:enchantable/weapon", "#minecraft:enchantable/mining"]})
sage = ROOT / "data" / NS / "enchantment" / "sages_insight.json"
data = json.loads(sage.read_text(encoding="utf-8"))
data["supported_items"] = f"#{NS}:sage_items"
save(f"{NS}/enchantment/sages_insight.json", data)

for key in ("starburst", "arrow_storm"):
    path = ROOT / "data" / NS / "enchantment" / f"{key}.json"
    data = json.loads(path.read_text(encoding="utf-8"))
    data["exclusive_set"] = f"#{NS}:exclusive_set/barrage"
    save(f"{NS}/enchantment/{key}.json", data)
save(f"{NS}/tags/enchantment/exclusive_set/barrage.json",
     {"values": [f"{NS}:starburst", f"{NS}:arrow_storm"]})

# non_treasure feeds the enchanting table, villager trades and loot
save("minecraft/tags/enchantment/non_treasure.json", {"replace": False, "values": keys})

# Limit Breaker cores: vanilla echo shards marked with custom data, so players install nothing
CORES = {
    "ascension": ("Ascension Core", "light_purple", "minecraft:nether_star", "minecraft:netherite_ingot", "minecraft:blaze_rod"),
    "paradox": ("Paradox Core", "aqua", "minecraft:ender_eye", "minecraft:amethyst_block", "minecraft:echo_shard"),
    "boundless": ("Boundless Core", "gold", "minecraft:anvil", "minecraft:diamond_block", "minecraft:emerald_block"),
}
# Gradient ends of each core's name.
GRADIENT = {"ascension": (0xff6ad5, 0x8a5cff), "paradox": (0x4df3ff, 0x3b7bff), "boundless": (0xffe259, 0xff8a00)}


def shimmer(text, start, end):
    """A colour gradient between two animated (obfuscated) sparkles. src/anvil.rs does the same."""
    def mix(i):
        t = i / max(len(text) - 1, 1)
        rgb = [round((start >> s & 255) * (1 - t) + (end >> s & 255) * t) for s in (16, 8, 0)]
        return "#" + "".join(f"{v:02x}" for v in rgb)

    def sparkle(color):
        return {"text": "||", "obfuscated": True, "color": color}

    letters = [{"text": c, "color": mix(i)} for i, c in enumerate(text)]
    parts = [sparkle(mix(0)), {"text": " "}, *letters, {"text": " "}, sparkle(mix(len(text) - 1))]
    return {"text": "", "italic": False, "extra": parts}


# What each core's tooltip says.
CORE_LORE = {
    "ascension": ["Use in an anvil on maxed gear", "Raises its enchantments past the normal limit"],
    "paradox": ["Use in an anvil on any item", "It can then take enchantments that conflict"],
    "boundless": ["Use in an anvil on any item", "Its anvil work is never Too Expensive"],
}
for core, (name, color, centre, corner, edge) in CORES.items():
    lore = [shimmer("Limit Breaker", *GRADIENT[core])]
    lore += [{"text": line, "color": "gray", "italic": False} for line in CORE_LORE[core]]
    save(f"{NS}/recipe/{core}_core.json", {
        "type": "minecraft:crafting_shaped",
        "category": "misc",
        "key": {"C": corner, "E": edge, "M": centre},
        "pattern": ["CEC", "EME", "CEC"],
        "result": {"id": "minecraft:echo_shard", "components": {
            "minecraft:item_name": shimmer(name, *GRADIENT[core]),
            "minecraft:lore": lore,
            "minecraft:custom_data": {NS: core},
            "minecraft:enchantment_glint_override": True,
        }},
    })


# Achievements
def advancement(key, title, description, icon, criteria, parent=f"{NS}:root", frame="task", any_of=True):
    data = {
        "display": {"title": title, "description": description, "icon": {"id": icon}, "frame": frame},
        "parent": parent,
        "criteria": criteria,
    }
    if any_of:
        data["requirements"] = [list(criteria)]
    save(f"{NS}/advancement/{key}.json", data)


def has(predicates):
    return {"trigger": "minecraft:inventory_changed",
            "conditions": {"items": [{"predicates": predicates}]}}


def has_enchantment(full):
    return {component: has({f"minecraft:{component}": [{"enchantments": full}]})
            for component in ("enchantments", "stored_enchantments")}


save(f"{NS}/advancement/root.json", {
    "display": {"title": "Beyond Mortal", "description": "New powers await",
                "icon": {"id": "minecraft:enchanting_table"},
                "background": "minecraft:gui/advancements/backgrounds/end",
                "show_toast": False, "announce_to_chat": False},
    "criteria": {"joined": {"trigger": "minecraft:tick"}},
})

for full in keys:
    key = full.split(":")[1]
    name = json.loads((ROOT / "data" / NS / "enchantment" / f"{key}.json").read_text(encoding="utf-8"))["description"]["text"][2:]
    advancement(key, name, f"Get {name}", "minecraft:enchanted_book", has_enchantment(full))
for core, (name, *_) in CORES.items():
    advancement(f"{core}_core", name, f"Craft the {name}", "minecraft:echo_shard",
                {"core": has({"minecraft:custom_data": f'{{{NS}:"{core}"}}'})}, frame="goal")

# Skyfall goes on swords and axes, from the enchanting table too.
save(f"{NS}/tags/item/skyfall_items.json", {"values": ["#minecraft:enchantable/melee_weapon", "#minecraft:axes"]})
skyfall = ROOT / "data" / NS / "enchantment" / "skyfall.json"
data = json.loads(skyfall.read_text(encoding="utf-8"))
data["primary_items"] = f"#{NS}:skyfall_items"
save(f"{NS}/enchantment/skyfall.json", data)

# Granted by the mod (src/awards.rs), which counts the axe's combat enchantments.
advancement("battle_axe", "Battle Axe", "Put several combat enchantments on an axe", "minecraft:netherite_axe",
            {"axe": {"trigger": "minecraft:impossible"}}, frame="goal")

# Granted by the mod once every other achievement is earned.
advancement("beyond_mortal", "Beyond Mortal", "Earn every other Beyond Mortal achievement", "minecraft:nether_star",
            {"all": {"trigger": "minecraft:impossible"}}, frame="challenge", any_of=False)

# Books in structure chests of all three dimensions. A loot modifier adds to vanilla's
# table without replacing it, and gives our books their own chance beside vanilla's.
save(f"{NS}/tags/enchantment/all.json", {"values": keys})
# Where each book is common. It can still turn up in the other two, ten times more rarely.
HOMES = {
    "overworld": ["motherlode", "lumberjacks_wrath", "earthshaker", "reapers_sweep", "sages_insight",
                  "maelstrom", "tidal_rush", "grapple", "anglers_fortune", "haste", "tidecaller", "windrunner", "moon_leap", "winters_bite", "bloodthirst", "arrow_storm",
                  "deadeye"],
    "nether": ["dragons_breath_forge", "serpents_kiss", "final_verdict", "headhunter", "cornered_beast",
               "starburst", "titans_heart", "meteor_crash", "bulwark", "retaliation", "quake"],
    "end": ["void_pocket", "skyfall", "seekers_eye", "blink_shot", "skyhook", "owl_sight", "phantom_step",
            "comet_wings", "soulbound", "sky_step", "magnetism"],
}
assert sorted(sum(HOMES.values(), [])) == sorted(k.split(":")[1] for k in keys)
for dimension in HOMES:
    entries = [{
        "type": "minecraft:item", "weight": 10 if key in HOMES[dimension] else 1, "name": "minecraft:book",
        "modifier": {"type": "minecraft:enchant_randomly", "options": f"{NS}:{key}"},
    } for names in HOMES.values() for key in names]
    save(f"{NS}/loot_table/chest_book_{dimension}.json",
         {"type": "minecraft:chest", "pools": [{"rolls": 1, "entries": entries}]})

# (dimension, chance of a book) -> chests
CHESTS = {
    ("overworld", 0.12): ["simple_dungeon", "abandoned_mineshaft", "desert_pyramid", "jungle_temple",
                          "pillager_outpost", "igloo_chest", "shipwreck_treasure", "buried_treasure",
                          "underwater_ruin_big", "stronghold_corridor", "stronghold_crossing",
                          "trial_chambers/corridor"],
    ("overworld", 0.35): ["ancient_city", "woodland_mansion", "stronghold_library",
                          "trial_chambers/reward_rare"],
    ("nether", 0.20): ["nether_bridge", "bastion_bridge", "bastion_hoglin_stable", "bastion_other",
                       "ruined_portal"],
    ("nether", 0.35): ["bastion_treasure"],
    ("end", 0.35): ["end_city_treasure"],
}
for (dimension, chance), chests in CHESTS.items():
    for chest in chests:
        save(f"{NS}/loot_modifiers/{chest.replace('/', '_')}.json", {
            "type": "neoforge:add_table",
            "condition": {"type": "minecraft:all_of", "terms": [
                {"type": "neoforge:loot_table_id", "loot_table_id": f"minecraft:chests/{chest}"},
                {"type": "minecraft:random_chance", "chance": chance},
            ]},
            "table": f"{NS}:chest_book_{dimension}",
        })

print(len(keys), "enchantments written")
