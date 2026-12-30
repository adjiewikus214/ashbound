//! Ashbound core: pure game rules. No Godot, no I/O, no time.
//!
//! Modules:
//! - `model`      shared value types (rarity, slots, stats, classes)
//! - `math`       deterministic RNG and the damage formula
//! - `data`       static tables (bases, affixes, uniques, tree, skills, maps)
//! - `items`      item instances, affix rolling, item stats
//! - `crafting`   six crafting materials
//! - `lootfilter` keep or salvage rules
//! - `tree`       passive tree allocation
//! - `skills`     skill + support links
//! - `combat`     deterministic fight simulation
//! - `saves`      versioned local save with backup and migration
//! - `dungeons`   dungeon unlock rules, boss fight and boss drops
//! - `offline`    offline rewards with cap and reduced rate
//! - `sim_builds` the three reference builds used by the simulator and tests

pub mod combat;
pub mod crafting;
pub mod data;
pub mod dungeons;
pub mod items;
pub mod lootfilter;
pub mod math;
pub mod model;
pub mod offline;
pub mod saves;
pub mod sim_builds;
pub mod skills;
pub mod tree;
