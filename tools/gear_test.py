"""The nine gear and movement enchantments."""
import re, sys
from ingame_test import *

def pos():
    return state()["player"]["position"]

def mob_at(tag="t"):
    text = ask(f"data get entity @e[tag={tag},limit=1] Pos")
    return [float(v) for v in re.findall(r"(-?\d+\.\d+)d", text)]

def throw(ench, level):
    give("trident", ench, level)
    ctl("look-at", 0.5, Y + 1, 10.5); wait(3)
    ctl("use-item", "--hold", 1.0)

def maelstrom():
    reset()
    mob("zombie", 0.5, 10.5)
    cmd(f"summon minecraft:pig 5.5 {Y} 10.5 {{Tags:[\"side\"]}}"); wait(10)
    before = mob_at("side")
    throw("maelstrom", 3); wait(30)
    after = mob_at("side")
    return bool(after) and after[0] < before[0] - 1, f"pig x {before[0]:.1f} -> {after[0]:.1f}"

def tidal_rush():
    reset()
    cmd(f"fill -2 {Y} -2 2 {Y + 2} 2 minecraft:water")
    give("trident", "tidal_rush", 3); wait(30)
    ok = true('data entity @s active_effects[{id:"minecraft:dolphins_grace"}]')
    cmd(f"fill -2 {Y} -2 2 {Y + 2} 2 minecraft:air replace minecraft:water")
    return ok, f"dolphin's grace in water={ok}"

def grapple():
    reset()
    cmd(f"fill -3 {Y} 14 3 {Y + 6} 14 minecraft:stone")
    give("fishing_rod", "grapple")
    start = pos()
    ctl("look-at", 0.5, Y + 3, 14.0); wait(3)
    ctl("use-item"); wait(40)
    ctl("use-item"); wait(25)
    end = pos()
    return end[2] - start[2] > 4, f"z {start[2]:.1f} -> {end[2]:.1f}"

def anglers_fortune():
    reset()
    cmd(f"fill -4 {Y - 3} 4 4 {Y - 1} 12 minecraft:water")
    give("fishing_rod", None, extra='minecraft:enchantments={"beyond_mortal:anglers_fortune":3,"minecraft:lure":3}')
    most, catches = 1, 0
    for _ in range(12):
        cmd("clear @s minecraft:cod"); cmd("clear @s minecraft:salmon")
        ctl("look-at", 0.5, Y - 1, 8.0); wait(3)
        ctl("use-item")
        before = state().get("heard", {}).get("minecraft:entity.fishing_bobber.splash", 0)
        for _ in range(120):
            wait(5)
            if state().get("heard", {}).get("minecraft:entity.fishing_bobber.splash", 0) > before:
                break
        ctl("use-item"); wait(25)
        got = sum(count(i) for i in ("cod", "salmon"))
        catches += got > 0
        most = max(most, got)
        if most >= 2:
            break
    cmd(f"fill -4 {Y - 3} 4 4 {Y - 1} 12 minecraft:smooth_stone")
    return most >= 2, f"best catch {most} fish, {catches} catches"

def shield(ench, level):
    reset()
    give("shield", ench, level, "weapon.offhand")
    wait(10)
    cmd(f'summon minecraft:zombie 0.5 {Y} 2.2 {{Tags:["t"],PersistenceRequired:1b}}')
    ctl("look", 0, 10)
    hp0 = hp()
    ctl("use-item", "--hold", 4)  # really raises the shield
    return (mob_at(), hp0, hp())

def bulwark():
    at, _, _ = shield("bulwark", 2)
    return bool(at) and at[2] > 3.0, f"attacker at z {at[2]:.1f} (started 2.2)"

def retaliation():
    _, before, after = shield("retaliation", 3)
    return after is None or after < before, f"zombie health {before} -> {after}"

def quake():
    reset()
    mob("iron_golem", 0.5, 3.0, health=500)
    cmd(f'summon minecraft:pig 3.0 {Y} 3.0 {{Tags:["side"]}}'); wait(10)
    give("mace", "quake", 3)
    golem = entities("iron_golem")[0]["id"]
    cmd(f"tp @s 0.5 {Y + 5} 1.0 0 70"); wait(9)
    ctl("look-at", "entity", golem); ctl("attack", golem)
    top = Y
    for _ in range(8):
        p = mob_at("side")
        top = max(top, p[1] if p else top)
    return top > Y + 0.4, f"pig rose to {top - Y:.1f} blocks"

def sky_step():
    reset()
    peaks = []
    for ench in (None, "sky_step"):
        cmd(f"tp @s 0.5 {Y} 0.5"); wait(10)
        give("leather_boots", ench, 1, "armor.feet") if ench else None
        wait(10)
        ctl("key", "space", "down"); wait(2); ctl("key", "space", "up"); wait(4)
        ctl("key", "space", "down"); wait(2); ctl("key", "space", "up")
        top = 0
        for _ in range(10):
            top = max(top, pos()[1] - Y); wait(1)
        peaks.append(round(top, 2)); wait(30)
    return peaks[1] > peaks[0] + 0.5, f"jump height plain {peaks[0]}, with a second press {peaks[1]}"

def magnetism():
    reset()
    give("leather_leggings", "magnetism", 3, "armor.legs")
    cmd(f'summon minecraft:item 0.5 {Y} 5.5 {{Item:{{id:"minecraft:diamond",count:1}},PickupDelay:0s}}')
    wait(30)
    got = count("diamond")
    return got == 1, f"diamonds pulled from 5 blocks: {got}"

TESTS = [maelstrom, tidal_rush, grapple, anglers_fortune, bulwark, retaliation, quake, sky_step, magnetism]
if __name__ == "__main__":
    cmd("difficulty normal"); cmd("time set midnight"); cmd("gamerule advance_time false")
    cmd("gamerule spawn_mobs false"); cmd("gamerule send_command_feedback true")
    for test in TESTS:
        if sys.argv[1:] and test.__name__ not in sys.argv[1:]:
            continue
        try:
            ok, note = test()
        except Exception as error:
            ok, note = None, f"{type(error).__name__}: {error}"
        print(f"{'PASS' if ok else 'ERROR' if ok is None else 'FAIL'}\t{test.__name__}\t{note}", flush=True)
