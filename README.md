# Beyond Mortal

29 new enchantments, 3 Limit Breaker cores and 35 achievements for [Horizon](https://github.com/horizon-rust/horizon) servers (the Rust rewrite of Minecraft Java Edition 26.4.1).

It runs entirely on the server as a sandboxed WebAssembly mod. Players install nothing.

> **Version 1.0.0.** Every enchantment has been tried in game on a test server. See [what is and is not verified](docs/development.md#what-is-verified).

## Screenshots

| Motherlode: before | After one hit: 12 ores |
|---|---|
| ![A block of 12 coal ores](docs/images/vein_before.png) | ![All ores mined at once](docs/images/vein_after.png) |

The in-game guide (`/bm`):

| Guide | Enchantment details | Core recipe |
|---|---|---|
| ![Guide menu](docs/images/guide.png) | ![Bloodthirst details](docs/images/guide_list.png) | ![Ascension Core recipe](docs/images/guide_recipe.png) |

## Highlights

- **Mining:** break whole ore veins, fell natural trees, dig 3x3, smelt drops
- **Combat:** lifesteal, poison, lightning, mob heads
- **Bows:** explosive, homing and teleporting arrows
- **Armor:** extra hearts, dodge, ground-pound on landing
- **Limit Breakers:** push enchantments to X, combine conflicting ones, remove "Too Expensive!"
- **Final reward:** Mortal's Crown, with a ring and a red particle cape
- **Feedback:** every enchantment shows built-in particles when it triggers

Full list with numbers: [docs/enchantments.md](docs/enchantments.md).

## Install on a server

1. Build the package (see [docs/development.md](docs/development.md)).
2. Copy `target/horizon-mod/beyond_mortal.hmod` into the server's `horizon-mods/` folder.
3. Add the line `mod.beyond_mortal:true` to `horizon-mods.txt` in the server folder.
4. Restart the server.

Built against Horizon build `66610a2` (`nightly-2026-12-30`). Horizon changes quickly, so other builds may need an update.

## Get the enchantments

They appear in the enchanting table, librarian trades, fishing and random loot like vanilla ones. Structure chests in the Overworld, Nether and End also have their own chance of a Beyond Mortal book (12%, 20% in the Nether, 35% in rare chests such as End cities). Each dimension has its own common books; see [where each is common](docs/enchantments.md#where-books-are-common). Operators can also use:

```
/enchant @s beyond_mortal:motherlode
```

## In-game guide

Any player can run `/beyondmortal` (or `/bm`) to read what each enchantment does, what it goes on, how to get it, the core recipes, the achievements and the crown. No client mod is needed.

## Settings

Operators (permission level 2+) get a **Server settings** button in the guide. Left-click an enchantment to turn it on or off, right-click it for its settings, and use the -1 and +1 buttons to change numbers (right-click steps by 10). Changes save at once.

- Turn any enchantment or core on or off
- Cap the highest working level of an enchantment
- Change limits, chances, damage, cooldowns and core costs, including how high the Ascension Core can reach (up to 20)
- Turn effects off, and choose whether homing arrows and shockwaves spare everything but hostile mobs

Changes apply at once and are saved to `config/beyond_mortal/settings.txt`.

A switched-off enchantment has no effect, but can still appear in the enchanting table, loot and trades. Winter's Bite, Serpent's Kiss, Skyfall, Skyhook, Titan's Heart, Moon Leap, Windrunner, Sage's Insight, Arrow Storm, Owl Sight and Tidecaller have only the on/off switch and, if they have several levels, the level cap.

## Docs

- [Enchantments, cores and achievements](docs/enchantments.md)
- [Building, testing and project layout](docs/development.md)

## License

[MIT](LICENSE). The built package links Horizon's mod API, which is under Horizon's own license. Not affiliated with Mojang, Microsoft or the Horizon project.
