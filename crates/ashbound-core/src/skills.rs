//! Skill and support linking. A skill holds up to 3 supports. A support links
//! when its tag list is empty (any skill) or shares a tag with the skill.

use crate::data::{self, SkillDef, SupportDef};
use crate::model::*;
use serde::{Deserialize, Serialize};

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct SkillSetup {
    pub skill: String,
    pub supports: Vec<String>,
}

impl SkillSetup {
    pub fn new(skill: &str, supports: Vec<&str>) -> Self {
        Self {
            skill: skill.to_string(),
            supports: supports.into_iter().map(|s| s.to_string()).collect(),
        }
    }

    pub fn skill_def(&self) -> Option<&'static SkillDef> {
        data::skill_by_id(&self.skill)
    }

    pub fn support_defs(&self) -> Vec<&'static SupportDef> {
        self.supports.iter().filter_map(|s| data::support_by_id(s)).collect()
    }

    /// A support links to the skill when its tags are empty or share one tag.
    pub fn supports_compatible(&self, support: &SupportDef) -> bool {
        let Some(skill) = self.skill_def() else { return false };
        if support.tags.is_empty() {
            return true;
        }
        support.tags.iter().any(|t| skill.tags.contains(t))
    }

    /// Every linked support is compatible, and the count is at most 3.
    pub fn is_valid(&self) -> bool {
        if self.supports.len() > 3 {
            return false;
        }
        self.skill_def().is_some()
            && self.support_defs().iter().all(|s| self.supports_compatible(s))
            && self.supports.iter().all(|s| data::support_by_id(s).is_some())
    }

    /// Effective damage multiplier (thousandths) of skill times all supports.
    pub fn damage_mult(&self) -> u64 {
        let base = self.skill_def().map(|s| s.mult).unwrap_or(1000);
        let mut m = base;
        for s in self.support_defs() {
            m = m.saturating_mul(s.damage_mult) / 1000;
        }
        m
    }

    /// Effective cast speed multiplier (thousandths).
    pub fn speed_mult(&self) -> u64 {
        let mut m = 1000u64;
        for s in self.support_defs() {
            m = m.saturating_mul(s.speed_mult) / 1000;
        }
        m
    }

    /// Base cast interval in ms after speed supports.
    pub fn cast_ms(&self) -> u32 {
        let base = self.skill_def().map(|s| s.cast_ms).unwrap_or(1000);
        let speed = self.speed_mult().max(100) as f64 / 1000.0;
        (base as f64 / speed).round() as u32
    }

    /// Extra stats from linked supports (and the skill itself).
    pub fn stats(&self) -> Stats {
        let mut s = Stats::ZERO;
        if let Some(sk) = self.skill_def() {
            s.add(&sk.stats);
        }
        for sup in self.support_defs() {
            s.add(&sup.stats);
            s.crit_chance += sup.crit_chance;
            s.crit_mult += sup.crit_mult;
        }
        s
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn skill_table_has_twelve_active() {
        assert_eq!(data::ACTIVE_SKILLS.len(), 12);
    }

    #[test]
    fn support_table_has_eighteen() {
        assert_eq!(data::SUPPORTS.len(), 18);
    }

    #[test]
    fn melee_skill_accepts_melee_support() {
        let s = SkillSetup::new("skill_cleave", vec![]);
        let sup = data::support_by_id("sup_melee_phys").unwrap();
        assert!(s.supports_compatible(sup));
    }

    #[test]
    fn melee_skill_rejects_ranged_support() {
        let s = SkillSetup::new("skill_cleave", vec![]);
        let sup = data::support_by_id("sup_ranged_dmg").unwrap();
        assert!(!s.supports_compatible(sup));
        let bad = SkillSetup::new("skill_cleave", vec!["sup_ranged_dmg"]);
        assert!(!bad.is_valid());
    }

    #[test]
    fn four_supports_is_invalid() {
        let s = SkillSetup::new(
            "skill_cleave",
            vec!["sup_melee_phys", "sup_area_dmg", "sup_crit_chance", "sup_crit_mult"],
        );
        assert!(!s.is_valid());
    }

    #[test]
    fn valid_three_supports_boost_damage_and_speed() {
        let s = SkillSetup::new("skill_cleave", vec!["sup_melee_phys", "sup_area_dmg", "sup_faster_attack"]);
        assert!(s.is_valid());
        assert!(s.damage_mult() > 1100);
        assert!(s.speed_mult() > 1000);
        assert!(s.cast_ms() < 900);
    }

    #[test]
    fn empty_support_tags_link_to_any_skill() {
        let s = SkillSetup::new("skill_arc", vec!["sup_fortify"]);
        assert!(s.is_valid());
    }
}
