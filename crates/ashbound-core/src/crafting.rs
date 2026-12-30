//! Six crafting materials. Each material is spent from a wallet.

use crate::data::{self, Material};
use crate::items::{Item, ItemFactory};
use crate::lootfilter::Wallet;
use crate::math::Rng;
use crate::model::*;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum CraftError {
    NotFound,
    InsufficientMaterial,
    WrongRarity,
    NoAffixSlot,
    Unique,
}

/// Apply one crafting material to an item. Returns the cost, or an error.
/// The wallet is charged only when the craft succeeds.
pub fn craft(
    item: &mut Item,
    material: Material,
    wallet: &mut Wallet,
    rng: &mut Rng,
    factory: &mut ItemFactory,
) -> Result<(), CraftError> {
    let cost = data::CRAFT_COSTS
        .iter()
        .find(|c| c.material == material.id())
        .map(|c| c.amount)
        .unwrap_or(1);
    if wallet.count(material) < cost {
        return Err(CraftError::InsufficientMaterial);
    }
    if item.rarity == Rarity::Unique {
        return Err(CraftError::Unique);
    }
    match material {
        Material::Shard => {
            // Normal -> Magic, roll 1 prefix and 1 suffix.
            if item.rarity != Rarity::Normal {
                return Err(CraftError::WrongRarity);
            }
            item.rarity = Rarity::Magic;
            reroll_affixes(item, 1, 1, rng, factory);
        }
        Material::Ember => {
            // Magic -> Rare, fill up to 3 + 3.
            if item.rarity != Rarity::Magic && item.rarity != Rarity::Rare {
                return Err(CraftError::WrongRarity);
            }
            item.rarity = Rarity::Rare;
            reroll_affixes(item, 3, 3, rng, factory);
        }
        Material::Rune => {
            // Reroll prefixes only.
            if item.rarity == Rarity::Normal {
                return Err(CraftError::WrongRarity);
            }
            let keep: Vec<_> = item
                .affixes
                .iter()
                .filter(|a| data::affix_by_id(&a.affix).map(|d| !d.prefix).unwrap_or(false))
                .cloned()
                .collect();
            item.affixes = keep;
            reroll_affixes_partial(item, item.max_affixes().0, 0, rng, factory);
            if item.affixes.is_empty() {
                return Err(CraftError::NoAffixSlot);
            }
        }
        Material::Sigil => {
            // Reroll suffixes only.
            if item.rarity == Rarity::Normal {
                return Err(CraftError::WrongRarity);
            }
            let keep: Vec<_> = item
                .affixes
                .iter()
                .filter(|a| data::affix_by_id(&a.affix).map(|d| d.prefix).unwrap_or(false))
                .cloned()
                .collect();
            item.affixes = keep;
            reroll_affixes_partial(item, 0, item.max_affixes().1, rng, factory);
            if item.affixes.is_empty() {
                return Err(CraftError::NoAffixSlot);
            }
        }
        Material::Essence => {
            // Raise every affix to its highest allowed tier and value.
            if item.rarity != Rarity::Rare {
                return Err(CraftError::WrongRarity);
            }
            for a in &mut item.affixes {
                if let Some(def) = data::affix_by_id(&a.affix) {
                    let mut tier = 1u32;
                    for (i, lvl) in def.tier_level.iter().enumerate() {
                        if *lvl <= item.item_level {
                            tier = (i + 1) as u32;
                        }
                    }
                    a.tier = tier;
                    a.value = def.tiers[(tier - 1) as usize].1;
                }
            }
        }
        Material::Core => {
            // +1 affix tier where the item level allows it.
            if item.rarity == Rarity::Normal {
                return Err(CraftError::WrongRarity);
            }
            let ilvl = item.item_level;
            for a in &mut item.affixes {
                if let Some(def) = data::affix_by_id(&a.affix) {
                    let max_tier = def.tier_level.iter().filter(|l| **l <= ilvl).count() as u32;
                    if a.tier < max_tier {
                        a.tier += 1;
                        let (lo, hi) = def.tiers[(a.tier - 1) as usize];
                        a.value = ((lo + hi) / 2.0 * 10.0).round() / 10.0;
                    }
                }
            }
        }
    }
    wallet.spend(material, cost);
    Ok(())
}

fn reroll_affixes(item: &mut Item, prefixes: usize, suffixes: usize, rng: &mut Rng, _f: &mut ItemFactory) {
    item.affixes.clear();
    roll_into(item, prefixes, suffixes, rng);
}

fn reroll_affixes_partial(item: &mut Item, prefixes: usize, suffixes: usize, rng: &mut Rng, _f: &mut ItemFactory) {
    roll_into(item, prefixes, suffixes, rng);
}

/// Roll affixes into an item that already may hold some (keeps existing ones).
fn roll_into(item: &mut Item, prefixes: usize, suffixes: usize, rng: &mut Rng) {
    let slot = item.slot;
    let ilvl = item.item_level;
    for (is_prefix, count) in [(true, prefixes), (false, suffixes)] {
        let have = item
            .affixes
            .iter()
            .filter(|a| data::affix_by_id(&a.affix).map(|d| d.prefix == is_prefix).unwrap_or(false))
            .count();
        if have >= count {
            continue;
        }
        for _ in have..count {
            let taken: Vec<String> = item.affixes.iter().map(|a| a.affix.clone()).collect();
            let pool: Vec<_> = data::AFFIXES
                .iter()
                .filter(|a| {
                    a.prefix == is_prefix
                        && a.slots.contains(&slot)
                        && a.tier_level[0] <= ilvl
                        && !taken.contains(&a.id.to_string())
                })
                .collect();
            if pool.is_empty() {
                break;
            }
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
            let mut tier = 1u32;
            for (i, lvl) in chosen.tier_level.iter().enumerate() {
                if *lvl <= ilvl {
                    tier = (i + 1) as u32;
                }
            }
            let (lo, hi) = chosen.tiers[(tier - 1) as usize];
            let value = if hi > lo { lo + rng.next_f64() * (hi - lo) } else { lo };
            item.affixes.push(crate::items::AffixRoll {
                affix: chosen.id.to_string(),
                tier,
                value: (value * 10.0).round() / 10.0,
            });
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::items::ItemFactory;
    use crate::math::Rng;

    fn wallet_with(m: Material, n: u32) -> Wallet {
        let mut w = Wallet::default();
        for _ in 0..n {
            w.add(m, 1);
        }
        w
    }

    #[test]
    fn shard_upgrades_normal_to_magic() {
        let mut f = ItemFactory::new(1);
        let mut rng = Rng::new(3);
        let mut item = f.roll(10, Rarity::Normal, &mut rng, Some("helm_ash_hood"));
        let mut wallet = wallet_with(Material::Shard, 1);
        craft(&mut item, Material::Shard, &mut wallet, &mut rng, &mut f).unwrap();
        assert_eq!(item.rarity, Rarity::Magic);
        assert!(item.prefix_count() <= 1 && item.suffix_count() <= 1);
        assert_eq!(wallet.count(Material::Shard), 0);
    }

    #[test]
    fn craft_fails_without_material() {
        let mut f = ItemFactory::new(1);
        let mut rng = Rng::new(3);
        let mut item = f.roll(10, Rarity::Normal, &mut rng, Some("helm_ash_hood"));
        let mut wallet = Wallet::default();
        let e = craft(&mut item, Material::Shard, &mut wallet, &mut rng, &mut f).unwrap_err();
        assert_eq!(e, CraftError::InsufficientMaterial);
        assert_eq!(item.rarity, Rarity::Normal);
    }

    #[test]
    fn ember_upgrades_magic_to_rare() {
        let mut f = ItemFactory::new(1);
        let mut rng = Rng::new(5);
        let mut item = f.roll(40, Rarity::Magic, &mut rng, Some("weapon_ember_blade"));
        let mut wallet = wallet_with(Material::Ember, 2);
        craft(&mut item, Material::Ember, &mut wallet, &mut rng, &mut f).unwrap();
        assert_eq!(item.rarity, Rarity::Rare);
        assert!(item.is_valid());
    }

    #[test]
    fn essence_raises_all_affix_values_to_top() {
        let mut f = ItemFactory::new(1);
        let mut rng = Rng::new(9);
        let mut item = f.roll(30, Rarity::Rare, &mut rng, Some("weapon_slag_hammer"));
        let mut wallet = wallet_with(Material::Essence, 3);
        craft(&mut item, Material::Essence, &mut wallet, &mut rng, &mut f).unwrap();
        for a in &item.affixes {
            let def = data::affix_by_id(&a.affix).unwrap();
            assert_eq!(a.value, def.tiers[(a.tier - 1) as usize].1);
        }
    }

    #[test]
    fn core_raises_tier_within_item_level() {
        let mut f = ItemFactory::new(1);
        let mut rng = Rng::new(21);
        let mut item = f.roll(30, Rarity::Rare, &mut rng, Some("weapon_slag_hammer"));
        let before: Vec<u32> = item.affixes.iter().map(|a| a.tier).collect();
        let mut wallet = wallet_with(Material::Core, 2);
        craft(&mut item, Material::Core, &mut wallet, &mut rng, &mut f).unwrap();
        let after: Vec<u32> = item.affixes.iter().map(|a| a.tier).collect();
        for (b, a) in before.iter().zip(after.iter()) {
            assert!(*a >= *b);
        }
    }

    #[test]
    fn unique_items_cannot_be_crafted() {
        let mut f = ItemFactory::new(1);
        let mut rng = Rng::new(23);
        let mut item = f.roll(8, Rarity::Unique, &mut rng, Some("helm_ash_hood"));
        if item.unique.is_some() {
            let mut wallet = wallet_with(Material::Shard, 1);
            let e = craft(&mut item, Material::Shard, &mut wallet, &mut rng, &mut f).unwrap_err();
            assert_eq!(e, CraftError::Unique);
        }
    }
}
