//! The three reference builds used by the command-line simulator and by the
//! tier-curve guard test. Shared here so the test and the binary stay in sync.

use crate::combat::HeroBuild;
use crate::model::*;
use crate::skills::SkillSetup;
use crate::tree::TreeBuild;

/// Default hero level for a map tier: tier * 2 + 10, capped at 60.
pub fn expected_level(tier: u32) -> u32 {
    tier.saturating_mul(2).saturating_add(10).min(60)
}

/// Three builds that play differently. Gear and tree grow with the hero level:
/// level 1-20 uses the base kit, level 21+ adds budget gear and tree points.
/// - Ironbound: life + physical cleave, tanky, slow.
/// - Shade: fast critical attacks, low life, high dps.
/// - Emberwright: fire spells with elemental supports, medium life.
pub fn builds(level: u32) -> Vec<HeroBuild> {
    let tree = |class: Class, points: u32| TreeBuild::valid_build(class, points).stats();
    // Budget gear tier: 0 at level 1..20, 1 at 21..39, 2 at 40+.
    let kit = if level >= 40 { 2.0 } else if level >= 21 { 1.0 } else { 0.0 };
    let kit_life = 60.0 + kit * 40.0;
    let kit_flat_life = 60.0 + kit * 45.0;
    let kit_armour = 40.0 + kit * 45.0;
    let kit_res = 25.0 + kit * 12.0;

    let ironbound = HeroBuild {
        name: "Ironbound (life + cleave)".into(),
        class: Class::Ironbound,
        level,
        skill: SkillSetup::new("skill_cleave", vec!["sup_melee_phys", "sup_area_dmg", "sup_faster_attack"]),
        gear: Stats {
            inc_life: kit_life, flat_life: kit_flat_life, flat_armour: kit_armour,
            fire_res: kit_res, cold_res: 15.0, life_regen: 2.0 + kit * 2.0, ..Stats::ZERO
        },
        tree: tree(Class::Ironbound, level - 1),
        weapon_damage: 16 + (kit * 10.0) as u64,
        weapon_type: DamageType::Physical,
    };

    let shade = HeroBuild {
        name: "Shade (crit + bow)".into(),
        class: Class::Shade,
        level,
        skill: SkillSetup::new("skill_pierce", vec!["sup_ranged_dmg", "sup_crit_chance", "sup_faster_attack"]),
        gear: Stats {
            crit_chance: 18.0, crit_mult: 500.0, inc_speed: 20.0, flat_life: 20.0 + kit * 20.0,
            fire_res: 15.0, cold_res: 15.0, ..Stats::ZERO
        },
        tree: tree(Class::Shade, level - 1),
        weapon_damage: 14 + (kit * 7.0) as u64,
        weapon_type: DamageType::Physical,
    };

    let ember = HeroBuild {
        name: "Emberwright (fire spells)".into(),
        class: Class::Emberwright,
        level,
        skill: SkillSetup::new("skill_fireball", vec!["sup_fire_pen", "sup_elemental", "sup_crit_mult"]),
        gear: Stats {
            inc_damage: 30.0 + kit * 45.0, flat_damage: 40.0 + kit * 45.0,
            flat_life: 40.0 + kit * 80.0, inc_life: kit * 5.0,
            flat_armour: kit * 60.0, fire_res: 20.0, lightning_res: 15.0,
            life_regen: 2.0 + kit * 4.0, ..Stats::ZERO
        },
        tree: tree(Class::Emberwright, level - 1),
        weapon_damage: 10 + (kit * 5.0) as u64,
        weapon_type: DamageType::Fire,
    };

    vec![ironbound, shade, ember]
}
