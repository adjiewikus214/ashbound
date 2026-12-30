//! Deterministic RNG and the damage formula.
//!
//! Every combat run uses one seeded `xorshift64star` state. The same seed and
//! the same actions always produce the same result. No time, no HashMap order,
//! no random system time is read anywhere.

/// Small, fast, deterministic PRNG (xorshift64*).
#[derive(Clone, Debug)]
pub struct Rng {
    state: u64,
}

impl Rng {
    pub fn new(seed: u64) -> Self {
        // xorshift never accepts a zero state.
        let state = if seed == 0 { 0x9E37_79B9_7F4A_7C15 } else { seed };
        Self { state }
    }

    /// Current generator state. `Rng::new(state)` continues the same sequence.
    pub fn state(&self) -> u64 {
        self.state
    }

    pub fn next_u64(&mut self) -> u64 {
        let mut x = self.state;
        x ^= x >> 12;
        x ^= x << 25;
        x ^= x >> 27;
        self.state = x;
        x.wrapping_mul(0x2545_F491_4F6C_DD1D)
    }

    pub fn next_f64(&mut self) -> f64 {
        // 53 bits of mantissa.
        (self.next_u64() >> 11) as f64 / (1u64 << 53) as f64
    }

    /// Uniform in [0, 1) with a fixed bias-free formula.
    pub fn next_unit(&mut self) -> f64 {
        let v = (self.next_u64() >> 11) as f64 / (1u64 << 53) as f64;
        if v == 0.0 { 1e-12 } else { v }
    }

    pub fn below(&mut self, n: u64) -> u64 {
        if n == 0 {
            panic!("Rng::below with n = 0");
        }
        (self.next_u64() % n) as u64
    }

    pub fn below_usize(&mut self, n: usize) -> usize {
        if n == 0 {
            panic!("Rng::below_usize with n = 0");
        }
        self.below(n as u64) as usize
    }
}

/// The documented damage formula.
///
/// damage = raw
///     * (1 + flat_damage / base_damage)      flat adds are a fraction of base
///     * crit_mult                            if crit and crit_mult given
///     * resist_factor                        = 1 - max(0, resist) + 0.05   (floor 5%)
///     * weakness_factor                      = 1 + max(0, weak)           (0..1)
///     * arcane_factor                        = 1 + max(0, arcane)         (0..1)
///     * curse_mult
///     * support_mult                         from linked support gems
///     * rarity_mult                          from item rarity
///     * status_factor                        from status damage multipliers
///
/// `raw` is already a whole number (u64), so the whole chain stays integer:
/// each step multiplies then divides, rounding down once per step.
/// Rounding down per step is small (max 0.999...) and keeps results exact.
#[derive(Clone, Copy, Debug, Default)]
pub struct DamageInput {
    pub raw: u64,
    pub crit: bool,
    pub crit_mult: u64,   // in thousandths: 1500 = 1.5x
    pub flat_damage: u64, // raw thousandths, added as a fraction of raw
    pub resist: f32,      // 0..1
    pub weakness: f32,    // 0..1
    pub arcane: f32,      // 0..1
    pub support_mult: u64, // thousandths
    pub rarity_mult: u64,  // thousandths
    pub curse_mult: u64,   // thousandths
    pub status_mult: u64,  // thousandths
}

impl DamageInput {
    pub fn new(raw: u64) -> Self {
        Self {
            raw,
            crit: false,
            crit_mult: 1500,
            flat_damage: 0,
            resist: 0.0,
            weakness: 0.0,
            arcane: 0.0,
            support_mult: 1000,
            rarity_mult: 1000,
            curse_mult: 1000,
            status_mult: 1000,
        }
    }
}

pub fn compute_damage(input: &DamageInput) -> u64 {
    if input.raw == 0 {
        return 0;
    }
    // 1. flat damage as a fraction of base
    let mut d = input
        .raw
        .saturating_mul(1000 + input.flat_damage)
        / 1000;
    // 2. crit
    if input.crit {
        d = d.saturating_mul(input.crit_mult.max(1000)) / 1000;
    }
    // 3. resistance floor 5%
    let resist = input.resist.clamp(0.0, 0.95);
    d = d.saturating_mul((10000 - (resist * 10000.0) as u64).max(500)) / 10000;
    // 4. weakness
    let weak = input.weakness.clamp(0.0, 1.0);
    d = d.saturating_mul((1000 + (weak * 1000.0) as u64).max(1000)) / 1000;
    // 5. arcane
    let arc = input.arcane.clamp(0.0, 1.0);
    d = d.saturating_mul((1000 + (arc * 1000.0) as u64).max(1000)) / 1000;
    // 6. curse
    d = d.saturating_mul(input.curse_mult.max(1000)) / 1000;
    // 7. support
    d = d.saturating_mul(input.support_mult.max(1000)) / 1000;
    // 8. item rarity
    d = d.saturating_mul(input.rarity_mult.max(1000)) / 1000;
    // 9. status
    d = d.saturating_mul(input.status_mult.max(1000)) / 1000;
    d.max(1)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn zero_damage_stays_zero() {
        assert_eq!(compute_damage(&DamageInput::new(0)), 0);
    }

    #[test]
    fn base_damage_is_one_to_one() {
        let d = compute_damage(&DamageInput::new(100));
        assert_eq!(d, 100);
    }

    #[test]
    fn resists_floor_at_five_percent() {
        // Resist is capped at 0.95, so 5% of the damage always gets through.
        let mut input = DamageInput::new(1000);
        input.resist = 1.0; // above the cap
        assert_eq!(compute_damage(&input), 50);
    }

    #[test]
    fn weakness_and_arcane_add() {
        let mut input = DamageInput::new(1000);
        input.weakness = 0.5;
        input.arcane = 0.2;
        assert_eq!(compute_damage(&input), 1000 * 1500 / 1000 * 1200 / 1000);
    }

    #[test]
    fn crit_multiplies() {
        let mut input = DamageInput::new(100);
        input.crit = true;
        assert_eq!(compute_damage(&input), 150);
    }

    #[test]
    fn flat_damage_is_a_fraction_of_base() {
        let mut input = DamageInput::new(100);
        input.flat_damage = 500; // +0.5 of base
        assert_eq!(compute_damage(&input), 150);
    }

    #[test]
    fn support_and_rarity_mult_apply() {
        let mut input = DamageInput::new(100);
        input.support_mult = 1200;
        input.rarity_mult = 1100;
        assert_eq!(compute_damage(&input), 100 * 1200 / 1000 * 1100 / 1000);
    }

    #[test]
    fn rng_is_deterministic() {
        let mut a = Rng::new(42);
        let mut b = Rng::new(42);
        let mut ca = Vec::new();
        let mut cb = Vec::new();
        for _ in 0..100 {
            ca.push(a.next_u64());
            cb.push(b.next_u64());
        }
        assert_eq!(ca, cb);
        let mut c = Rng::new(7);
        assert_ne!(a.next_u64(), c.next_u64() | 0);
    }

    #[test]
    fn zero_seed_works() {
        let mut rng = Rng::new(0);
        let v = rng.next_u64();
        assert_ne!(v, 0);
    }
}
