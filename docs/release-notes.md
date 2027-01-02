## 1.0.2: less server work each tick

No new features and no intended change in behaviour.

- What a player holds and wears is read once a tick. Before, the whole inventory was copied several times a tick to see the held item.
- Enchantment level lookups and settings reads build less text.
- Only homing arrows are processed every tick; other arrows are checked once a second.

**Not tested in game.** The unit tests and `cargo horizon-mod check` pass. The speed gain was not measured. The in-game results below are from 1.0.1.

## Fixed in 1.0.1

- **Motherlode and Earthshaker destroyed blocks the tool could not harvest**, dropping nothing (for example a whole diamond vein mined with a stone pickaxe). They now leave those blocks alone.

## Ten new enchantments (39 in all)

| Enchantment | On | What it does | Tested in game |
|---|---|---|---|
| Haste (I-III) | Mining tools | Haste while held | Haste III, gone after switching |
| Maelstrom (I-III) | Trident | A hit pulls mobs in | A pig 5 blocks away was pulled in |
| Tidal Rush (I-III) | Trident | Swim fast in water | Effect applied |
| Grapple | Fishing rod | Reel yourself to your hook | Moved about 8 blocks |
| Angler's Fortune (I-III) | Fishing rod | Second catch | Two fish from one catch |
| Bulwark (I-II) | Shield | Throws attackers back | Zombie thrown back |
| Retaliation (I-III) | Shield | Hurts blocked attackers | Zombie damaged |
| Quake (I-III) | Mace | Launches nearby mobs | Pig launched |
| Sky Step | Boots | Mid-air jump | Jump height 1.0 to 3.1 blocks |
| Magnetism (I-III) | Leggings | Pulls dropped items | Item pulled from 5 blocks |

Beyond Mortal now needs all 39, plus the cores and Battle Axe.

## Improved in 1.0.1

- **Bow enchantments work with a bow or crossbow in the off hand.**
- **Dragon's Breath Forge** turns every log and wood type to charcoal, and also dries sponges and pops chorus fruit.
- **Reaper's Sweep** harvests cocoa (and replants it), melons and pumpkins.
- **The guide shows your progress:** each enchantment is a plain book until you collect it, then an enchanted book with a tick, and there is a count.

Tested in game: all 19 ores plain, with Silk Touch and with Fortune III; Forge on metals and on jungle, dark oak and cherry wood; cocoa and melons; an off-hand bow; the guide's count; the 64-ore limit, sneaking, weak and breaking tools. Not tested: pumpkins, sponges, chorus fruit, off-hand crossbows.

Everything below describes the mod as a whole.

Built for Horizon `nightly-2026-12-30` (`66610a2`).

## Install

1. Put `beyond_mortal.hmod` in the server's `horizon-mods/` folder.
2. Add `mod.beyond_mortal:true` to `horizon-mods.txt`.
3. Restart the server.

## In-game guide

`/bm` shows every enchantment and Core on one screen, as enchanted books. Hover one to read what it does, what it goes on and how to get it; click a Core for its recipe. Operators get **Current settings**, the same layout with each value shown: left-click turns an enchantment on or off, right-click opens its settings with -10, -1, +1, +10 and Previous / Next.

## Getting the enchantments

Enchanting table, librarians, fishing, random loot, and structure chests in all three dimensions (12% Overworld, 20% Nether, 35% in End cities and other rare chests). Each dimension has its own common books; they are ten times rarer in the other two. Two books of the same level combine into the next.

Tested by rolling the chest tables: dungeon, bastion, fortress and End city chests all gave books, and two level I books made level II. Not tested: natural structures, the enchanting table, librarians and fishing.

## Mining and tools

| Enchantment | What it does | Tested in game |
|---|---|---|
| Motherlode | Mines a whole ore vein (up to 64) | 12-ore vein from one hit |
| Lumberjack's Wrath | Fells a natural tree with its leaves and mangrove roots; never player builds | Oak (grown), mangrove (hand-built), player-placed leaves kept |
| Earthshaker | Digs 3x3 | 9 of 9 blocks |
| Dragon's Breath Forge | Smelts drops | Iron ore gave an ingot |
| Void Pocket | Drops go to your inventory | Block mined from 3.5 blocks away |
| Reaper's Sweep | Harvests 5x5 and replants | Wheat field |
| Sage's Insight (I-III) | 1.25x / 1.5x / 1.75x XP | Zombie: 5 XP without, 9 with III |

## Sword and axe

| Enchantment | What it does | Tested in game |
|---|---|---|
| Bloodthirst (I-III) | Heals on hit | Health rose with natural healing off |
| Winter's Bite (I-III) | Slows | Slowness applied |
| Serpent's Kiss (I-III) | Poisons | Poison applied |
| Skyfall (I-III) | Calls lightning; swords and axes | Target set alight |
| Final Verdict (I-III) | More damage to weakened targets | 6.0 to 9.6 damage; unchanged on healthy target |
| Headhunter (I-III) | Mob heads | Zombie head dropped |
| Cornered Beast (I-III) | More damage when you are hurt | 6.0 to 9.6 damage; unchanged at full health |

## Bow and crossbow

| Enchantment | What it does | Tested in game (bow only) |
|---|---|---|
| Starburst | Explosive arrows, blocks stay | Bystander hurt, floor intact |
| Seeker's Eye | Homing arrows, hostile mobs | Off-target shot hit |
| Arrow Storm | 5 arrows | 5 arrows from one shot |
| Blink Shot | Teleport to the arrow | Moved about 12 blocks |
| Deadeye (I-III) | More damage at range | Higher average at 22 blocks (4 shots each) |
| Skyhook (I-III) | Levitates the target | Levitation applied |

## Armor and special

| Enchantment | What it does | Tested in game |
|---|---|---|
| Owl Sight | Night vision, glowing eyes in the dark | Effect applied; eyes seen |
| Tidecaller | Water breathing | Effect applied |
| Titan's Heart (I-III) | +2 hearts per level | Max health 20 to 32 |
| Phantom Step (I-III) | Dodge chance | 7 of 40 hits dodged |
| Moon Leap (I-II) | Higher jumps | Jump strength raised |
| Windrunner (I-III) | Faster | Speed raised |
| Meteor Crash (I-III) | Shockwave on a hard landing | Zombie damaged |
| Comet Wings (I-III) | Faster gliding | Faster than without |
| Soulbound | Kept on death | Sword kept, plain item dropped |

## Limit Breaker cores

| Core | What it does | Tested in game |
|---|---|---|
| Ascension | Raises maxed enchantments, up to X | Sharpness V to VI |
| Paradox | Lets an item take conflicting enchantments | Item marked (combining books not tested) |
| Boundless | Anvil cost capped at 39 | Item marked (the cap itself not tested) |

Recipes (centre / 4 corners / 4 sides), each with its own materials:

- **Ascension:** Nether Star / Netherite Ingot / Blaze Rod
- **Paradox:** Eye of Ender / Block of Amethyst / Echo Shard
- **Boundless:** Anvil / Block of Diamond / Block of Emerald

The three recipes load. Crafting them at a crafting table was not tested.

## Achievements and Mortal's Crown

One achievement per enchantment and core, plus **Battle Axe** (an axe with 3 combat enchantments) and **Beyond Mortal** for earning all the others.

Beyond Mortal awards **Mortal's Crown** once, announces it to the server, and gives the wearer a gold ring and a red particle cape that reacts to movement. Tested: awarded only with all 33 others, one crown, enchanting it keeps its name and effects. With one wearer, server tick time did not change (about 2.3 ms).

## Settings

Operators use the **Server settings** button in `/bm` to turn any enchantment or core on or off and change limits, chances, damage and costs.

## Not tested

- Getting enchantments from the enchanting table, librarians, fishing or natural structures
- Crossbows, and joining with an unmodded or Fabric client
- Several players at once
- Each setting in the menu
- Soulbound items across a server restart

Horizon may log `Couldn't load tag ... missing following references` while starting; the tags are correct once it is running.

## Screenshots

**Motherlode, before and after**

![Coal vein](https://raw.githubusercontent.com/Minecraft-Opensource/Beyond-Mortal/v1.0.2/docs/images/vein_before.png)
![Vein mined](https://raw.githubusercontent.com/Minecraft-Opensource/Beyond-Mortal/v1.0.2/docs/images/vein_after.png)

**Item details**

![Enchantment names](https://raw.githubusercontent.com/Minecraft-Opensource/Beyond-Mortal/v1.0.2/docs/images/tooltip.png)
![Core description](https://raw.githubusercontent.com/Minecraft-Opensource/Beyond-Mortal/v1.0.2/docs/images/core.png)

**In-game guide**

![Guide menu](https://raw.githubusercontent.com/Minecraft-Opensource/Beyond-Mortal/v1.0.2/docs/images/guide.png)
![Enchantment details](https://raw.githubusercontent.com/Minecraft-Opensource/Beyond-Mortal/v1.0.2/docs/images/guide_list.png)
![Core recipe](https://raw.githubusercontent.com/Minecraft-Opensource/Beyond-Mortal/v1.0.2/docs/images/guide_recipe.png)
![Operator settings](https://raw.githubusercontent.com/Minecraft-Opensource/Beyond-Mortal/v1.0.2/docs/images/settings.png)

**Mortal's Crown, standing and running**

![Crown and cape](https://raw.githubusercontent.com/Minecraft-Opensource/Beyond-Mortal/v1.0.2/docs/images/cape_still.png)
![Cape while running](https://raw.githubusercontent.com/Minecraft-Opensource/Beyond-Mortal/v1.0.2/docs/images/cape_run.png)
