# Ashbound — development plan (Godot 4 + Rust)

Working title. Original dark-fantasy idle ARPG for Steam, Windows first.
The game runs as a thin strip above the Windows taskbar while the player works.
No names, art, lore, item text or assets from any other game are used.

## Stack decision

The source PDF proposes Godot 4 with C#. The operator asked for Godot + Rust.
So the stack is:

| Layer | Technology | Rule |
|---|---|---|
| Window and UI | Godot 4.7.2 (GDScript, no C#) | No game rules in Godot scripts |
| Game rules | `ashbound-core` — pure Rust library, zero Godot references | All formulas, data, combat, saves |
| Bridge | `ashbound-gdext` — Rust GDExtension (`godot` crate 0.5.6) | Thin: converts values, calls core |
| Data | JSON files in `data/` | Loaded by core, not by Godot |

Why: the rules library stays testable with `cargo test`, and the Godot shell
can be replaced without touching game logic.

## Repository layout

```
ashbound/
  Cargo.toml                 workspace: core, gdext
  crates/
    ashbound-core/           pure rules library (unit tests)
    ashbound-gdext/          GDExtension DLL for Godot
  data/                      JSON game data
  godot/                     Godot project (project.godot, scenes, scripts)
  docs/PLAN.md               this file
  docs/DESIGN.md             formulas, schemas, progression 1-60
  tools/sim.rs               command-line simulator (bin in core)
```

## Milestones (each stops for approval, as the PDF asks)

1. **Strip window prototype.** Borderless, transparent, always on top, docked
   above the taskbar, adjustable height, click-through hotkey, multi-monitor,
   DPI scaling. *Gate:* strip works on several monitors and display scaling.
2. **Design document.** Formulas, data schemas, progression 1-60. *Gate:* doc
   matches the code in milestone 3.
3. **Command-line simulator.** Three builds over 1,000 fights, deterministic
   seed, damage formula documented. *Gate:* builds perform differently and the
   same seed gives the same result.
4. **Items, affixes, crafting, loot filter.** 6 slots, 40 base items, 60
   affixes, 20 uniques, rarity tiers gated by item level, 6 crafting materials,
   auto-salvage filter. *Gate:* unit tests for tiers and crafting costs pass.
5. **Passive tree, skills, supports.** ~150 nodes, 6 keystones, 2 subclasses
   per class, 12 active skills, 18 supports, 3 supports per skill by tag.
   *Gate:* illegal support combinations are rejected by tests.
6. **Maps, bosses, saves, offline rewards.** 16 tiers, risk modifiers, 3
   pinnacle bosses, death recap, versioned save with backup and migration,
   offline rewards capped at 8 hours at reduced rate. *Gate:* save round-trip
   tests pass and no item duplication in tests.
7. **UI, tutorial, Steam integration, demo build.** Panel with inventory,
   passive tree, skills, maps; tutorial; Steam Cloud hook (optional). *Gate:*
   new player can finish the tutorial without help.

## Status of this build

The repository starts at **milestone 1–6 core + a playable UI shell**:

- [x] `ashbound-core`: data model, combat, items, crafting, tree, skills,
      maps, bosses, saves, offline rewards, simulator, tests.
- [x] `ashbound-gdext`: GDExtension class `AshboundBridge` that exposes the
      core to Godot.
- [x] Godot shell: strip window + panel with inventory, tree, skills, maps.
- [ ] Art, sound, Steam achievements/Cloud, export presets (milestone 7).
- [ ] Player trading server (post-release, not in this build).

## Non-goals for the first release

- No game server. No Steam Market. No paid random items.
- No collection of keystrokes, window titles or other desktop activity.
- No player trading until 2-3 months after release. Every item carries a
  unique ID and an origin flag (`local` or `server`); local items are never
  tradeable.

## Test commands

```
cargo test --workspace
cargo run -p ashbound-core --bin sim -- --fights 1000
godot --path godot
```
