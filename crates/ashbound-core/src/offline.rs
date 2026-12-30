//! Offline rewards. While the game is closed, the hero keeps fighting at a
//! reduced rate. The reward is capped at 8 hours.

use serde::{Deserialize, Serialize};

pub const OFFLINE_CAP_SECONDS: u64 = 8 * 3600;
/// Online rate: 1.0. Offline rate: 0.5 (half the speed).
pub const OFFLINE_RATE: f64 = 0.5;

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct OfflineReward {
    pub seconds_credited: u64,
    pub xp: u64,
    pub kills: u32,
    pub shards: u32,
}

/// Compute offline rewards.
/// - `elapsed_seconds`: real time since the last save.
/// - `xp_per_minute`, `kills_per_minute`: the online rates at the hero's level.
pub fn compute_offline(elapsed_seconds: u64, xp_per_minute: u64, kills_per_minute: u32) -> OfflineReward {
    let credited = elapsed_seconds.min(OFFLINE_CAP_SECONDS);
    let minutes = credited as f64 / 60.0;
    let effective = minutes * OFFLINE_RATE;
    let xp = (effective * xp_per_minute as f64).round() as u64;
    let kills = (effective * kills_per_minute as f64).round() as u32;
    // Every 10 offline kills gives one Shard.
    let shards = kills / 10;
    OfflineReward {
        seconds_credited: credited,
        xp,
        kills,
        shards,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn zero_elapsed_gives_nothing() {
        let r = compute_offline(0, 100, 10);
        assert_eq!(r.xp, 0);
        assert_eq!(r.kills, 0);
    }

    #[test]
    fn one_hour_gives_half_the_online_rate() {
        // 1 hour = 60 minutes; online 60 * 100 = 6000 xp; offline half = 3000.
        let r = compute_offline(3600, 100, 10);
        assert_eq!(r.seconds_credited, 3600);
        assert_eq!(r.xp, 3000);
        assert_eq!(r.kills, 300);
        assert_eq!(r.shards, 30);
    }

    #[test]
    fn cap_is_eight_hours() {
        let r = compute_offline(48 * 3600, 100, 10);
        assert_eq!(r.seconds_credited, 8 * 3600);
        // 8h * 60 * 100 * 0.5 = 24000 xp
        assert_eq!(r.xp, 24000);
    }

    #[test]
    fn more_elapsed_never_gives_less() {
        let a = compute_offline(600, 50, 5);
        let b = compute_offline(1200, 50, 5);
        assert!(b.xp >= a.xp);
        assert!(b.kills >= a.kills);
    }
}
