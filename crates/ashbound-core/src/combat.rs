//! Deterministic combat: one hero against one monster, in 1 ms ticks.
//!
//! Rules:
//! - The hero attacks every `cast_ms` (from the skill and supports).
//! - The monster attacks every `MONSTER_INTERVAL_MS`.
//! - The hero's life is `base_life * (1 + inc_life/100) + flat_life`.
//! - Damage uses `math::compute_damage`.
//! - The hero crits with `crit_chance` (base 5% + stats).
//! - Armour reduces incoming damage: damage * 100 / (100 + armour).
//! - The fight ends when one side reaches 0 life.
//! - The same seed and inputs always give the same result.

use crate::data::{self, BossDef};
use crate::math::{compute_damage, DamageInput, Rng};
use crate::model::*;
use crate::skills::SkillSetup;
use serde::{Deserialize, Serialize};

pub const MONSTER_INTERVAL_MS: u32 = 1000;
pub const BASE_HERO_LIFE: u64 = 100;
pub const BASE_HERO_LIFE_PER_LEVEL: u64 = 12;
pub const BASE_CRIT_CHANCE: f64 = 0.05;

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct HeroBuild {
    pub name: String,
    pub class: Class,
    pub level: u32,
    pub skill: SkillSetup,
    /// Sum of all gear stats.
    pub gear: Stats,
    /// Sum of all passive tree stats.
    pub tree: Stats,
    /// Weapon base damage (0 if the hero has no weapon equipped).
    pub weapon_damage: u64,
    pub weapon_type: DamageType,
}

impl HeroBuild {
    pub fn total_stats(&self) -> Stats {
        let mut s = self.gear;
        s.add(&self.tree);
        s.add(&self.skill.stats());
        s
    }

    pub fn max_life(&self) -> u64 {
        let s = self.total_stats();
        let base = BASE_HERO_LIFE + BASE_HERO_LIFE_PER_LEVEL * (self.level.saturating_sub(1) as u64);
        let life = base as f64 * (1.0 + s.inc_life / 100.0) + s.flat_life;
        life.max(1.0).round() as u64
    }

    pub fn crit_chance(&self) -> f64 {
        let s = self.total_stats();
        // crit_chance stat is in percent points (e.g. 5.0 = +5%).
        (BASE_CRIT_CHANCE + s.crit_chance / 100.0).clamp(0.0, 0.95)
    }

    pub fn crit_mult(&self) -> u64 {
        let s = self.total_stats();
        (1500.0 + s.crit_mult * 10.0).max(1000.0) as u64
    }

    /// Raw damage per hit before resists.
    pub fn raw_damage(&self) -> u64 {
        let s = self.total_stats();
        let base = self.weapon_damage + self.skill.skill_def().map(|d| d.base_damage).unwrap_or(0);
        let raw = base as f64 * (1.0 + s.inc_damage / 100.0) * (s.flat_damage / 100.0 + 1.0);
        let mult = self.skill.damage_mult() as f64 / 1000.0;
        (raw * mult).max(1.0) as u64
    }
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct MonsterSpec {
    pub name: String,
    pub life: u64,
    pub damage: u64,
    pub armour: u64,
    pub resists: [f64; 5],
    pub damage_type: DamageType,
    pub interval_ms: u32,
}

impl MonsterSpec {
    pub fn from_boss(b: &BossDef) -> Self {
        Self {
            name: b.name.to_string(),
            life: b.life,
            damage: b.damage,
            armour: b.armour,
            resists: b.resists,
            damage_type: b.damage_type,
            interval_ms: MONSTER_INTERVAL_MS,
        }
    }

    /// A normal map monster for a given tier. Tier 1..16.
    pub fn for_tier(tier: u32) -> Self {
        let (_, life, dmg) = data::map_tier(tier).unwrap_or((1, 80, 6));
        Self {
            name: format!("Map Monster T{tier}"),
            life,
            damage: dmg,
            armour: 10 * tier as u64,
            resists: [0.0, 0.05, 0.05, 0.05, 0.0],
            damage_type: DamageType::Physical,
            interval_ms: MONSTER_INTERVAL_MS,
        }
    }
}

/// The single thing that killed the hero, kept for the death recap.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct DeathRecap {
    pub killer: String,
    pub damage_type: DamageType,
    pub last_hit: u64,
    pub time_ms: u32,
    pub hero_life: u64,
    pub monster_life_left: u64,
    pub advice: String,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct FightResult {
    pub hero_won: bool,
    pub time_ms: u32,
    pub hero_hits: u32,
    pub hero_crits: u32,
    pub monster_hits: u32,
    pub damage_dealt: u64,
    pub damage_taken: u64,
    pub recap: Option<DeathRecap>,
}

fn resist_for(hero: &HeroBuild, ty: DamageType) -> f64 {
    let s = hero.total_stats();
    let r = match ty {
        DamageType::Physical => 0.0,
        DamageType::Fire => s.fire_res,
        DamageType::Cold => s.cold_res,
        DamageType::Lightning => s.lightning_res,
        DamageType::Chaos => s.chaos_res,
    };
    (r / 100.0).clamp(0.0, 0.75)
}

/// Run one fight. Deterministic for a given `rng` state and inputs.
pub fn fight(hero: &HeroBuild, monster: &MonsterSpec, rng: &mut Rng) -> FightResult {
    let mut hero_life = hero.max_life() as i64;
    let mut monster_life = monster.life as i64;
    let hero_interval = hero.skill.cast_ms().max(1);
    let monster_interval = monster.interval_ms.max(1);
    let mut t = 0u32;
    let mut next_hero = hero_interval;
    let mut next_monster = monster_interval;
    let mut hero_hits = 0u32;
    let mut hero_crits = 0u32;
    let mut monster_hits = 0u32;
    let mut damage_dealt = 0u64;
    let mut damage_taken = 0u64;

    let raw = hero.raw_damage();
    let crit_chance = hero.crit_chance();
    let crit_mult = hero.crit_mult();
    let hero_stats = hero.total_stats();
    let hero_armour = (hero_stats.flat_armour * (1.0 + hero_stats.inc_defence / 100.0)).round() as u64;
    let skill_type = hero
        .skill
        .skill_def()
        .map(|s| s.damage_type)
        .unwrap_or(DamageType::Physical);
    let res_index = |t: DamageType| match t {
        DamageType::Physical => 0,
        DamageType::Fire => 1,
        DamageType::Cold => 2,
        DamageType::Lightning => 3,
        DamageType::Chaos => 4,
    };

    let mut last_hit = 0u64;

    while t < 600_000 {
        // Advance to the next event.
        if next_hero <= next_monster {
            t = next_hero;
            next_hero += hero_interval;
            // Hero hits.
            let crit = rng.next_f64() < crit_chance;
            let mut input = DamageInput::new(raw);
            input.crit = crit;
            input.crit_mult = crit_mult;
            input.resist = monster.resists[res_index(skill_type)] as f32;
            let dmg = compute_damage(&input);
            monster_life -= dmg as i64;
            damage_dealt += dmg;
            hero_hits += 1;
            if crit {
                hero_crits += 1;
            }
            if monster_life <= 0 {
                return FightResult {
                    hero_won: true,
                    time_ms: t,
                    hero_hits,
                    hero_crits,
                    monster_hits,
                    damage_dealt,
                    damage_taken,
                    recap: None,
                };
            }
        } else {
            t = next_monster;
            next_monster += monster_interval;
            // Monster hits.
            let mut input = DamageInput::new(monster.damage);
            input.resist = resist_for(hero, monster.damage_type) as f32;
            let raw_hit = compute_damage(&input);
            // Armour reduction: damage * 100 / (100 + armour), floor 5%.
            let after_armour = (raw_hit * 100) / (100 + hero_armour);
            let dmg = after_armour.max(1);
            hero_life -= dmg as i64;
            damage_taken += dmg;
            monster_hits += 1;
            last_hit = dmg;
            // Life regen.
            let regen = hero_stats.life_regen.max(0.0) * (monster_interval as f64 / 1000.0);
            if regen > 0.0 {
                hero_life = (hero_life + regen.round() as i64).min(hero.max_life() as i64);
            }
            // Leech: a fraction of damage dealt back to life.
            let leech = (dmg as f64 * hero_stats.life_leech / 100.0).round() as i64;
            if leech > 0 {
                hero_life = (hero_life + leech).min(hero.max_life() as i64);
            }
            if hero_life <= 0 {
                return FightResult {
                    hero_won: false,
                    time_ms: t,
                    hero_hits,
                    hero_crits,
                    monster_hits,
                    damage_dealt,
                    damage_taken,
                    recap: Some(DeathRecap {
                        killer: monster.name.clone(),
                        damage_type: monster.damage_type,
                        last_hit,
                        time_ms: t,
                        hero_life: 0,
                        monster_life_left: monster_life.max(0) as u64,
                        advice: format!(
                            "You took {last_hit} from {} ({:?}). Try more life, resistance or armour.",
                            monster.name, monster.damage_type
                        ),
                    }),
                };
            }
        }
    }
    // Timeout: the hero could not finish the monster.
    FightResult {
        hero_won: false,
        time_ms: t,
        hero_hits,
        hero_crits,
        monster_hits,
        damage_dealt,
        damage_taken,
        recap: Some(DeathRecap {
            killer: monster.name.clone(),
            damage_type: monster.damage_type,
            last_hit,
            time_ms: t,
            hero_life: hero_life.max(0) as u64,
            monster_life_left: monster_life.max(0) as u64,
            advice: format!("The fight timed out with {} monster life left. Try more damage.", monster_life.max(0)),
        }),
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::data;
    use crate::skills::SkillSetup;

    fn test_build() -> HeroBuild {
        HeroBuild {
            name: "test".into(),
            class: Class::Ironbound,
            level: 20,
            skill: SkillSetup::new("skill_cleave", vec!["sup_melee_phys"]),
            gear: Stats { inc_life: 30.0, flat_life: 40.0, fire_res: 20.0, ..Stats::ZERO },
            tree: Stats { inc_damage: 20.0, flat_life: 30.0, ..Stats::ZERO },
            weapon_damage: 10,
            weapon_type: DamageType::Physical,
        }
    }

    #[test]
    fn same_seed_same_result() {
        let b = test_build();
        let m = MonsterSpec::for_tier(3);
        let mut r1 = Rng::new(42);
        let mut r2 = Rng::new(42);
        let a = fight(&b, &m, &mut r1);
        let c = fight(&b, &m, &mut r2);
        assert_eq!(a, c);
    }

    #[test]
    fn hero_beats_a_tier_one_monster() {
        let b = test_build();
        let m = MonsterSpec::for_tier(1);
        let mut r = Rng::new(1);
        let res = fight(&b, &m, &mut r);
        assert!(res.hero_won, "hero lost: {:?}", res.recap);
        assert!(res.hero_hits > 0);
        assert!(res.damage_dealt >= m.life);
    }

    #[test]
    fn a_boss_can_kill_a_weak_hero_and_gives_a_recap() {
        let mut b = test_build();
        b.level = 1;
        b.gear = Stats::ZERO;
        b.tree = Stats::ZERO;
        let boss = data::boss_by_id("boss_void_choir").unwrap();
        let m = MonsterSpec::from_boss(boss);
        let mut r = Rng::new(7);
        let res = fight(&b, &m, &mut r);
        assert!(!res.hero_won);
        let recap = res.recap.unwrap();
        assert_eq!(recap.killer, boss.name);
        assert!(!recap.advice.is_empty());
    }

    #[test]
    fn max_life_grows_with_stats() {
        let mut b = test_build();
        let l0 = b.max_life();
        b.gear.flat_life += 100.0;
        assert!(b.max_life() > l0);
    }

    #[test]
    fn crit_chance_is_capped() {
        let mut b = test_build();
        b.gear.crit_chance = 1000.0;
        assert!(b.crit_chance() <= 0.95);
    }

    #[test]
    fn support_damage_increases_raw_damage() {
        let mut a = test_build();
        let mut b = test_build();
        b.skill = SkillSetup::new("skill_cleave", vec!["sup_melee_phys", "sup_area_dmg"]);
        assert!(b.raw_damage() > a.raw_damage());
        a.gear.inc_damage += 10.0;
        assert!(a.raw_damage() > test_build().raw_damage());
    }
}
