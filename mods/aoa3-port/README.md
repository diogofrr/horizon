# AoA3 Horizon Port

A Rust port of the Advent of Ascension mod for Horizon (Minecraft 26.3 in Rust).

**Status:** v0.1.0 — core gameplay systems implemented and tested (55 tests passing).  
**License:** Private use only. The original AoA mod is All Rights Reserved by Tslat.

## What's implemented

| System | File | Tests |
|---|---|---|
| Skills (10 types, XP, levels, prestige) | `src/rules.rs` | 16 |
| Resources (Energy, Rage, Spirit) | `src/rules.rs` | included above |
| Guns (semi-auto, full-auto, shotgun) | `src/weapons.rs` | 9 |
| Staves (runes, stored casts) | `src/weapons.rs` | included above |
| Armor sets (full set detection, 5 bonus types) | `src/armor.rs` | 8 |
| Melee (swords, greatblades, mauls) | `src/melee.rs` | 11 |
| Blasters (energy consumption) | `src/melee.rs` | included above |
| Bows, crossbows, thrown, cannons | `src/ranged.rs` | 11 |
| Content carry-over (11,725 data/asset files) | `assets/`, `data/` | — |
| Hooks layer (attachments, tick, damage, equip) | `src/lib.rs` | — |

## Setup

```sh
# On your machine with Horizon installed:
./setup.sh /path/to/aoa3.jar

# Or manually:
cargo horizon-mod use-jar /path/to/aoa3.jar --take assets/aoa3
cargo horizon-mod build
cargo horizon-mod check
```

## Architecture

```
src/
  rules.rs    — Pure gameplay rules (skills, resources). No game types.
  weapons.rs  — Gun and staff rules (fire modes, ammo, runes).
  armor.rs    — Set bonus detection and effects.
  melee.rs    — Sword/greatblade/maul rules + blaster energy.
  ranged.rs   — Bow charge, crossbow load/fire, thrown, cannons.
  lib.rs      — Hooks layer connecting rules to Horizon mod API.
assets/aoa3/  — Blockstates, models, particles, lang files (from AoA source).
data/aoa3/    — Recipes, loot tables, tags, worldgen, dimensions, advancements.
```

The design keeps rules as pure functions testable without the game, with hooks as a
thin translation layer. This makes the port easy to validate and maintain.

## Remaining work

- **S6:** Ability unlock system (data-driven)
- **R4:** HUD overlay for resource bars
- **W4:** Recoil camera shake (client-side)
- **W5/W9/A2:** Individual weapon/armor stats (~180 items)
- **GeckoLib rendering:** Entity model animations (v2)
- **Boss mechanics:** Phase transitions (v2)
- **Dimension portals:** Custom portal transport (v2)
