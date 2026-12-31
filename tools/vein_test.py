"""Motherlode against every ore, with and without Silk Touch and Fortune, and the edge cases."""
import re
import sys

from ingame_test import Y, brk, cmd, count, ctl, reset, give, ask, true, wait, state

# ore: (item dropped, fewest per block, most plain, most with Fortune III)
ORES = {
    "coal_ore": ("coal", 1, 1, 4), "deepslate_coal_ore": ("coal", 1, 1, 4),
    "iron_ore": ("raw_iron", 1, 1, 4), "deepslate_iron_ore": ("raw_iron", 1, 1, 4),
    "copper_ore": ("raw_copper", 2, 5, 20), "deepslate_copper_ore": ("raw_copper", 2, 5, 20),
    "gold_ore": ("raw_gold", 1, 1, 4), "deepslate_gold_ore": ("raw_gold", 1, 1, 4),
    "redstone_ore": ("redstone", 4, 5, 8), "deepslate_redstone_ore": ("redstone", 4, 5, 8),
    "lapis_ore": ("lapis_lazuli", 4, 9, 36), "deepslate_lapis_ore": ("lapis_lazuli", 4, 9, 36),
    "diamond_ore": ("diamond", 1, 1, 4), "deepslate_diamond_ore": ("diamond", 1, 1, 4),
    "emerald_ore": ("emerald", 1, 1, 4), "deepslate_emerald_ore": ("emerald", 1, 1, 4),
    "nether_gold_ore": ("gold_nugget", 2, 6, 24), "nether_quartz_ore": ("quartz", 1, 1, 4),
    "ancient_debris": ("ancient_debris", 1, 1, 1),
}
SIZE = 12
BOX = f"-1 {Y} 3 1 {Y + 1} 4"


def pickaxe(*extra, tool="netherite_pickaxe", motherlode=True, damage=None):
    enchantments = (['"beyond_mortal:motherlode":1'] if motherlode else []) + [f'"{n}":{v}' for n, v in extra]
    parts = [f"minecraft:enchantments={{{','.join(enchantments)}}}"]
    if damage is not None:
        parts.append(f"minecraft:damage={damage}")
    give(tool, None, extra=",".join(parts))


def left(block, box=BOX):
    """How many of the block are still there (and removes them)."""
    found = re.search(r"filled (\d+)", ask(f"fill {box} minecraft:air replace minecraft:{block}"))
    return int(found.group(1)) if found else 0


def collect():
    cmd("tp @e[type=minecraft:item,distance=..30] @s")
    wait(30)


def experience():
    points = re.search(r"has (\d+) experience points", ask("experience query @s points"))
    levels = re.search(r"has (\d+) experience levels", ask("experience query @s levels"))
    return int(points.group(1) if points else 0), int(levels.group(1) if levels else 0)


def tool_damage():
    held = state().get("held") or {}
    return held.get("damage", 0)


def mine(ore, *extra, **tool):
    reset()
    cmd(f"fill {BOX} minecraft:{ore}")
    pickaxe(*extra, **tool)
    brk(0, Y + 1, 3)
    wait(10)


def ore_case(ore, mode):
    item, low, high, fortune_high = ORES[ore]
    extra = {"plain": (), "silk": (("minecraft:silk_touch", 1),), "fortune": (("minecraft:fortune", 3),)}[mode]
    mine(ore, *extra)
    damage = tool_damage()
    xp = experience()
    collect()
    remaining = left(ore)
    if mode == "silk":
        got, other = count(ore), (count(item) if item != ore else 0)
        ok = remaining == 0 and got == SIZE and other == 0 and xp == (0, 0)
        return ok, f"left {remaining}, ore blocks {got}, {item} {other}, xp {xp}"
    got = count(item)
    top = fortune_high if mode == "fortune" else high
    ok = remaining == 0 and SIZE * low <= got <= SIZE * top
    if mode == "fortune" and fortune_high > high:
        ok = ok and got > SIZE * low  # twelve blocks without one bonus would mean Fortune is ignored
    return ok, f"left {remaining}, {item} {got} (range {SIZE * low}-{SIZE * top}), tool wear {damage}, xp {xp}"


def stone_and_deepslate_are_one_vein():
    reset()
    cmd(f"fill {BOX} minecraft:iron_ore")
    cmd(f"fill -1 {Y} 3 1 {Y} 4 minecraft:deepslate_iron_ore")
    pickaxe()
    brk(0, Y + 1, 3)
    rest = left("iron_ore") + left("deepslate_iron_ore")
    return rest == 0, f"left {rest}"


def other_blocks_are_untouched():
    reset()
    cmd(f"fill -1 {Y} 3 1 {Y + 1} 3 minecraft:coal_ore")
    cmd(f"fill -1 {Y} 4 1 {Y + 1} 4 minecraft:iron_ore")
    cmd(f"fill -2 {Y} 3 -2 {Y + 1} 4 minecraft:stone")
    pickaxe()
    brk(0, Y + 1, 3)
    coal = left("coal_ore")
    iron = left("iron_ore")
    stone = left("stone", f"-2 {Y} 3 -2 {Y + 1} 4")
    return coal == 0 and iron == 6 and stone == 4, f"coal left {coal}, iron kept {iron}/6, stone kept {stone}/4"


def sneaking_mines_one():
    reset()
    cmd(f"fill {BOX} minecraft:coal_ore")
    pickaxe()
    ctl("key", "shift", "down")
    wait(5)
    brk(0, Y + 1, 3)
    ctl("key", "shift", "up")
    rest = left("coal_ore")
    return rest == 11, f"left {rest} of 12"


def without_motherlode_mines_one():
    mine("coal_ore", motherlode=False)
    rest = left("coal_ore")
    return rest == 11, f"left {rest} of 12"


def limit_is_64():
    reset()
    cmd(f"fill -2 {Y} 3 2 {Y + 4} 5 minecraft:coal_ore")  # 75 ores
    pickaxe()
    brk(0, Y + 1, 3)
    wait(20)
    rest = left("coal_ore", f"-2 {Y} 3 2 {Y + 4} 5")
    return rest == 75 - 64, f"mined {75 - rest} of 75"


def weak_pickaxe_keeps_the_vein():
    """A tool too weak for drops must not destroy the whole vein."""
    mine("diamond_ore", tool="stone_pickaxe")
    collect()
    rest, got = left("diamond_ore"), count("diamond")
    return rest == 11 and got == 0, f"left {rest} of 12, diamonds {got}"


def tool_wears_per_block():
    mine("coal_ore")
    damage = tool_damage()
    return damage == SIZE, f"wear {damage} for {SIZE} blocks"


def tool_about_to_break():
    mine("coal_ore", damage=2026)  # netherite pickaxe: 2031 uses, 5 left
    rest = left("coal_ore")
    held = state().get("held")
    return rest == 7 and not held, f"left {rest} of 12, pickaxe gone={not held}"


def with_void_pocket():
    mine("diamond_ore", ("beyond_mortal:void_pocket", 1))
    got, rest = count("diamond"), left("diamond_ore")
    return rest == 0 and got == SIZE, f"left {rest}, {got} diamonds already in the inventory"


def with_forge():
    mine("iron_ore", ("beyond_mortal:dragons_breath_forge", 1))
    collect()
    ingots, raw = count("iron_ingot"), count("raw_iron")
    rest = left("iron_ore")
    return rest == 0 and ingots == SIZE and raw == 0, f"left {rest}, ingots {ingots}, raw {raw}"


def with_forge_and_fortune():
    mine("gold_ore", ("beyond_mortal:dragons_breath_forge", 1), ("minecraft:fortune", 3))
    collect()
    ingots = count("gold_ingot")
    rest = left("gold_ore")
    return rest == 0 and SIZE < ingots <= SIZE * 4, f"left {rest}, ingots {ingots}"


def earthshaker_keeps_what_the_tool_cannot_harvest():
    reset()
    cmd(f"fill -1 {Y} 3 1 {Y + 2} 3 minecraft:stone")
    cmd(f"fill -1 {Y} 3 -1 {Y + 2} 3 minecraft:iron_ore")
    give("wooden_pickaxe", "earthshaker")
    brk(0, Y + 1, 3)
    wait(10)
    ore = left("iron_ore", f"-1 {Y} 3 -1 {Y + 2} 3")
    stone = left("stone", f"-1 {Y} 3 1 {Y + 2} 3")
    return ore == 3 and stone == 0, f"iron ore kept {ore}/3, stone left {stone}"


def creative_mode():
    reset("creative")
    cmd(f"fill {BOX} minecraft:coal_ore")
    pickaxe()
    brk(0, Y + 1, 3)
    rest = left("coal_ore")
    return rest == 0, f"left {rest}"


EDGES = [stone_and_deepslate_are_one_vein, other_blocks_are_untouched, sneaking_mines_one,
         without_motherlode_mines_one, limit_is_64, weak_pickaxe_keeps_the_vein, tool_wears_per_block,
         tool_about_to_break, earthshaker_keeps_what_the_tool_cannot_harvest, with_void_pocket, with_forge, with_forge_and_fortune, creative_mode]
CASES = [(f"{ore}:{mode}", lambda o=ore, m=mode: ore_case(o, m)) for ore in ORES for mode in ("plain", "silk", "fortune")]
CASES += [(f.__name__, f) for f in EDGES]

if __name__ == "__main__":
    cmd("difficulty normal")
    cmd("time set midnight")
    cmd("gamerule advance_time false")
    cmd("gamerule spawn_mobs false")
    cmd("gamerule send_command_feedback true")
    for name, test in CASES:
        if sys.argv[1:] and not any(a in name for a in sys.argv[1:]):
            continue
        try:
            ok, note = test()
        except Exception as error:
            ok, note = None, f"test error: {type(error).__name__}: {error}"
        print(f"{'PASS' if ok else 'ERROR' if ok is None else 'FAIL'}\t{name}\t{note}", flush=True)
