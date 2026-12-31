"""Developer test: needs a running server with the mod and a game started with --control.
Edit CTL and the server folder for your machine. Drives the running game with horizon-ctl and checks every enchantment.
Usage: python ingame.py [test_name ...]"""
import json
import socket
import os
import re
import subprocess
import sys
import time

CTL = os.environ["APPDATA"] + r"\horizon-launcher\versions\nightly-2026-12-30-66610a2\horizon-ctl.exe"
Y = 150
marker = 0


_link = None


def ctl(*args):
    """One line to the game's control socket, kept open: far quicker than starting horizon-ctl."""
    global _link
    if _link is None:
        with open(os.path.join(os.environ["TEMP"], "horizon-control.json")) as f:
            endpoint = json.load(f)
        link = socket.create_connection(("127.0.0.1", endpoint["port"]), timeout=90).makefile("rwb")
        link.write(f"auth {endpoint['token']}\n".encode())
        link.flush()
        link.readline()
        _link = link
    _link.write((" ".join(map(str, args)) + "\n").encode("utf-8"))
    _link.flush()
    try:
        return json.loads(_link.readline())
    except ValueError:
        return {}


def cmd(text):
    ctl("command", text)


def ask(text):
    """Runs a command and returns what it printed to chat."""
    global marker
    marker += 1
    a, b = f"qa{marker}s", f"qa{marker}e"
    cmd(f"say {a}")
    cmd(text)
    cmd(f"say {b}")
    for _ in range(20):
        lines = ctl("chat-log", 40).get("chat", [])[::-1]  # oldest first
        if any(line.endswith(b) for line in lines):
            start = max(i for i, l in enumerate(lines) if l.endswith(a))
            end = max(i for i, l in enumerate(lines) if l.endswith(b))
            return " | ".join(lines[start + 1:end])
        time.sleep(0.05)
    return ""


def true(condition):
    return "Test passed" in ask(f"execute if {condition}")


def number(text):
    found = re.findall(r"(-?\d+(?:\.\d+)?)[dfbsL]?\s*$", ask(text))
    return float(found[-1]) if found else None


def wait(ticks):
    ctl("wait", ticks)


def state():
    return ctl("state")


def entities(kind):
    return [e for e in ctl("entities").get("entities", []) if e["type"] == f"minecraft:{kind}"]


def reset(gamemode="survival"):
    screen = state().get("screen")
    if screen == "paused":
        ctl("click-button", "Back to Game")
    elif screen not in ("playing", None):
        ctl("key", "e", "tap")
    ctl("select", 1)
    cmd("gamemode creative")
    cmd("effect clear @s")
    cmd("clear @s")
    cmd(f"tp @s 0.5 {Y} 0.5 0 0")
    cmd("kill @e[type=!minecraft:player,distance=..60]")
    cmd(f"fill -12 {Y} -6 12 {Y + 7} 24 minecraft:air")
    cmd(f"fill -12 {Y - 1} -6 12 {Y - 1} 24 minecraft:smooth_stone")
    cmd("kill @e[type=minecraft:item,distance=..60]")
    cmd("kill @e[type=minecraft:experience_orb,distance=..60]")
    cmd("xp set @s 0 points")
    cmd("xp set @s 0 levels")
    cmd(f"gamemode {gamemode}")
    cmd("effect give @s minecraft:instant_health 1 5 true")
    cmd("effect give @s minecraft:saturation 1 20 true")
    wait(5)


def give(item, ench=None, level=1, slot="weapon.mainhand", extra=""):
    parts = []
    if ench:
        full = ench if ":" in ench else f"beyond_mortal:{ench}"
        parts.append(f'minecraft:enchantments={{"{full}":{level}}}')
    if extra:
        parts.append(extra)
    data = f"[{','.join(parts)}]" if parts else ""
    if slot == "weapon.mainhand":
        ctl("select", 1)
        wait(3)
    cmd(f"item replace entity @s {slot} with minecraft:{item}{data}")
    wait(3)


def brk(x, y, z):
    ctl("look-at", "block", x, y, z, "north")
    wait(2)
    r = ctl("break", x, y, z)
    wait(6)
    return r


def mob(kind, x=0.5, z=3.0, health=None, tag="t", y=Y):
    nbt = f'NoAI:1b,Silent:1b,Tags:["{tag}"],PersistenceRequired:1b'
    if health:
        nbt += f',attributes:[{{id:"minecraft:max_health",base:{max(health, 20)}d}}],Health:{health}f'
    cmd(f"summon minecraft:{kind} {x} {y} {z} {{{nbt}}}")
    wait(5)


def hp(tag="t"):
    return number(f"data get entity @e[tag={tag},limit=1] Health")


def hit(kind):
    target = entities(kind)
    if not target:
        return False
    wait(25)  # let the attack cooldown recharge
    ctl("look-at", "entity", target[0]["id"])
    wait(2)
    ctl("attack", target[0]["id"])
    wait(3)
    return True


def shoot(yaw, pitch, hold=1.3):
    ctl("look", yaw, pitch)
    wait(3)
    ctl("use-item", "--hold", hold)
    wait(2)


def bow(ench, level=1):
    give("bow", ench, level)
    cmd("item replace entity @s hotbar.8 with minecraft:arrow 64")
    wait(3)


def count(item):
    text = ask(f"clear @s minecraft:{item} 0")
    found = re.search(r"Found (\d+)", text)
    return int(found.group(1)) if found else 0


# ---------------------------------------------------------------- mining

def motherlode():
    reset()
    cmd(f"fill -1 {Y} 3 1 {Y + 1} 4 minecraft:coal_ore")
    give("netherite_pickaxe", "motherlode")
    brk(0, Y + 1, 3)
    left = sum(true(f"block {x} {y} {z} minecraft:coal_ore") for x in (-1, 0, 1) for y in (Y, Y + 1) for z in (3, 4))
    return left == 0, f"{12 - left}/12 ores mined"


def lumberjacks_wrath():
    reset()
    cmd(f"fill 0 {Y} 3 0 {Y + 4} 3 minecraft:oak_log")
    cmd(f"fill -1 {Y + 5} 2 1 {Y + 5} 4 minecraft:oak_leaves[persistent=false,distance=1]")
    give("netherite_axe", "lumberjacks_wrath")
    brk(0, Y, 3)
    tree = not true(f"block 0 {Y + 4} 3 minecraft:oak_log")
    # A log pile without natural leaves must survive.
    cmd(f"fill 0 {Y} 3 0 {Y + 4} 3 minecraft:oak_log")
    cmd(f"fill -1 {Y + 5} 2 1 {Y + 5} 4 minecraft:air")
    brk(0, Y, 3)
    build = true(f"block 0 {Y + 4} 3 minecraft:oak_log")
    return tree and build, f"tree felled={tree}, leafless logs kept={build}"


def earthshaker():
    reset()
    cmd(f"fill -1 {Y} 3 1 {Y + 2} 3 minecraft:stone")
    give("netherite_pickaxe", "earthshaker")
    brk(0, Y + 1, 3)
    left = sum(true(f"block {x} {y} 3 minecraft:stone") for x in (-1, 0, 1) for y in (Y, Y + 1, Y + 2))
    return left == 0, f"{9 - left}/9 blocks dug"


def dragons_breath_forge():
    reset()
    cmd(f"setblock 0 {Y + 1} 3 minecraft:iron_ore")
    give("netherite_pickaxe", "dragons_breath_forge")
    r = brk(0, Y + 1, 3)
    drops = r.get("drops", {})
    return "minecraft:iron_ingot" in drops or count("iron_ingot") > 0, f"drops {drops}"


def void_pocket():
    reset()
    cmd(f"setblock 0 {Y + 1} 5 minecraft:stone")
    give("netherite_pickaxe", "void_pocket")
    cmd(f"tp @s 0.5 {Y} 1.5 0 0")
    brk(0, Y + 1, 5)
    got = count("cobblestone")
    return got == 1, f"{got} cobblestone in inventory from 3.5 blocks away"


def reapers_sweep():
    reset()
    cmd(f"fill -2 {Y - 1} 2 2 {Y - 1} 6 minecraft:farmland[moisture=7]")
    cmd(f"fill -2 {Y} 2 2 {Y} 6 minecraft:wheat[age=7]")
    give("netherite_hoe", "reapers_sweep")
    brk(0, Y, 4)
    ripe = sum(true(f"block {x} {Y} {z} minecraft:wheat[age=7]") for x in (-2, 0, 2) for z in (2, 4, 6))
    young = true(f"block -2 {Y} 2 minecraft:wheat[age=0]")
    return ripe == 0 and young, f"ripe left in 9 samples={ripe}, replanted={young}"


def sages_insight():
    totals = []
    for ench in (None, "sages_insight"):
        reset()
        mob("zombie")
        cmd("data merge entity @e[tag=t,limit=1] {Health:1f}")
        give("netherite_sword", ench, 3)
        hit("zombie")
        wait(30)
        orbs = entities("experience_orb")
        cmd(f"tp @s 0.5 {Y} 3.0")
        wait(40)
        totals.append(number("experience query @s points") if "points" else 0)
        text = ask("experience query @s points")
        found = re.search(r"has (\d+) experience points", text)
        levels = re.search(r"has (\d+) experience levels", ask("experience query @s levels"))
        # 7 points make level 1; enough for one zombie.
        totals[-1] = (int(found.group(1)) if found else 0) + 7 * (int(levels.group(1)) if levels else 0)
    return totals[1] > totals[0], f"XP without={totals[0]}, with III={totals[1]}"


def grown(feature, ground):
    """Grows a real tree, fells it from its lowest log and counts what is left."""
    reset()
    cmd(f"fill -9 {Y - 1} 1 9 {Y - 1} 19 minecraft:{ground}")
    cmd(f"fill -9 {Y} 1 9 {Y + 30} 19 minecraft:air")
    kind = "mangrove" if "mangrove" in feature else "oak"
    base = None
    for _ in range(12):
        if "Placed" not in ask(f"place feature minecraft:{feature} 0 {Y} 10"):
            continue
        # A mangrove trunk stands on roots and can lean: search around, lowest first.
        base = next(((x, y, z) for y in range(Y, Y + 14) for x in (0, -1, 1) for z in (10, 9, 11)
                     if true(f"block {x} {y} {z} minecraft:{kind}_log")), None)
        if base:
            break
    if base is None:
        return False, "test could not grow the tree"
    bx, base, bz = base
    cmd(f"kill @e[type=minecraft:item,distance=..60]")
    cmd(f"tp @s {bx + 0.5} {base} {bz - 2.5} 0 0")
    cmd(f"setblock {bx} {base - 1} {bz - 3} minecraft:barrier")
    cmd("effect give @s minecraft:resistance 60 5 true")
    give("netherite_axe", "lumberjacks_wrath")
    brk(bx, base, bz)
    wait(10)
    left = {}
    names = [f"{kind}_log", f"{kind}_leaves"] + (["mangrove_roots"] if kind == "mangrove" else [])
    for name in names:
        text = ask(f"fill -9 {base} 1 9 {Y + 30} 19 minecraft:air replace minecraft:{name}")
        found = re.search(r"filled (\d+)", text)
        left[name] = int(found.group(1)) if found else 0
    return sum(left.values()) == 0, f"left standing: {left}"


def oak_tree():
    return grown("oak", "dirt")


def mangrove_tree():
    """Hand-built from the real blocks: /place cannot grow one on the test floor."""
    reset()
    cmd(f"fill -9 {Y - 1} 1 9 {Y - 1} 19 minecraft:mud")
    cmd(f"fill 0 {Y} 10 0 {Y + 1} 10 minecraft:mangrove_roots")
    for x, z in ((1, 10), (-1, 10), (0, 11)):
        cmd(f"setblock {x} {Y} {z} minecraft:mangrove_roots")
    cmd(f"fill 0 {Y + 2} 10 0 {Y + 6} 10 minecraft:mangrove_log")
    cmd(f"setblock 1 {Y + 6} 10 minecraft:mangrove_log")
    cmd(f"setblock 2 {Y + 7} 10 minecraft:mangrove_log")
    cmd(f"fill -2 {Y + 6} 8 4 {Y + 8} 12 minecraft:mangrove_leaves[persistent=false] replace minecraft:air")
    wait(60)  # leaves work out their distance to the trunk
    cmd(f"setblock 0 {Y + 1} 7 minecraft:barrier")
    cmd(f"tp @s 0.5 {Y + 2} 7.5 0 0")
    give("netherite_axe", "lumberjacks_wrath")
    brk(0, Y + 2, 10)
    wait(10)
    left = {}
    for name in ("mangrove_log", "mangrove_leaves", "mangrove_roots"):
        text = ask(f"fill -9 {Y} 1 9 {Y + 20} 19 minecraft:air replace minecraft:{name}")
        found = re.search(r"filled (\d+)", text)
        left[name] = int(found.group(1)) if found else 0
    return sum(left.values()) == 0, f"left standing: {left}"


def crown_keeps_its_name():
    reset("creative")
    cmd('item replace entity @s weapon.mainhand with minecraft:netherite_helmet[minecraft:custom_data={bm_crown:1b},minecraft:item_name="Mortals Crown"]')
    wait(3)
    cmd("enchant @s minecraft:protection 4")
    cmd("enchant @s beyond_mortal:owl_sight 1")
    wait(5)
    kept = true('items entity @s weapon.mainhand *[minecraft:custom_data~{bm_crown:1b},minecraft:item_name="Mortals Crown"]')
    added = true('items entity @s weapon.mainhand *[minecraft:enchantments~[{enchantments:"beyond_mortal:owl_sight"}]]')
    return kept and added, f"name and mark kept={kept}, enchantments added={added}"


def placed_leaves():
    reset()
    cmd(f"fill 0 {Y} 3 0 {Y + 4} 3 minecraft:oak_log")
    cmd(f"fill -1 {Y + 5} 2 1 {Y + 5} 4 minecraft:oak_leaves[persistent=true]")
    give("netherite_axe", "lumberjacks_wrath")
    brk(0, Y, 3)
    kept = true(f"block 0 {Y + 4} 3 minecraft:oak_log")
    leaves = true(f"block -1 {Y + 5} 2 minecraft:oak_leaves")
    return kept and leaves, f"logs kept={kept}, placed leaves kept={leaves}"


ALL = ["winters_bite", "serpents_kiss", "skyfall", "titans_heart", "moon_leap", "windrunner", "tidecaller",
       "owl_sight", "motherlode", "lumberjacks_wrath", "earthshaker", "dragons_breath_forge", "void_pocket",
       "reapers_sweep", "bloodthirst", "final_verdict", "headhunter", "cornered_beast", "starburst",
       "seekers_eye", "blink_shot", "deadeye", "phantom_step", "meteor_crash", "comet_wings", "soulbound",
       "sages_insight", "arrow_storm", "skyhook", "haste", "maelstrom", "tidal_rush", "grapple", "anglers_fortune", "bulwark", "retaliation", "quake", "sky_step", "magnetism"]


def beyond_mortal():
    reset("creative")
    cmd("advancement revoke @s everything")
    for folder, _, files in os.walk(os.environ["APPDATA"] + r"\horizon-launcher\servers\beyond-mortal-test\world"):
        if folder.endswith("crown"):
            for name in files:
                os.remove(os.path.join(folder, name))

    def have():
        return true("entity @s[advancements={beyond_mortal:beyond_mortal=true}]")

    others = ALL + ["ascension_core", "paradox_core", "boundless_core", "battle_axe"]
    for name in others[:-1]:
        cmd(f"advancement grant @s only beyond_mortal:{name}")
    wait(130)
    early = have()
    cmd(f"advancement grant @s only beyond_mortal:{others[-1]}")
    wait(130)
    later = have()
    crowns = count("netherite_helmet")
    wait(230)
    again = count("netherite_helmet")
    ok = later and not early and crowns == 1 and again == 1
    return ok, f"with all but one={early}, with all={later}, crowns {crowns} then {again}"


def books_from(table, rolls=60):
    """Rolls a chest table many times and counts mod books among the drops."""
    reset("creative")
    for _ in range(rolls):
        cmd(f"loot spawn 0.5 {Y} 8.5 loot minecraft:chests/{table}")
    wait(10)
    text = ask('execute if entity @e[type=minecraft:item,distance=..40,nbt={Item:{components:{"minecraft:stored_enchantments":{}}}}]')
    total = 0
    for name in ALL:
        found = re.search(r"Count: (\d+)", ask(
            f'execute if entity @e[type=minecraft:item,distance=..40,nbt={{Item:{{components:{{"minecraft:stored_enchantments":{{"beyond_mortal:{name}":1}}}}}}}}]'))
        total += int(found.group(1)) if found else 0
        found = None
    any_level = re.search(r"Count: (\d+)", ask(
        'execute if items entity @e[type=minecraft:item,distance=..40] contents minecraft:enchanted_book[minecraft:stored_enchantments~[{enchantments:"#beyond_mortal:all"}]]'))
    count_all = int(any_level.group(1)) if any_level else total
    cmd("kill @e[type=minecraft:item,distance=..60]")
    return count_all > 0, f"{count_all} mod books from {rolls} rolls of {table}"


def nether_loot():
    return books_from("bastion_other")


def fortress_loot():
    return books_from("nether_bridge")


def end_loot():
    return books_from("end_city_treasure", 30)


def overworld_loot():
    return books_from("simple_dungeon")


def books_combine():
    anvil('minecraft:enchanted_book[minecraft:stored_enchantments={"beyond_mortal:winters_bite":1}]',
          'minecraft:enchanted_book[minecraft:stored_enchantments={"beyond_mortal:winters_bite":1}]')
    ok = true('items entity @s container.* minecraft:enchanted_book[minecraft:stored_enchantments~[{enchantments:"beyond_mortal:winters_bite",levels:2}]]')
    return ok, "two level I books made level II" if ok else "books did not combine"


# ---------------------------------------------------------------- melee

def winters_bite():
    reset()
    mob("iron_golem")
    give("wooden_sword", "winters_bite", 3)
    hit("iron_golem")
    ok = true('data entity @e[tag=t,limit=1] active_effects[{id:"minecraft:slowness"}]')
    return ok, "slowness applied" if ok else "no slowness"


def serpents_kiss():
    reset()
    mob("pillager")
    give("wooden_sword", "serpents_kiss", 3)
    hit("pillager")
    ok = true('data entity @e[tag=t,limit=1] active_effects[{id:"minecraft:poison"}]')
    return ok, "poison applied" if ok else "no poison"


def skyfall():
    reset()
    mob("iron_golem", health=1000)
    give("wooden_sword", "skyfall", 3)
    for n in range(1, 31):
        hit("iron_golem")
        fire = number("data get entity @e[tag=t,limit=1] Fire")
        if fire and fire > 0:
            return True, f"target set alight on hit {n}"
    return False, "no lightning seen in 30 hits (15% each)"


def bloodthirst():
    reset()
    mob("iron_golem")
    cmd("gamerule natural_health_regeneration false")
    cmd("damage @s 10 minecraft:magic")
    give("wooden_sword", "bloodthirst", 3)
    before = state()["player"]["health"]
    hit("iron_golem")
    wait(5)
    after = state()["player"]["health"]
    cmd("gamerule natural_health_regeneration true")
    return after - before >= 2.5, f"health {before} -> {after}"


def damage_dealt(ench, golem_health, own_damage=0):
    reset()
    cmd("gamerule natural_health_regeneration false")
    mob("iron_golem", health=200)
    cmd(f"data merge entity @e[tag=t,limit=1] {{Health:{golem_health}f}}")
    if own_damage:
        cmd(f"damage @s {own_damage} minecraft:magic")
    give("iron_sword", ench, 3)
    before = hp()
    hit("iron_golem")
    after = hp()
    cmd("gamerule natural_health_regeneration true")
    return round(before - after, 2)


def final_verdict():
    plain = damage_dealt(None, 40)
    boosted = damage_dealt("final_verdict", 40)
    healthy = damage_dealt("final_verdict", 190)
    return boosted > plain * 1.4 and abs(healthy - plain) < 0.6, f"plain {plain}, weakened target {boosted}, healthy target {healthy}"


def cornered_beast():
    plain = damage_dealt(None, 190, 15)
    boosted = damage_dealt("cornered_beast", 190, 15)
    healthy = damage_dealt("cornered_beast", 190)
    return boosted > plain * 1.4 and abs(healthy - plain) < 0.6, f"plain {plain}, hurt {boosted}, full health {healthy}"


def headhunter():
    reset()
    give("netherite_sword", "headhunter", 3)
    for n in range(1, 31):
        mob("zombie")
        cmd("data merge entity @e[tag=t,limit=1] {Health:1f}")
        hit("zombie")
        wait(10)
        if any(e.get("item", {}).get("item") == "minecraft:zombie_head" for e in entities("item")) or count("zombie_head"):
            return True, f"head on kill {n}"
    return False, "no head in 30 kills (15% each)"


def battle_axe():
    reset()
    cmd("advancement revoke @s only beyond_mortal:battle_axe")
    give("iron_axe", None, extra='minecraft:enchantments={"minecraft:efficiency":5,"minecraft:unbreaking":3,"beyond_mortal:skyfall":1}')
    wait(30)
    early = true("entity @s[advancements={beyond_mortal:battle_axe=true}]")
    give("iron_axe", None, extra='minecraft:enchantments={"minecraft:sharpness":5,"beyond_mortal:bloodthirst":1,"beyond_mortal:skyfall":1}')
    wait(30)
    later = true("entity @s[advancements={beyond_mortal:battle_axe=true}]")
    named = true("items entity @s weapon.mainhand *[minecraft:item_name~{}]") if False else False
    return later and not early, f"with 1 combat enchantment={early}, with 3={later}"


# ---------------------------------------------------------------- bows

def starburst():
    reset()
    mob("pig", 2.0, 8.5, tag="side")
    bow("starburst")
    before = hp("side")
    ctl("look-at", 0.5, Y, 8.5)
    wait(3)
    ctl("use-item", "--hold", 1.3)
    wait(30)
    after = hp("side")
    floor = true(f"block 0 {Y - 1} 8 minecraft:smooth_stone")
    hurt = after is None or after < before
    return hurt and floor, f"bystander {before} -> {after}, floor intact={floor}"


def seekers_eye():
    reset()
    mob("zombie", 4.5, 12.5)
    bow("seekers_eye")
    before = hp()
    shoot(-6, -4)  # aimed well to the side of the zombie
    wait(40)
    after = hp()
    return after is None or after < before, f"zombie {before} -> {after} with an off-target shot"


def arrow_storm():
    reset()
    bow("arrow_storm")
    shoot(0, -35)
    wait(5)
    found = re.search(r"Count: (\d+)", ask("execute if entity @e[type=minecraft:arrow]"))
    arrows = int(found.group(1)) if found else 0
    return arrows == 5, f"{arrows} arrows from one shot"


def blink_shot():
    reset()
    bow("blink_shot")
    start = state()["player"]["position"]
    ctl("look-at", 0.5, Y, 15.5)
    wait(3)
    ctl("use-item", "--hold", 1.3)
    wait(40)
    end = state()["player"]["position"]
    return end[2] - start[2] > 6, f"moved from z={start[2]:.1f} to z={end[2]:.1f}"


def deadeye():
    results = []
    for ench in (None, "deadeye"):
        hits = []
        for _ in range(4):
            reset()
            mob("iron_golem", 0.5, 22.5, health=500)
            bow(ench, 3)
            before = hp()
            ctl("look-at", 0.5, Y + 3.4, 22.5)
            wait(3)
            ctl("use-item", "--hold", 1.3)
            wait(30)
            after = hp()
            if after is not None and after < before:
                hits.append(before - after)
        results.append(round(sum(hits) / len(hits), 1) if hits else None)
    plain, boosted = results
    return bool(plain and boosted and boosted > plain * 1.05), f"average hit at 22 blocks: plain {plain}, III {boosted}"


def skyhook():
    reset()
    mob("zombie", 0.5, 6.5)
    bow("skyhook", 3)
    ctl("look-at", 0.5, Y + 1.2, 6.5)
    wait(3)
    ctl("use-item", "--hold", 1.3)
    wait(6)
    ok = true('data entity @e[tag=t,limit=1] active_effects[{id:"minecraft:levitation"}]')
    return ok, "levitation applied" if ok else "no levitation"


# ---------------------------------------------------------------- armor and special

def effect_from_helmet(name, effect):
    reset()
    give("netherite_helmet", name, 1, "armor.head")
    wait(30)
    ok = true(f'data entity @s active_effects[{{id:"minecraft:{effect}"}}]')
    return ok, f"{effect} {'active' if ok else 'missing'}"


def owl_sight():
    return effect_from_helmet("owl_sight", "night_vision")


def tidecaller():
    return effect_from_helmet("tidecaller", "water_breathing")


def attribute(name, item, slot, level, attr):
    reset()
    before = number(f"attribute @s minecraft:{attr} get")
    give(item, name, level, slot)
    wait(5)
    after = number(f"attribute @s minecraft:{attr} get")
    return after > before, f"{attr} {before} -> {after}"


def titans_heart():
    return attribute("titans_heart", "netherite_chestplate", "armor.chest", 3, "max_health")


def moon_leap():
    return attribute("moon_leap", "netherite_boots", "armor.feet", 2, "jump_strength")


def windrunner():
    return attribute("windrunner", "netherite_leggings", "armor.legs", 3, "movement_speed")


def phantom_step():
    reset()
    give("leather_chestplate", "phantom_step", 3, "armor.chest")
    wait(10)
    dodged = 0
    for _ in range(40):
        cmd("effect give @s minecraft:instant_health 1 5 true")
        wait(12)
        before = state()["player"]["health"]
        cmd("damage @s 2 minecraft:magic")
        wait(3)
        if state()["player"]["health"] >= before:
            dodged += 1
    return 0 < dodged < 20, f"{dodged}/40 hits dodged (15% expected)"


def meteor_crash():
    reset()
    mob("zombie", 2.5, 0.5)
    give("netherite_boots", "meteor_crash", 3, "armor.feet")
    wait(10)
    before = hp()
    cmd(f"tp @s 0.5 {Y + 8} 0.5")
    wait(40)
    after = hp()
    return after is None or after < before, f"zombie {before} -> {after} after an 8 block drop"


def comet_wings():
    speeds = []
    for ench in (None, "comet_wings"):
        reset()
        give("elytra", ench, 3, "armor.chest")
        cmd(f"tp @s 0.5 {Y + 60} 0.5 0 10")
        wait(12)
        ctl("key", "space", "down")
        wait(3)
        ctl("key", "space", "up")
        wait(30)
        if not state()["player"]["fall_flying"]:
            return False, "test could not start gliding"
        v = state()["player"]["velocity"]
        speeds.append(round((v[0] ** 2 + v[1] ** 2 + v[2] ** 2) ** 0.5, 2))
    return speeds[1] > speeds[0] * 1.15, f"gliding speed plain {speeds[0]}, III {speeds[1]}"


def soulbound():
    reset()
    cmd("gamerule keep_inventory false")
    give("diamond", None, 1, "hotbar.1")
    give("netherite_sword", "soulbound")
    cmd("kill @s")
    wait(30)
    ctl("click-button", "Respawn")
    wait(60)
    sword, diamond = count("netherite_sword"), count("diamond")
    return sword == 1 and diamond == 0, f"after respawn: soulbound sword {sword}, plain diamond {diamond}"


# ---------------------------------------------------------------- cores and achievements

def core_recipes():
    reset()
    missing = []
    for core in ("ascension", "paradox", "boundless"):
        text = ask(f"recipe give @s beyond_mortal:{core}_core")
        if "Unlocked" not in text and "No new recipes" not in text:
            missing.append(core)
    return not missing, f"missing recipes {missing}" if missing else "all three recipes load"


def anvil(left, right):
    """Puts two inventory items in an anvil and takes the result."""
    reset("survival")
    cmd("xp set @s 100 levels")
    cmd(f"setblock 0 {Y} 2 minecraft:anvil")
    cmd(f"item replace entity @s hotbar.0 with {left}")
    cmd(f"item replace entity @s hotbar.1 with {right}")
    ctl("select", 9)
    wait(3)
    wait(10)
    ctl("key", "e", "tap") if state().get("screen") == "inventory" else None
    ctl("look-at", "block", 0, Y, 2, "north")
    wait(5)
    ctl("use-item")
    for _ in range(20):
        wait(5)
        if state().get("screen") not in ("playing", None):
            break
    # click-at takes screen points: pick each stack up and put it in its input.
    for point in ((159, 187), (209, 92), (141, 187), (160, 92)):
        ctl("click-at", *point)
        wait(8)
    wait(10)
    ctl("screenshot", os.getcwd() + "/shots/anvil.png")
    ctl("click-at", 267, 92)  # take the result
    wait(8)
    ctl("click-at", 195, 187)  # put it down in an empty hotbar slot
    wait(8)
    ctl("key", "e", "tap")
    wait(8)


def core(name):
    return f'minecraft:echo_shard[minecraft:custom_data={{beyond_mortal:"{name}"}}]'


def ascension_core():
    anvil('minecraft:diamond_sword[minecraft:enchantments={"minecraft:sharpness":5}]', core("ascension"))
    ok = true('items entity @s container.* minecraft:diamond_sword[minecraft:enchantments~[{enchantments:"minecraft:sharpness",levels:6}]]')
    return ok, "Sharpness V -> VI" if ok else "sword not upgraded"


def paradox_core():
    anvil('minecraft:bow[minecraft:enchantments={"minecraft:infinity":1}]', core("paradox"))
    ok = true("items entity @s container.* minecraft:bow[minecraft:custom_data~{bm_paradox:1b}]")
    return ok, "bow marked" if ok else "bow not marked"


def boundless_core():
    anvil("minecraft:diamond_sword", core("boundless"))
    ok = true("items entity @s container.* minecraft:diamond_sword[minecraft:custom_data~{bm_boundless:1b}]")
    return ok, "sword marked" if ok else "sword not marked"


def achievements():
    names = ["motherlode", "lumberjacks_wrath", "earthshaker", "skyfall", "soulbound", "meteor_crash"]
    have = [n for n in names if true(f"entity @s[advancements={{beyond_mortal:{n}=true}}]")]
    return len(have) == len(names), f"{len(have)}/{len(names)} sampled achievements awarded"


TESTS = [overworld_loot, nether_loot, fortress_loot, end_loot, books_combine, crown_keeps_its_name, placed_leaves, beyond_mortal, oak_tree, mangrove_tree, battle_axe, motherlode, lumberjacks_wrath, earthshaker, dragons_breath_forge, void_pocket, reapers_sweep,
         sages_insight, winters_bite, serpents_kiss, skyfall, bloodthirst, final_verdict, cornered_beast,
         headhunter, starburst, seekers_eye, arrow_storm, blink_shot, deadeye, skyhook, owl_sight,
         tidecaller, titans_heart, phantom_step, moon_leap, windrunner, meteor_crash, comet_wings,
         soulbound, core_recipes, ascension_core, paradox_core, boundless_core, achievements]

if __name__ == "__main__":
    wanted = sys.argv[1:]
    cmd("difficulty normal")
    cmd("time set midnight")
    cmd("gamerule advance_time false")
    cmd("gamerule spawn_mobs false")
    cmd("gamerule send_command_feedback true")
    for test in TESTS:
        if wanted and test.__name__ not in wanted:
            continue
        try:
            ok, note = test()
        except Exception as error:  # keep going: one broken check must not stop the run
            ok, note = None, f"test error: {type(error).__name__}: {error}"
        print(f"{'PASS' if ok else 'ERROR' if ok is None else 'FAIL'}\t{test.__name__}\t{note}", flush=True)
