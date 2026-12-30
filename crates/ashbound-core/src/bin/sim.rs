//! Command-line simulator: three builds, N fights each, one seed.
//!
//! Usage:
//!   cargo run -p ashbound-core --bin sim -- --fights 1000 --seed 42 --tier 5
//!
//! Wins and losses are reported separately. Fight time, DPS and crit rate are
//! averaged over won fights only, so lost fights do not skew them.

use ashbound_core::combat::{fight, HeroBuild, MonsterSpec};
use ashbound_core::math::Rng;
use ashbound_core::sim_builds::{builds, expected_level};

fn arg(name: &str, default: &str) -> String {
    let args: Vec<String> = std::env::args().collect();
    for i in 0..args.len() {
        if args[i] == name && i + 1 < args.len() {
            return args[i + 1].clone();
        }
    }
    default.to_string()
}

struct Summary {
    wins: u32,
    losses: u32,
    /// Average time of won fights in ms. Zero when no fight was won.
    avg_win_time_ms: f64,
    /// Average DPS of won fights. Zero when no fight was won.
    avg_win_dps: f64,
    /// Average damage taken in all fights.
    avg_damage_taken: f64,
    /// Average monster hits taken in all fights.
    avg_monster_hits: f64,
    /// Crit rate over won fights. Zero when no fight was won.
    avg_crit_rate: f64,
}

fn summarise(build: &HeroBuild, tier: u32, fights: u32, seed: u64) -> Summary {
    let monster = MonsterSpec::for_tier(tier);
    let mut rng = Rng::new(seed);
    let mut wins = 0u32;
    let mut win_time = 0u64;
    let mut win_deals = 0.0f64;
    let mut taken = 0.0f64;
    let mut hits_taken = 0.0f64;
    let mut win_crits = 0u64;
    let mut win_attacks = 0u64;
    for _ in 0..fights {
        let r = fight(build, &monster, &mut rng);
        taken += r.damage_taken as f64;
        hits_taken += r.monster_hits as f64;
        if r.hero_won {
            wins += 1;
            win_time += r.time_ms as u64;
            let secs = (r.time_ms as f64 / 1000.0).max(0.001);
            win_deals += r.damage_dealt as f64 / secs;
            win_crits += r.hero_crits as u64;
            win_attacks += r.hero_hits as u64;
        }
    }
    let n = fights as f64;
    let w = wins as f64;
    Summary {
        wins,
        losses: fights - wins,
        avg_win_time_ms: if wins > 0 { win_time as f64 / w } else { 0.0 },
        avg_win_dps: if wins > 0 { win_deals / w } else { 0.0 },
        avg_damage_taken: taken / n,
        avg_monster_hits: hits_taken / n,
        avg_crit_rate: if win_attacks > 0 {
            win_crits as f64 / win_attacks as f64
        } else {
            0.0
        },
    }
}

fn main() {
    let fights: u32 = arg("--fights", "1000").parse().unwrap_or(1000);
    let seed: u64 = arg("--seed", "42").parse().unwrap_or(42);
    let tier: u32 = arg("--tier", "5").parse().unwrap_or(5);
    // Default hero level follows the tier: tier 5 -> level 20, tier 12 -> 34,
    // tier 16 -> 42. The level can still be set with --level.
    let default_level = expected_level(tier);
    let level: u32 = arg("--level", &default_level.to_string())
        .parse()
        .unwrap_or(default_level);

    let monster = MonsterSpec::for_tier(tier);
    println!("Ashbound simulator");
    println!("fights per build: {fights}, seed: {seed}");
    println!("tier: {tier}, hero level: {level} (tier {tier} expects level {default_level})");
    println!("monster: {} (life {}, damage {})", monster.name, monster.life, monster.damage);
    // A hero far below the tier's expected level will lose every fight. That
    // is a test-setup problem, not a balance problem. Warn before the table.
    if level + 5 <= default_level {
        println!();
        println!("WARNING: hero level {level} is far below the level {default_level} that tier {tier} expects.");
        println!("A 0/{fights} result here is a test-setup problem, not a balance problem. Rerun with --level {default_level}.");
    }
    println!();

    let mut rows = Vec::new();
    for b in builds(level) {
        let s = summarise(&b, tier, fights, seed);
        rows.push((b, s));
    }

    println!(
        "{:<34} {:>7} {:>7} {:>11} {:>9} {:>9} {:>9} {:>8} {:>9}",
        "build", "wins", "losses", "win ms", "win dps", "dmg taken", "hits", "crit%", "max life"
    );
    for (b, s) in &rows {
        let dash = || "-".to_string();
        println!(
            "{:<34} {:>7} {:>7} {:>11} {:>9} {:>9} {:>9} {:>8} {:>9}",
            b.name,
            s.wins,
            s.losses,
            if s.wins > 0 { format!("{:.0}", s.avg_win_time_ms) } else { dash() },
            if s.wins > 0 { format!("{:.1}", s.avg_win_dps) } else { dash() },
            s.avg_damage_taken,
            s.avg_monster_hits,
            if s.wins > 0 { format!("{:.1}%", s.avg_crit_rate * 100.0) } else { dash() },
            b.max_life(),
        );
    }
    println!();
    println!("win ms, win dps and crit% use won fights only. dmg taken and hits use all fights.");

    println!();
    let best_win = rows.iter().max_by_key(|(_, s)| s.wins).map(|(b, _)| b.name.clone()).unwrap_or_default();
    // Fastest clear compares builds that won at least one fight.
    let fastest = rows
        .iter()
        .filter(|(_, s)| s.wins > 0)
        .min_by(|a, b| a.1.avg_win_time_ms.partial_cmp(&b.1.avg_win_time_ms).unwrap_or(std::cmp::Ordering::Equal))
        .map(|(b, _)| b.name.clone())
        .unwrap_or_else(|| "none".to_string());
    let toughest = rows
        .iter()
        .min_by(|a, b| a.1.avg_damage_taken.partial_cmp(&b.1.avg_damage_taken).unwrap_or(std::cmp::Ordering::Equal))
        .map(|(b, _)| b.name.clone())
        .unwrap_or_default();
    println!("best win rate: {best_win}");
    println!("fastest clear: {fastest}");
    println!("takes least damage: {toughest}");

    let (first, _) = &rows[0];
    let r1 = summarise(first, tier, 50, seed);
    let r2 = summarise(first, tier, 50, seed);
    println!(
        "determinism check: {}",
        if r1.wins == r2.wins && (r1.avg_win_time_ms - r2.avg_win_time_ms).abs() < 1e-9 {
            "same result"
        } else {
            "DIFFERENT"
        }
    );
}
