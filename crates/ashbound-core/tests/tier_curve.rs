//! Guard test for the map tier curve.
//!
//! Runs the three reference sim builds at tier 12 (at the level the tier
//! expects) for 1,000 fights each. The test fails if any build gets 0 wins
//! (tier too hard) or wins every fight (tier too easy). That keeps the tier
//! 12 curve tuned while the balance changes.

use ashbound_core::combat::{fight, MonsterSpec};
use ashbound_core::math::Rng;
use ashbound_core::sim_builds::{builds, expected_level};

const TIER: u32 = 12;
const FIGHTS: u32 = 1000;
const SEED: u64 = 42;

#[test]
fn tier_12_is_hard_but_winnable_for_all_three_builds() {
    let monster = MonsterSpec::for_tier(TIER);
    let level = expected_level(TIER);

    for build in builds(level) {
        let mut rng = Rng::new(SEED);
        let mut wins = 0u32;
        for _ in 0..FIGHTS {
            if fight(&build, &monster, &mut rng).hero_won {
                wins += 1;
            }
        }
        assert!(
            wins > 0,
            "{} got 0/{FIGHTS} wins at tier {TIER} (level {level}). The tier is too hard.",
            build.name
        );
        assert!(
            wins < FIGHTS,
            "{} won every fight ({wins}/{FIGHTS}) at tier {TIER} (level {level}). The tier is too easy.",
            build.name
        );
    }
}

#[test]
fn tier_12_result_is_deterministic() {
    let monster = MonsterSpec::for_tier(TIER);
    let level = expected_level(TIER);
    let build = builds(level).into_iter().next().expect("a build");

    let run = || -> u32 {
        let mut rng = Rng::new(SEED);
        let mut wins = 0u32;
        for _ in 0..200 {
            if fight(&build, &monster, &mut rng).hero_won {
                wins += 1;
            }
        }
        wins
    };

    assert_eq!(run(), run(), "same seed must give the same win count");
}
