//! Loot filter and crafting wallet.

use crate::data::Material;
use crate::items::Item;
use crate::model::Rarity;
use serde::{Deserialize, Serialize};

/// Loot filter rules. The filter decides whether a dropped item is kept or
/// auto-salvaged. Rules are checked in order; the first match wins.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct LootFilter {
    /// Keep items at or above this rarity.
    pub min_rarity: Rarity,
    /// Salvage normal items whose item level is below this value.
    pub salvage_below_ilvl: u32,
    /// Keep items whose item level is at least this value, any rarity.
    pub keep_at_least_ilvl: u32,
    /// Keep these base ids even if the rarity rule would salvage them.
    pub keep_bases: Vec<String>,
}

impl Default for LootFilter {
    fn default() -> Self {
        Self {
            min_rarity: Rarity::Magic,
            salvage_below_ilvl: 5,
            keep_at_least_ilvl: 50,
            keep_bases: Vec::new(),
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum FilterAction {
    Keep,
    Salvage,
}

impl LootFilter {
    pub fn decide(&self, item: &Item) -> FilterAction {
        if item.rarity == Rarity::Unique {
            return FilterAction::Keep;
        }
        if self.keep_bases.iter().any(|b| b == &item.base) {
            return FilterAction::Keep;
        }
        if item.item_level >= self.keep_at_least_ilvl {
            return FilterAction::Keep;
        }
        if item.rarity >= self.min_rarity {
            return FilterAction::Keep;
        }
        if item.item_level < self.salvage_below_ilvl {
            return FilterAction::Salvage;
        }
        FilterAction::Salvage
    }

    /// Salvage value: number of Shards a salvaged item gives.
    pub fn salvage_value(item: &Item) -> u32 {
        match item.rarity {
            Rarity::Normal => 1,
            Rarity::Magic => 2,
            Rarity::Rare => 5,
            Rarity::Unique => 10,
        }
    }
}

/// Material wallet: how many of each crafting material the player holds.
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct Wallet {
    #[serde(default)]
    pub shard: u32,
    #[serde(default)]
    pub ember: u32,
    #[serde(default)]
    pub rune: u32,
    #[serde(default)]
    pub sigil: u32,
    #[serde(default)]
    pub essence: u32,
    /// Added in save version 2. Old saves default to 0.
    #[serde(default)]
    pub core: u32,
}

impl Wallet {
    pub fn count(&self, m: Material) -> u32 {
        match m {
            Material::Shard => self.shard,
            Material::Ember => self.ember,
            Material::Rune => self.rune,
            Material::Sigil => self.sigil,
            Material::Essence => self.essence,
            Material::Core => self.core,
        }
    }

    pub fn add(&mut self, m: Material, n: u32) {
        let slot = self.slot_mut(m);
        *slot = slot.saturating_add(n);
    }

    pub fn spend(&mut self, m: Material, n: u32) {
        let slot = self.slot_mut(m);
        *slot = slot.saturating_sub(n);
    }

    fn slot_mut(&mut self, m: Material) -> &mut u32 {
        match m {
            Material::Shard => &mut self.shard,
            Material::Ember => &mut self.ember,
            Material::Rune => &mut self.rune,
            Material::Sigil => &mut self.sigil,
            Material::Essence => &mut self.essence,
            Material::Core => &mut self.core,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::items::Origin;
    use crate::model::Slot;

    fn item(rarity: Rarity, ilvl: u32) -> Item {
        Item {
            uid: 1,
            base: "helm_ash_hood".into(),
            name: "Test".into(),
            slot: Slot::Helm,
            rarity,
            item_level: ilvl,
            affixes: vec![],
            unique: None,
            origin: Origin::Local,
        }
    }

    #[test]
    fn rare_items_are_kept() {
        let f = LootFilter::default();
        assert_eq!(f.decide(&item(Rarity::Rare, 3)), FilterAction::Keep);
    }

    #[test]
    fn low_level_normal_items_are_salvaged() {
        let f = LootFilter::default();
        assert_eq!(f.decide(&item(Rarity::Normal, 1)), FilterAction::Salvage);
    }

    #[test]
    fn high_item_level_is_always_kept() {
        let f = LootFilter::default();
        assert_eq!(f.decide(&item(Rarity::Normal, 60)), FilterAction::Keep);
    }

    #[test]
    fn wallet_round_trip() {
        let mut w = Wallet::default();
        w.add(Material::Shard, 3);
        w.add(Material::Ember, 2);
        assert_eq!(w.count(Material::Shard), 3);
        w.spend(Material::Shard, 2);
        assert_eq!(w.count(Material::Shard), 1);
        w.spend(Material::Shard, 99);
        assert_eq!(w.count(Material::Shard), 0);
    }

    #[test]
    fn filter_default_keeps_magic() {
        let f = LootFilter::default();
        assert_eq!(f.decide(&item(Rarity::Magic, 3)), FilterAction::Keep);
    }

    #[test]
    fn salvage_value_is_by_rarity() {
        assert_eq!(LootFilter::salvage_value(&item(Rarity::Rare, 10)), 5);
    }
}
