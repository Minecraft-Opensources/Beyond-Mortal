# Development

## Requirements

- Rust 1.95 or newer
- Python 3 (only to regenerate data files)
- The Horizon mod tool: `cargo install --locked --git https://github.com/horizon-rust/horizon cargo-horizon-mod`

## Build

```
python tools/gen_data.py      # after changing enchantments, recipes or achievements
cargo horizon-mod check       # fetches the SDK and type-checks
cargo test
cargo horizon-mod build --wasm
```

The package is `target/horizon-mod/beyond_mortal.hmod`.

## Layout

| Path | Content |
|---|---|
| `tools/gen_data.py` | Writes `data/`. Edit this, not the JSON |
| `data/` | Enchantments, tags, recipes, achievements |
| `src/lib.rs` | Hooks and per-tick work |
| `src/mining.rs`, `search.rs` | Block-breaking enchantments |
| `src/combat.rs`, `bow.rs` | Damage and arrow enchantments |
| `src/anvil.rs` | Cores |
| `src/fx.rs` | Particles and sounds |
| `src/awards.rs`, `crown.rs` | Battle Axe, Beyond Mortal and Mortal's Crown |
| `src/config.rs`, `gui.rs`, `guide.rs`, `admin.rs` | Settings, the player guide and their menus |
| `src/soulbound.rs` | Saved Soulbound items |

`build --wasm` writes a `[wasm]` section into `horizon-mod.toml`. Do not commit it: a fresh checkout has no `mod.wasm`, so `check` would refuse the project. Run `git checkout horizon-mod.toml` after building.

## What is verified

`tools/vein_test.py` covers Motherlode against every ore with and without Silk Touch and Fortune.

On Horizon `nightly-2026-12-30-66610a2`: unit tests (`cargo test`), and `tools/ingame_test.py`, which plays one scenario for each enchantment, core, achievement rule and tree type in a running game. Details per feature are in the [release notes](release-notes.md).

**Not tested:** enchanting table, librarian, fishing and natural-structure sources; crafting the cores; combining books after Paradox; the Boundless cost cap; crossbows; unmodded and Fabric clients; several players at once; each menu setting; Soulbound across a restart.

The server logs `Couldn't load tag ... missing following references` while starting. The tags are correct once it is running.

## Known limits

- Soulbound items wait in `<world>/horizon-mod-data/beyond_mortal/soulbound/` until the player respawns.
- A log build of the same wood touching a natural tree, with none of the blocks listed in the enchantment docs, would be felled with it.
- Reaper's Sweep replants without using a seed.
- Blink Shot can carry players past walls. Consider this on PvP servers.

## Contributing

Issues and pull requests are welcome. Say which Horizon build you used and what you did in game.

## Releasing

GitHub Actions ([build.yml](../.github/workflows/build.yml)) tests and builds every pull request and every push to `main`.

Merging to `main` releases automatically when the version has no tag yet:

1. On a branch, set `version` in `horizon-mod.toml` and `Cargo.toml`, and build once so `Cargo.lock` follows.
2. Update `docs/release-notes.md`, including the tag in its image links.
3. Open a pull request and merge it.

The pipeline then tags `v<version>` and publishes the release with `beyond_mortal.hmod`, its SHA-256 and the screenshots. Versions starting with `0.` are marked as pre-releases. A merge that keeps the version only builds.
