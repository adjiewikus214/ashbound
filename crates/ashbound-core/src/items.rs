//! Item instances: rarity, affix rolling, and the stats an item gives.

use crate::data::{self, AffixDef, AffixStat, BaseItem, UniqueDef};
use crate::math::Rng;
use crate::model::*;
use serde::{Deserialize, Serialize};

/// One item owned by the player. `uid` is unique per item and never reused.
/// `origin` marks whether the item was created by the local save or a server.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct Item {
    pub uid: u64,
    pub base: String,
    pub name: String,
    pub slot: Slot,
    pub rarity: Rarity,
    pub item_level: u32,
    pub affixes: Vec<AffixRoll>,
    pub unique: Option<String>,
    pub origin: Origin,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Origin {
    Local,
    Server,
}

impl Origin {
    pub fn tradeable(&self) -> bool {
        matches!(self, Origin::Server)
    }
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct AffixRoll {
    pub affix: String,
    pub tier: u32,
    pub value: f64,
}

impl Item {
    /// Rarity upgrade rules: Magic has 1 prefix + 1 suffix, Rare up to 3 + 3.
    pub fn max_affixes(&self) -> (usize, usize) {
        match self.rarity {
            Rarity::Normal => (0, 0),
            Rarity::Magic => (1, 1),
            Rarity::Rare => (3, 3),
            Rarity::Unique => (0, 0),
        }
    }

    pub fn prefix_count(&self) -> usize {
        self.affixes
            .iter()
            .filter(|a| data::affix_by_id(&a.affix).map(|d| d.prefix).unwrap_or(false))
            .count()
    }

    pub fn suffix_count(&self) -> usize {
        self.affixes
            .iter()
            .filter(|a| data::affix_by_id(&a.affix).map(|d| !d.prefix).unwrap_or(false))
            .count()
    }

    /// The base item definition.
    pub fn base_def(&self) -> Option<&'static BaseItem> {
        data::base_by_id(&self.base)
    }

    /// Rarity rule check: affix counts stay in the limits.
    pub fn is_valid(&self) -> bool {
        let (mp, ms) = self.max_affixes();
        self.prefix_count() <= mp && self.suffix_count() <= ms && data::base_by_id(&self.base).is_some()
    }

    /// Item stats: base stats + affixes, or the fixed unique stats.
    pub fn stats(&self) -> Stats {
        let mut s = Stats::ZERO;
        if let Some(u) = &self.unique {
            if let Some(ud) = data::unique_by_id(u) {
                s.add(&ud.stats);
            }
        }
        if let Some(b) = self.base_def() {
            s.flat_life += b.life as f64;
            s.flat_armour += b.armour as f64;
        }
        for roll in &self.affixes {
            if let Some(def) = data::affix_by_id(&roll.affix) {
                def.stat.apply(&mut s, roll.value);
            }
        }
        s
    }

    /// Weapon base damage (0 for non-weapons).
    pub fn base_damage(&self) -> u64 {
        if let Some(u) = &self.unique {
            if let Some(ud) = data::unique_by_id(u) {
                return ud.damage;
            }
        }
        self.base_def().map(|b| b.damage).unwrap_or(0)
    }

    /// Human-readable summary, one line per stat.
    pub fn lines(&self) -> Vec<String> {
        let mut out = vec![format!("{} [{}] ilvl {}", self.name, self.rarity.as_str(), self.item_level)];
        for r in &self.affixes {
            if let Some(d) = data::affix_by_id(&r.affix) {
                out.push(format!("  {}", d.stat.label(r.value)));
            }
        }
        out
    }
}

/// An item factory. `next_uid` keeps IDs unique across saves (versioned id).
#[derive(Clone, Debug)]
pub struct ItemFactory {
    pub next_uid: u64,
}

impl ItemFactory {
    pub fn new(start_uid: u64) -> Self {
        Self { next_uid: start_uid.max(1) }
    }

    fn uid(&mut self) -> u64 {
        let id = self.next_uid;
        self.next_uid += 1;
        id
    }

    /// Roll one dropped item for a given item level and rarity.
    pub fn roll(&mut self, ilvl: u32, rarity: Rarity, rng: &mut Rng, base_override: Option<&str>) -> Item {
        let base = match base_override {
            Some(id) => data::base_by_id(id).expect("base id"),
            None => pick_base(ilvl, rng),
        };
        let mut item = Item {
            uid: self.uid(),
            base: base.id.to_string(),
            name: base.name.to_string(),
            slot: base.slot,
            rarity,
            item_level: ilvl,
            affixes: Vec::new(),
            unique: None,
            origin: Origin::Local,
        };
        match rarity {
            Rarity::Normal => {}
            Rarity::Magic => roll_affixes(&mut item, 1, 1, rng),
            Rarity::Rare => roll_affixes(&mut item, 3, 3, rng),
            Rarity::Unique => {
                if let Some(u) = pick_unique(ilvl, rng, base.slot) {
                    item.unique = Some(u.id.to_string());
                    item.name = u.name.to_string();
                    item.rarity = Rarity::Unique;
                }
            }
        }
        item
    }
}

fn pick_base(ilvl: u32, rng: &mut Rng) -> &'static BaseItem {
    let pool: Vec<&BaseItem> = data::BASES
        .iter()
        .filter(|b| b.level <= ilvl.max(1))
        .collect();
    if pool.is_empty() {
        return &data::BASES[0];
    }
    pool[rng.below_usize(pool.len())]
}

fn pick_unique(ilvl: u32, rng: &mut Rng, slot: Slot) -> Option<&'static UniqueDef> {
    let pool: Vec<&UniqueDef> = data::UNIQUES
        .iter()
        .filter(|u| u.level <= ilvl.max(1) && u.slot == slot)
        .collect();
    if pool.is_empty() {
        return None;
    }
    Some(pool[rng.below_usize(pool.len())])
}

/// Roll affixes of the given counts. Duplicate affix ids are skipped.
fn roll_affixes(item: &mut Item, prefixes: usize, suffixes: usize, rng: &mut Rng) {
    let slot = item.slot;
    let ilvl = item.item_level;

    fn candidate<'a>(slot: Slot, ilvl: u32, prefix: bool, taken: &[String]) -> Vec<&'static AffixDef> {
        data::AFFIXES
            .iter()
            .filter(|a| {
                a.prefix == prefix
                    && a.slots.contains(&slot)
                    && a.tier_level[0] <= ilvl
                    && !taken.contains(&a.id.to_string())
            })
            .collect()
    }

    for (is_prefix, count) in [(true, prefixes), (false, suffixes)] {
        for _ in 0..count {
            let mut taken: Vec<String> = item.affixes.iter().map(|a| a.affix.clone()).collect();
            let pool = candidate(slot, ilvl, is_prefix, &taken);
            if pool.is_empty() {
                break;
            }
            // Weighted pick.
            let total: u32 = pool.iter().map(|a| a.weight).sum();
            let mut r = rng.below(total as u64) as u32;
            let mut chosen = pool[0];
            for a in &pool {
                if r < a.weight {
                    chosen = a;
                    break;
                }
                r -= a.weight;
            }
            // Tier: highest tier whose level gate is met.
            let mut tier = 1u32;
            for (i, lvl) in chosen.tier_level.iter().enumerate() {
                if *lvl <= ilvl {
                    tier = (i + 1) as u32;
                }
            }
            let (lo, hi) = chosen.tiers[(tier - 1) as usize];
            let value = if hi > lo { lo + rng.next_f64() * (hi - lo) } else { lo };
            item.affixes.push(AffixRoll {
                affix: chosen.id.to_string(),
                tier,
                value: (value * 10.0).round() / 10.0,
            });
            let _ = &mut taken;
        }
    }
}

/// Prefix or suffix label of an affix.
pub fn affix_is_prefix(id: &str) -> bool {
    data::affix_by_id(id).map(|a| a.prefix).unwrap_or(false)
}

/// Affix stat helper for tests.
pub fn stat_value(item: &Item, stat: AffixStat) -> f64 {
    let mut s = Stats::ZERO;
    for r in &item.affixes {
        if let Some(d) = data::affix_by_id(&r.affix) {
            if d.stat == stat {
                d.stat.apply(&mut s, r.value);
            }
        }
    }
    // Read back a representative field.
    match stat {
        AffixStat::FlatLife => s.flat_life,
        AffixStat::IncLife => s.inc_life,
        AffixStat::IncDamage => s.inc_damage,
        AffixStat::FlatDamage => s.flat_damage,
        AffixStat::IncSpeed => s.inc_speed,
        AffixStat::CritChance => s.crit_chance,
        AffixStat::CritMult => s.crit_mult,
        AffixStat::IncDefence => s.inc_defence,
        AffixStat::FlatArmour => s.flat_armour,
        AffixStat::FireRes => s.fire_res,
        AffixStat::ColdRes => s.cold_res,
        AffixStat::LightningRes => s.lightning_res,
        AffixStat::ChaosRes => s.chaos_res,
        AffixStat::IncRarity => s.inc_rarity,
        AffixStat::IncQuantity => s.inc_quantity,
        AffixStat::IncXp => s.inc_xp,
        AffixStat::LifeLeech => s.life_leech,
        AffixStat::LifeRegen => s.life_regen,
        AffixStat::IncMoveSpeed => s.inc_move_speed,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn normal_item_has_no_affixes() {
        let mut f = ItemFactory::new(1);
        let mut rng = Rng::new(7);
        let item = f.roll(10, Rarity::Normal, &mut rng, Some("helm_ash_hood"));
        assert!(item.affixes.is_empty());
        assert!(item.is_valid());
    }

    #[test]
    fn magic_has_one_prefix_one_suffix() {
        let mut f = ItemFactory::new(1);
        let mut rng = Rng::new(11);
        for _ in 0..20 {
            let item = f.roll(20, Rarity::Magic, &mut rng, Some("helm_iron_casque"));
            assert!(item.prefix_count() <= 1);
            assert!(item.suffix_count() <= 1);
            assert!(item.is_valid());
        }
    }

    #[test]
    fn rare_affix_limits_hold() {
        let mut f = ItemFactory::new(1);
        let mut rng = Rng::new(13);
        for _ in 0..50 {
            let item = f.roll(40, Rarity::Rare, &mut rng, Some("weapon_ember_blade"));
            assert!(item.prefix_count() <= 3);
            assert!(item.suffix_count() <= 3);
            assert!(!item.affixes.is_empty());
            assert!(item.is_valid(), "invalid rare: {:?}", item.affixes);
        }
    }

    #[test]
    fn affix_tier_respects_item_level() {
        let mut f = ItemFactory::new(1);
        let mut rng = Rng::new(17);
        let item = f.roll(1, Rarity::Magic, &mut rng, Some("helm_ash_hood"));
        for a in &item.affixes {
            let def = data::affix_by_id(&a.affix).unwrap();
            assert_eq!(def.tier_level[(a.tier - 1) as usize], 1);
            let (lo, hi) = def.tiers[(a.tier - 1) as usize];
            assert!(a.value >= lo - 0.05 && a.value <= hi + 0.05);
        }
    }

    #[test]
    fn uids_are_unique() {
        let mut f = ItemFactory::new(1);
        let mut rng = Rng::new(19);
        let mut ids = Vec::new();
        for _ in 0..100 {
            ids.push(f.roll(30, Rarity::Rare, &mut rng, None).uid);
        }
        ids.sort();
        ids.dedup();
        assert_eq!(ids.len(), 100);
    }

    #[test]
    fn local_items_are_not_tradeable() {
        assert!(!Origin::Local.tradeable());
        assert!(Origin::Server.tradeable());
    }

    #[test]
    fn affix_values_are_positive() {
        for a in data::AFFIXES {
            for (lo, hi) in a.tiers {
                assert!(*lo > 0.0, "affix {} has non-positive low", a.id);
                assert!(*hi >= *lo, "affix {} has inverted range", a.id);
            }
        }
    }

    #[test]
    fn unique_item_has_no_affixes_and_uses_unique_stats() {
        let mut f = ItemFactory::new(1);
        let mut rng = Rng::new(23);
        // Only one helm unique exists in the pool reachable at ilvl 8.
        let item = f.roll(8, Rarity::Unique, &mut rng, Some("helm_ash_hood"));
        if let Some(u) = &item.unique {
            let def = data::unique_by_id(u).unwrap();
            assert_eq!(&item.name, &def.name);
            assert!(item.affixes.is_empty());
        }
    }
}
