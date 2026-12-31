"""The 1.0.1 improvements."""
import os
from ingame_test import *

def forge_all_logs():
    notes = []
    for log in ("jungle_log", "stripped_dark_oak_wood", "cherry_log"):
        reset()
        cmd(f"setblock 0 {Y + 1} 3 minecraft:{log}")
        give("netherite_pickaxe", "dragons_breath_forge")
        r = brk(0, Y + 1, 3)
        notes.append("minecraft:charcoal" in r.get("drops", {}) or count("charcoal") > 0)
    return all(notes), f"charcoal from jungle, stripped dark oak, cherry: {notes}"

def reaper_cocoa():
    reset()
    cmd(f"fill -1 {Y + 1} 4 1 {Y + 1} 4 minecraft:jungle_log")
    cmd(f"fill -1 {Y + 1} 3 1 {Y + 1} 3 minecraft:cocoa[age=2,facing=south]")
    give("netherite_hoe", "reapers_sweep")
    brk(0, Y + 1, 3)
    wait(10)
    young = sum(true(f"block {x} {Y + 1} 3 minecraft:cocoa[age=0,facing=south]") for x in (-1, 0, 1))
    return young == 3, f"{young}/3 harvested and replanted"

def reaper_melons():
    reset()
    cmd(f"fill -1 {Y} 3 1 {Y} 4 minecraft:melon")
    give("netherite_hoe", "reapers_sweep")
    brk(0, Y, 3)
    wait(10)
    left = sum(true(f"block {x} {Y} {z} minecraft:melon") for x in (-1, 0, 1) for z in (3, 4))
    return left == 0, f"{6 - left}/6 melons harvested"

def offhand_bow():
    reset()
    give("bow", "blink_shot", 1, "weapon.offhand")
    cmd("item replace entity @s hotbar.8 with minecraft:arrow 64")
    start = state()["player"]["position"]
    ctl("look-at", 0.5, Y, 15.5)
    wait(3)
    ctl("use-item", "--hold", 1.3)
    wait(40)
    end = state()["player"]["position"]
    return end[2] - start[2] > 6, f"off-hand Blink Shot moved z {start[2]:.1f} -> {end[2]:.1f}"

def haste_while_held():
    reset()
    give("netherite_pickaxe", "haste", 3)
    wait(30)
    active = true('data entity @s active_effects[{id:"minecraft:haste",amplifier:2b}]')
    ctl("select", 2)
    wait(60)
    gone = not true('data entity @s active_effects[{id:"minecraft:haste"}]')
    ctl("select", 1)
    return active and gone, f"Haste III while held={active}, gone after switching={gone}"

def guide_screen():
    reset("creative")
    cmd("advancement revoke @s everything")
    cmd("advancement grant @s only beyond_mortal:skyfall")
    cmd("advancement grant @s only beyond_mortal:motherlode")
    cmd("gamerule send_command_feedback false")
    ctl("key", "f3", "down"); ctl("key", "d", "tap"); ctl("key", "f3", "up"); wait(10)
    cmd("bm"); wait(30)
    ctl("click-at", 213, 125); wait(30)
    ctl("screenshot", os.getcwd() + "/shots/guide_progress.png")
    ctl("key", "e", "tap")
    cmd("gamerule send_command_feedback true")
    return True, "screenshot taken"

cmd("difficulty normal"); cmd("time set midnight"); cmd("gamerule send_command_feedback true")
for test in (haste_while_held, forge_all_logs, reaper_cocoa, reaper_melons, offhand_bow, guide_screen):
    try:
        ok, note = test()
    except Exception as error:
        ok, note = None, f"{type(error).__name__}: {error}"
    print(f"{'PASS' if ok else 'ERROR' if ok is None else 'FAIL'}\t{test.__name__}\t{note}", flush=True)
