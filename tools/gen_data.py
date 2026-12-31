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
        # fallback: players without the mod see this name
        "description": {"translate": f"enchantment.{NS}.{key}", "fallback": name},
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


def on_hit(effects, chance=None):
    terms = [{"type": "minecraft:damage_source_properties", "predicate": {"is_direct": True}}]
    if chance:
        terms.append({"type": "minecraft:random_chance",
                      "chance": {"type": "minecraft:enchantment_level", "amount": chance}})
    return {"minecraft:post_attack": [{
        "enchanted": "attacker",
        "affected": "victim",
        "effect": {"type": "minecraft:all_of", "effects": effects},
        "requirements": {"type": "minecraft:all_of", "terms": terms},
    }]}


def mob_effect(effect, seconds, amplifier):
    return {"type": "minecraft:apply_mob_effect", "to_apply": f"minecraft:{effect}",
            "min_duration": seconds, "max_duration": seconds,
            "min_amplifier": amplifier, "max_amplifier": amplifier}


def particles(kind):
    return {"type": "minecraft:spawn_particles", "particle": {"type": f"minecraft:{kind}"},
            "horizontal_position": {"type": "in_bounding_box"},
            "vertical_position": {"type": "in_bounding_box"},
            "horizontal_velocity": {"base": 0.0}, "vertical_velocity": {"base": 0.05},
            "speed": 0.1}


def sound(event):
    return {"type": "minecraft:play_sound", "sound": f"minecraft:{event}", "volume": 1.0, "pitch": 1.0}


def attribute(key, name, amount, operation="add_value"):
    return {"minecraft:attributes": [{"attribute": f"minecraft:{name}", "amount": amount,
                                      "id": f"{NS}:enchantment.{key}", "operation": operation}]}


def while_worn(effect):
    """Refreshes a potion effect once a second. 15s keeps night vision from flashing."""
    return {"minecraft:tick": [{
        "effect": mob_effect(effect, 15.0, 0),
        "requirements": {"type": "minecraft:entity_properties", "entity": "this",
                         "predicate": {"minecraft:periodic_tick": 20}},
    }]}


keys = [
    enchantment("winters_bite", "Winter's Bite", 3, "weapon", "mainhand",
                on_hit([mob_effect("slowness", linear(2.0, 1.0), 1),
                        particles("snowflake"), sound("block.glass.break")]),
                primary="melee_weapon"),
    enchantment("serpents_kiss", "Serpent's Kiss", 3, "weapon", "mainhand",
                on_hit([mob_effect("poison", linear(3.0, 2.0), 0),
                        particles("item_slime"), sound("entity.spider.ambient")]),
                primary="melee_weapon"),
    # 5% per level
    enchantment("skyfall", "Skyfall", 3, "weapon", "mainhand",
                on_hit([{"type": "minecraft:summon_entity", "entity": "minecraft:lightning_bolt"},
                        sound("item.trident.thunder")], chance=0.05),
                weight=1, primary="melee_weapon"),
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
    enchantment("tidecaller", "Tidecaller", 1, "head_armor", "head",
                while_worn("water_breathing"), weight=1),
    enchantment("owl_sight", "Owl Sight", 1, "head_armor", "head",
                while_worn("night_vision"), weight=1),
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
    enchantment("sages_insight", "Sage's Insight", 3, "#minecraft:enchantable/weapon", "mainhand", {
        "minecraft:mob_experience": [{"effect": {"type": "minecraft:multiply", "factor": linear(1.25, 0.25)}}],
    }),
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
data["effects"]["minecraft:block_experience"] = data["effects"]["minecraft:mob_experience"]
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

def add(key, component, entries):
    path = ROOT / "data" / NS / "enchantment" / f"{key}.json"
    data = json.loads(path.read_text(encoding="utf-8"))
    data["effects"].setdefault(component, []).extend(entries)
    save(f"{NS}/enchantment/{key}.json", data)


def when(key, predicate, effects):
    """Every tick the wearer matches `predicate`."""
    add(key, "minecraft:tick", [{
        "effect": {"type": "minecraft:all_of", "effects": effects},
        "requirements": {"type": "minecraft:entity_properties", "entity": "this",
                         "predicate": predicate},
    }])


def when_hurt(key, effects):
    add(key, "minecraft:post_attack", [{
        "enchanted": "victim", "affected": "victim",
        "effect": {"type": "minecraft:all_of", "effects": effects},
    }])


# Leaving the ground upward
when("moon_leap", {"minecraft:flags": {"is_on_ground": False},
                   "minecraft:movement": {"vertical_speed": {"min": 4.0}},
                   "minecraft:periodic_tick": 3},
     [particles("end_rod"), sound("entity.rabbit.jump")])
# Sprinting
when("windrunner", {"minecraft:flags": {"is_sprinting": True}, "minecraft:periodic_tick": 2},
     [particles("cloud")])
# Head under water
when("tidecaller", {"minecraft:location": {"fluid": {"fluids": "#minecraft:water"}},
                    "minecraft:periodic_tick": 10},
     [particles("nautilus")])
# In the dark
when("owl_sight", {"minecraft:location": {"light": {"light": {"max": 4}}},
                   "minecraft:periodic_tick": 40},
     [particles("glow")])
when_hurt("titans_heart", [particles("heart"), sound("block.beacon.power_select")])
add("skyhook", "minecraft:post_attack", [{
    "enchanted": "attacker", "affected": "victim",
    "effect": {"type": "minecraft:all_of",
               "effects": [particles("gust"), sound("entity.wind_charge.wind_burst")]},
}])
add("skyfall", "minecraft:post_attack",
    [on_hit([particles("electric_spark")])["minecraft:post_attack"][0]])

# Limit Breaker cores: vanilla echo shards marked with custom data, so players install nothing
CORES = {
    "ascension": ("Ascension Core", "light_purple", "minecraft:nether_star", "minecraft:netherite_ingot"),
    "paradox": ("Paradox Core", "aqua", "minecraft:ender_eye", "minecraft:amethyst_block"),
    "boundless": ("Boundless Core", "gold", "minecraft:anvil", "minecraft:diamond_block"),
}
for core, (name, color, centre, corner) in CORES.items():
    save(f"{NS}/recipe/{core}_core.json", {
        "type": "minecraft:crafting_shaped",
        "category": "misc",
        "key": {"C": corner, "E": "minecraft:echo_shard", "M": centre},
        "pattern": ["CEC", "EME", "CEC"],
        "result": {"id": "minecraft:echo_shard", "components": {
            "minecraft:item_name": {"text": name, "color": color},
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
    name = json.loads((ROOT / "data" / NS / "enchantment" / f"{key}.json").read_text(encoding="utf-8"))["description"]["fallback"]
    advancement(key, name, f"Get {name}", "minecraft:enchanted_book", has_enchantment(full))
for core, (name, *_) in CORES.items():
    advancement(f"{core}_core", name, f"Craft the {name}", "minecraft:echo_shard",
                {"core": has({"minecraft:custom_data": f'{{{NS}:"{core}"}}'})}, frame="goal")

# Granted by the mod once every other achievement is earned.
advancement("beyond_mortal", "Beyond Mortal", "Earn every achievement", "minecraft:nether_star",
            {"all": {"trigger": "minecraft:impossible"}}, frame="challenge", any_of=False)

print(len(keys), "enchantments written")
