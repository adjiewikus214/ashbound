//! Dungeon rules: unlock checks, the boss fight, and the boss drop.
//!
//! Rules:
//! - A main region opens when the region before it is cleared once.
//! - A side dungeon opens when its unlock rule is met: a named dungeon is
//!   cleared once, or the hero reached a given map tier.
//! - A dungeon boss is a `MonsterSpec` built from its `BossDef`.
//! - On a win the hero gets the dungeon XP and Shards. The boss unique drops
//!   with `drop_chance` percent; the roll uses the session RNG, so it is
//!   deterministic for a given seed.
//! - A cleared dungeon stays cleared and opens what it unlocks.

use crate::combat::{fight, FightResult, HeroBuild, MonsterSpec};
use crate::data::{self, DungeonDef, UnlockReq};
use crate::items::{Item, ItemFactory};
use crate::math::Rng;
use crate::model::*;
use crate::saves::GameState;

/// True when the unlock rule of `d` is met for this state.
pub fn is_unlocked(state: &GameState, d: &DungeonDef) -> bool {
    match d.unlock {
        UnlockReq::Start => true,
        UnlockReq::Clear(id) => state.dungeons_cleared.iter().any(|c| c == id),
        UnlockReq::Tier(t) => state.highest_map_tier >= t,
    }
}

/// A short reason line for a locked dungeon, for the UI.
pub fn unlock_text(d: &DungeonDef) -> String {
    match d.unlock {
        UnlockReq::Start => "Open from the start.".to_string(),
        UnlockReq::Clear(id) => {
            let name = data::dungeon_by_id(id).map(|x| x.name).unwrap_or(id);
            format!("Opens after you clear {}.", name)
        }
        UnlockReq::Tier(t) => format!("Opens when you reach map tier {}.", t),
    }
}

/// The boss monster of a dungeon.
pub fn boss_monster(d: &DungeonDef) -> MonsterSpec {
    match data::boss_by_id(d.boss_id) {
        Some(b) => MonsterSpec::from_boss(b),
        None => MonsterSpec::for_tier(d.tier),
    }
}

/// Outcome of one dungeon run.
#[derive(Clone, Debug)]
pub struct DungeonRun {
    pub fight: FightResult,
    /// The guaranteed boss unique, when the drop roll succeeds and it fits
    /// the bag. `None` if the roll failed or the bag was full.
    pub unique_drop: Option<Item>,
    /// A random extra item (Magic, item level = tier * 3) on a win.
    pub bonus_drop: Option<Item>,
    /// True when the drop chance was rolled but the bag was full.
    pub bag_full: bool,
    /// True the first time this dungeon is cleared.
    pub first_clear: bool,
    /// Ids of dungeons that opened because of this clear.
    pub unlocked: Vec<String>,
}

/// Roll the boss unique for a dungeon. The unique keeps the element of its
/// boss. Returns `None` when the chance roll fails.
pub fn roll_unique(d: &DungeonDef, factory: &mut ItemFactory, rng: &mut Rng) -> Option<Item> {
    if rng.below(100) >= d.drop_chance as u64 {
        return None;
    }
    let u = data::unique_by_id(d.drop_id)?;
    let base = data::BASES
        .iter()
        .find(|b| b.slot == u.slot && b.level <= u.level.max(1))
        .map(|b| b.id)
        .unwrap_or(data::BASES[0].id);
    let mut item = factory.roll(u.level.max(1), Rarity::Unique, rng, Some(base));
    item.unique = Some(u.id.to_string());
    item.name = u.name.to_string();
    item.rarity = Rarity::Unique;
    item.slot = u.slot;
    item.item_level = u.level;
    item.affixes.clear();
    Some(item)
}

/// Run one dungeon. Caller must check `is_unlocked` first.
pub fn run(
    state: &mut GameState,
    hero: &HeroBuild,
    d: &DungeonDef,
    factory: &mut ItemFactory,
    rng: &mut Rng,
) -> DungeonRun {
    let monster = boss_monster(d);
    let result = fight(hero, &monster, rng);
    let mut out = DungeonRun {
        fight: result.clone(),
        unique_drop: None,
        bonus_drop: None,
        bag_full: false,
        first_clear: false,
        unlocked: Vec::new(),
    };
    if !result.hero_won {
        return out;
    }

    let open_before: Vec<&str> = data::all_dungeons()
        .filter(|x| is_unlocked(state, x))
        .map(|x| x.id)
        .collect();

    if !state.dungeons_cleared.iter().any(|c| c == d.id) {
        state.dungeons_cleared.push(d.id.to_string());
        out.first_clear = true;
    }
    state.highest_map_tier = state.highest_map_tier.max(d.tier);
    state.xp += d.xp;
    advance_level(state);
    state.wallet.add(data::Material::Shard, d.shards);

    if let Some(item) = roll_unique(d, factory, rng) {
        if state.inventory.add_to_bag(item.clone()) {
            out.unique_drop = Some(item);
        } else {
            out.bag_full = true;
        }
    }
    let bonus = factory.roll(d.tier * 3, Rarity::Magic, rng, None);
    match state.filter.decide(&bonus) {
        crate::lootfilter::FilterAction::Keep => {
            if state.inventory.add_to_bag(bonus.clone()) {
                out.bonus_drop = Some(bonus);
            }
        }
        crate::lootfilter::FilterAction::Salvage => {
            let shards = crate::lootfilter::LootFilter::salvage_value(&bonus);
            state.wallet.add(data::Material::Shard, shards);
        }
    }

    out.unlocked = data::all_dungeons()
        .filter(|x| !open_before.contains(&x.id) && is_unlocked(state, x))
        .map(|x| x.id.to_string())
        .collect();
    state.next_uid = factory.next_uid;
    out
}

/// Level up the state until the next level needs more XP. Passive points
/// are not spent here.
pub fn advance_level(state: &mut GameState) {
    while state.level < MAX_LEVEL {
        let need = xp_to_next(state.level);
        if need == 0 || state.xp < need {
            break;
        }
        state.xp -= need;
        state.level += 1;
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::saves::Inventory;
    use crate::skills::SkillSetup;
    use crate::tree::TreeBuild;

    fn fresh() -> GameState {
        GameState {
            class: Class::Ironbound,
            level: 1,
            xp: 0,
            life: 100,
            tree: TreeBuild::new(Class::Ironbound, Vec::new()),
            skill: SkillSetup::new("skill_cleave", Vec::new()),
            inventory: Inventory::new(),
            ..GameState::default()
        }
    }

    fn strong_hero(level: u32) -> HeroBuild {
        HeroBuild {
            name: "test".into(),
            class: Class::Ironbound,
            level,
            skill: SkillSetup::new("skill_cleave", vec!["sup_melee_phys", "sup_area_dmg"]),
            gear: Stats { inc_life: 200.0, flat_life: 500.0, flat_armour: 200.0, inc_damage: 300.0, fire_res: 75.0, cold_res: 75.0, lightning_res: 75.0, chaos_res: 60.0, ..Stats::ZERO },
            tree: Stats::ZERO,
            weapon_damage: 60,
            weapon_type: DamageType::Physical,
        }
    }

    #[test]
    fn only_the_first_region_is_open_at_the_start() {
        let st = fresh();
        let open: Vec<&str> = data::all_dungeons().filter(|d| is_unlocked(&st, d)).map(|d| d.id).collect();
        assert_eq!(open, vec!["dun_ashfall_kiln"]);
    }

    #[test]
    fn table_has_16_regions_and_10_side_dungeons() {
        assert_eq!(data::DUNGEONS.len(), 16);
        assert_eq!(data::SIDE_DUNGEONS.len(), 10);
        for d in data::all_dungeons() {
            assert!(data::boss_by_id(d.boss_id).is_some(), "missing boss for {}", d.id);
            let u = data::unique_by_id(d.drop_id).expect("drop unique");
            assert_eq!(u.damage_type, d.element, "drop element must match boss element for {}", d.id);
            let b = data::boss_by_id(d.boss_id).unwrap();
            assert_eq!(b.damage_type, d.element, "boss element must match dungeon element for {}", d.id);
            assert_eq!(u.source, Some(d.boss_id), "unique source must name its boss for {}", d.id);
            assert!(!d.lore.is_empty());
        }
    }

    #[test]
    fn every_boss_is_used_once_and_drops_one_unique() {
        let mut seen = Vec::new();
        for d in data::all_dungeons() {
            assert!(!seen.contains(&d.boss_id), "boss {} used twice", d.boss_id);
            seen.push(d.boss_id);
        }
        assert_eq!(seen.len(), data::BOSSES.len());
        let mut drops = Vec::new();
        for d in data::all_dungeons() {
            assert!(!drops.contains(&d.drop_id), "drop {} used twice", d.drop_id);
            drops.push(d.drop_id);
        }
    }

    #[test]
    fn side_dungeon_opens_after_its_clear_requirement() {
        let mut st = fresh();
        let side = data::dungeon_by_id("side_ember_crypt").unwrap();
        assert!(!is_unlocked(&st, side));
        st.dungeons_cleared.push("dun_ashfall_kiln".to_string());
        assert!(is_unlocked(&st, side));
        // Tier unlock: the quiet room needs tier 10.
        let room = data::dungeon_by_id("side_chorus_room").unwrap();
        assert!(!is_unlocked(&st, room));
        st.highest_map_tier = 10;
        assert!(is_unlocked(&st, room));
    }

    #[test]
    fn a_win_grants_the_unique_with_the_boss_element() {
        let mut st = fresh();
        let d = data::dungeon_by_id("dun_ashfall_kiln").unwrap();
        let hero = strong_hero(60);
        let mut factory = ItemFactory::new(1);
        let mut rng = Rng::new(7);
        let mut got = None;
        for _ in 0..50 {
            let r = run(&mut st, &hero, d, &mut factory, &mut rng);
            assert!(r.fight.hero_won);
            if let Some(u) = r.unique_drop {
                got = Some(u);
                break;
            }
        }
        let item = got.expect("unique drop within 50 clears");
        let def = data::unique_by_id(&item.unique.clone().unwrap()).unwrap();
        assert_eq!(def.damage_type, DamageType::Fire, "kiln tyrant drops a fire unique");
        assert_eq!(def.source, Some(d.boss_id));
        assert!(st.dungeons_cleared.contains(&d.id.to_string()));
    }

    #[test]
    fn a_clear_opens_the_next_region_and_the_side_dungeon() {
        let mut st = fresh();
        let d = data::dungeon_by_id("dun_ashfall_kiln").unwrap();
        let hero = strong_hero(60);
        let mut factory = ItemFactory::new(1);
        let mut rng = Rng::new(3);
        let r = run(&mut st, &hero, d, &mut factory, &mut rng);
        assert!(r.first_clear);
        assert!(r.unlocked.contains(&"dun_cinder_gallows".to_string()));
        assert!(r.unlocked.contains(&"side_ember_crypt".to_string()));
        let again = run(&mut st, &hero, d, &mut factory, &mut rng);
        assert!(!again.first_clear);
    }

    #[test]
    fn a_loss_gives_nothing() {
        let mut st = fresh();
        let d = data::dungeon_by_id("dun_void_sanctum").unwrap();
        let hero = fresh_hero();
        let mut factory = ItemFactory::new(1);
        let mut rng = Rng::new(1);
        let r = run(&mut st, &hero, d, &mut factory, &mut rng);
        assert!(!r.fight.hero_won);
        assert!(r.unique_drop.is_none());
        assert!(st.dungeons_cleared.is_empty());
        assert_eq!(st.level, 1);
    }

    fn fresh_hero() -> HeroBuild {
        HeroBuild {
            name: "weak".into(),
            class: Class::Ironbound,
            level: 1,
            skill: SkillSetup::new("skill_cleave", Vec::new()),
            gear: Stats::ZERO,
            tree: Stats::ZERO,
            weapon_damage: 6,
            weapon_type: DamageType::Physical,
        }
    }
}
