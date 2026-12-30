//! Static game data. All tables are plain Rust arrays so the core library has
//! no file I/O and no Godot dependency. JSON copies live in `data/` for the
//! editor and for tests that check them against these tables.

use crate::model::*;

/// A gear base item. `level` is the item level at which it starts to drop.
#[derive(Clone, Debug)]
pub struct BaseItem {
    pub id: &'static str,
    pub name: &'static str,
    pub slot: Slot,
    pub level: u32,
    pub damage: u64,      // weapon base damage per hit (0 for armour)
    pub armour: u64,      // flat armour on the base (0 for weapons)
    pub life: u64,        // flat life on the base
    pub damage_type: DamageType,
    pub class: Option<Class>,
}

/// An affix. `weight` is the relative chance to roll; `tiers` gives the value
/// range per affix tier. Tier 1 is the weakest; the item level gates the tier.
#[derive(Clone, Debug)]
pub struct AffixDef {
    pub id: &'static str,
    pub name: &'static str,
    pub prefix: bool,
    /// Slots this affix can roll on.
    pub slots: &'static [Slot],
    /// Value range per tier, from tier 1 (low) upwards.
    pub tiers: &'static [(f64, f64)],
    /// Item level needed for tier n (index = n - 1).
    pub tier_level: &'static [u32],
    pub weight: u32,
    /// Stat keys, one per tier value. Used by `apply_affix`.
    pub stat: AffixStat,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum AffixStat {
    FlatLife,
    IncLife,
    IncDamage,
    FlatDamage,
    IncSpeed,
    CritChance,
    CritMult,
    IncDefence,
    FlatArmour,
    FireRes,
    ColdRes,
    LightningRes,
    ChaosRes,
    IncRarity,
    IncQuantity,
    IncXp,
    LifeLeech,
    LifeRegen,
    IncMoveSpeed,
}

impl AffixStat {
    pub fn apply(&self, stats: &mut Stats, value: f64) {
        match self {
            AffixStat::FlatLife => stats.flat_life += value,
            AffixStat::IncLife => stats.inc_life += value,
            AffixStat::IncDamage => stats.inc_damage += value,
            AffixStat::FlatDamage => stats.flat_damage += value,
            AffixStat::IncSpeed => stats.inc_speed += value,
            AffixStat::CritChance => stats.crit_chance += value,
            AffixStat::CritMult => stats.crit_mult += value,
            AffixStat::IncDefence => stats.inc_defence += value,
            AffixStat::FlatArmour => stats.flat_armour += value,
            AffixStat::FireRes => stats.fire_res += value,
            AffixStat::ColdRes => stats.cold_res += value,
            AffixStat::LightningRes => stats.lightning_res += value,
            AffixStat::ChaosRes => stats.chaos_res += value,
            AffixStat::IncRarity => stats.inc_rarity += value,
            AffixStat::IncQuantity => stats.inc_quantity += value,
            AffixStat::IncXp => stats.inc_xp += value,
            AffixStat::LifeLeech => stats.life_leech += value,
            AffixStat::LifeRegen => stats.life_regen += value,
            AffixStat::IncMoveSpeed => stats.inc_move_speed += value,
        }
    }

    pub fn label(&self, value: f64) -> String {
        let v = value.round();
        match self {
            AffixStat::FlatLife => format!("+{} to maximum life", v),
            AffixStat::IncLife => format!("+{}% increased maximum life", v),
            AffixStat::IncDamage => format!("+{}% increased damage", v),
            AffixStat::FlatDamage => format!("+{} to base damage", v),
            AffixStat::IncSpeed => format!("+{}% increased attack speed", v),
            AffixStat::CritChance => format!("+{}% critical strike chance", v),
            AffixStat::CritMult => format!("+{}% critical strike multiplier", v),
            AffixStat::IncDefence => format!("+{}% increased defences", v),
            AffixStat::FlatArmour => format!("+{} to armour", v),
            AffixStat::FireRes => format!("+{}% fire resistance", v),
            AffixStat::ColdRes => format!("+{}% cold resistance", v),
            AffixStat::LightningRes => format!("+{}% lightning resistance", v),
            AffixStat::ChaosRes => format!("+{}% chaos resistance", v),
            AffixStat::IncRarity => format!("+{}% item rarity", v),
            AffixStat::IncQuantity => format!("+{}% item quantity", v),
            AffixStat::IncXp => format!("+{}% experience gained", v),
            AffixStat::LifeLeech => format!("+{}% life leech", v),
            AffixStat::LifeRegen => format!("+{} life per second", v),
            AffixStat::IncMoveSpeed => format!("+{}% movement speed", v),
        }
    }
}

pub const BASES: &[BaseItem] = include!("tables/bases.rs");
pub const AFFIXES: &[AffixDef] = include!("tables/affixes.rs");
pub const UNIQUES: &[UniqueDef] = include!("tables/uniques.rs");
/// Uniques that only drop from a named dungeon boss.
pub const BOSS_UNIQUES: &[UniqueDef] = include!("tables/boss_uniques.rs");
pub const NODES: &[PassiveNode] = include!("tables/nodes.rs");
pub const ACTIVE_SKILLS: &[SkillDef] = include!("tables/skills.rs");
pub const SUPPORTS: &[SupportDef] = include!("tables/supports.rs");
pub const MAP_TIER_ROWS: &[(u32, u64, u64)] = include!("tables/maps.rs");
pub const BOSSES: &[BossDef] = include!("tables/bosses.rs");
pub const DUNGEONS: &[DungeonDef] = include!("tables/dungeons.rs");
pub const SIDE_DUNGEONS: &[DungeonDef] = include!("tables/side_dungeons.rs");
pub const CRAFT_COSTS: &[CraftCost] = include!("tables/crafting.rs");

#[derive(Clone, Debug)]
pub struct UniqueDef {
    pub id: &'static str,
    pub name: &'static str,
    pub slot: Slot,
    pub level: u32,
    pub damage: u64,
    pub armour: u64,
    pub life: u64,
    pub damage_type: DamageType,
    pub class: Option<Class>,
    pub text: &'static str,
    pub stats: Stats,
    /// The boss that drops this unique. `None` for normal uniques.
    pub source: Option<&'static str>,
}

/// What opens a dungeon. Side dungeons use a clear or a map tier; main
/// regions chain from the region before them.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum UnlockReq {
    /// Open from the start.
    Start,
    /// Open after the named dungeon is cleared once.
    Clear(&'static str),
    /// Open when the highest map tier reached is at least this value.
    Tier(u32),
}

/// A main region or a side dungeon of the Shattered Atlas.
#[derive(Clone, Debug)]
pub struct DungeonDef {
    pub id: &'static str,
    pub name: &'static str,
    /// 1..16. Higher tiers have stronger monsters and better drops.
    pub tier: u32,
    /// True for side dungeons.
    pub side: bool,
    /// The element of the boss and of its drop.
    pub element: DamageType,
    /// File name of the art in `godot/art/dungeons/` (no extension).
    pub map_image: &'static str,
    /// Short lore text.
    pub lore: &'static str,
    pub boss_id: &'static str,
    /// Unique item the boss drops.
    pub drop_id: &'static str,
    /// Chance in percent that the boss drops its unique on a win.
    pub drop_chance: u32,
    pub unlock: UnlockReq,
    /// Experience for a clear.
    pub xp: u64,
    /// Shards for a clear.
    pub shards: u32,
}

#[derive(Clone, Debug, PartialEq)]
pub struct PassiveNode {
    pub id: &'static str,
    pub name: &'static str,
    pub node_kind: NodeKind,
    pub class_start: Option<Class>,
    pub neighbours: &'static [&'static str],
    pub stats: Stats,
    pub text: &'static str,
    /// Position on the drawn tree canvas, in pixels. (0, 0) is the centre.
    pub x: f32,
    pub y: f32,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum NodeKind {
    Normal,
    Keystone,
    Ascendancy,
}

#[derive(Clone, Debug)]
pub struct SkillDef {
    pub id: &'static str,
    pub name: &'static str,
    pub class: Class,
    /// Damage type of the skill.
    pub damage_type: DamageType,
    /// Base damage per hit at skill level 1.
    pub base_damage: u64,
    /// Cast interval in milliseconds at skill level 1.
    pub cast_ms: u32,
    /// Extra tags (besides the class tag). Support gems must match one tag.
    pub tags: &'static [&'static str],
    /// Damage multiplier in thousandths, e.g. 1200 = 1.2x base.
    pub mult: u64,
    /// Extra stat granted while the skill is equipped.
    pub stats: Stats,
    pub text: &'static str,
}

#[derive(Clone, Debug)]
pub struct SupportDef {
    pub id: &'static str,
    pub name: &'static str,
    /// Tags the support can attach to. Empty means any skill.
    pub tags: &'static [&'static str],
    /// Damage multiplier in thousandths.
    pub damage_mult: u64,
    /// Cast speed multiplier in thousandths.
    pub speed_mult: u64,
    /// Extra stat added to the hero.
    pub stats: Stats,
    pub text: &'static str,
    /// Extra crit chance in thousandths.
    pub crit_chance: f64,
    /// Extra crit multiplier in thousandths.
    pub crit_mult: f64,
    /// Extra effects, e.g. "mana_cost_up".
    pub flags: &'static [&'static str],
}

#[derive(Clone, Debug)]
pub struct BossDef {
    pub id: &'static str,
    pub name: &'static str,
    pub map_tier: u32,
    pub life: u64,
    pub damage: u64,
    pub armour: u64,
    pub resists: [f64; 5], // physical, fire, cold, lightning, chaos
    pub damage_type: DamageType,
    pub text: &'static str,
    /// Optional modifier applied to the boss arena.
    pub mods: &'static [&'static str],
}

#[derive(Clone, Copy, Debug)]
pub struct CraftCost {
    pub material: &'static str,
    pub amount: u32,
}

/// Named crafting materials (6 in total).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Material {
    Shard,   // upgrades Normal -> Magic
    Ember,   // upgrades Magic -> Rare
    Rune,    // rerolls a prefix
    Sigil,   // rerolls a suffix
    Essence, // upgrades a Rare to its highest tier affix value
    Core,    // upgrades an item's affix tiers by one
}

impl Material {
    pub const ALL: [Material; 6] = [
        Material::Shard,
        Material::Ember,
        Material::Rune,
        Material::Sigil,
        Material::Essence,
        Material::Core,
    ];

    pub fn id(&self) -> &'static str {
        match self {
            Material::Shard => "shard",
            Material::Ember => "ember",
            Material::Rune => "rune",
            Material::Sigil => "sigil",
            Material::Essence => "essence",
            Material::Core => "core",
        }
    }

    pub fn name(&self) -> &'static str {
        match self {
            Material::Shard => "Shard",
            Material::Ember => "Ember",
            Material::Rune => "Rune",
            Material::Sigil => "Sigil",
            Material::Essence => "Essence",
            Material::Core => "Core",
        }
    }
}

pub fn base_by_id(id: &str) -> Option<&'static BaseItem> {
    BASES.iter().find(|b| b.id == id)
}

pub fn affix_by_id(id: &str) -> Option<&'static AffixDef> {
    AFFIXES.iter().find(|a| a.id == id)
}

pub fn node_by_id(id: &str) -> Option<&'static PassiveNode> {
    NODES.iter().find(|n| n.id == id)
}

pub fn skill_by_id(id: &str) -> Option<&'static SkillDef> {
    ACTIVE_SKILLS.iter().find(|s| s.id == id)
}

pub fn support_by_id(id: &str) -> Option<&'static SupportDef> {
    SUPPORTS.iter().find(|s| s.id == id)
}

pub fn boss_by_id(id: &str) -> Option<&'static BossDef> {
    BOSSES.iter().find(|b| b.id == id)
}

pub fn unique_by_id(id: &str) -> Option<&'static UniqueDef> {
    UNIQUES
        .iter()
        .chain(BOSS_UNIQUES.iter())
        .find(|u| u.id == id)
}

pub fn map_tier(tier: u32) -> Option<(u32, u64, u64)> {
    MAP_TIER_ROWS.iter().find(|(t, _, _)| *t == tier).copied()
}

pub fn dungeon_by_id(id: &str) -> Option<&'static DungeonDef> {
    DUNGEONS.iter().chain(SIDE_DUNGEONS.iter()).find(|d| d.id == id)
}

/// Every dungeon: main regions first, then side dungeons.
pub fn all_dungeons() -> impl Iterator<Item = &'static DungeonDef> {
    DUNGEONS.iter().chain(SIDE_DUNGEONS.iter())
}
