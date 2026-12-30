//! Core value types shared by every system.

use serde::{Deserialize, Serialize};

/// Item rarity, in upgrade order.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Rarity {
    Normal,
    Magic,
    Rare,
    Unique,
}

impl Rarity {
    pub fn as_str(&self) -> &'static str {
        match self {
            Rarity::Normal => "Normal",
            Rarity::Magic => "Magic",
            Rarity::Rare => "Rare",
            Rarity::Unique => "Unique",
        }
    }
}

/// The six gear slots.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Slot {
    Weapon,
    Helm,
    Armor,
    Gloves,
    Boots,
    Ring,
}

impl Slot {
    pub const ALL: [Slot; 6] = [
        Slot::Weapon,
        Slot::Helm,
        Slot::Armor,
        Slot::Gloves,
        Slot::Boots,
        Slot::Ring,
    ];
    pub fn as_str(&self) -> &'static str {
        match self {
            Slot::Weapon => "Weapon",
            Slot::Helm => "Helm",
            Slot::Armor => "Armor",
            Slot::Gloves => "Gloves",
            Slot::Boots => "Boots",
            Slot::Ring => "Ring",
        }
    }
}

/// Damage type tags.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum DamageType {
    Physical,
    Fire,
    Cold,
    Lightning,
    Chaos,
}

/// The nine character stats every item, node and skill can modify.
#[derive(Clone, Copy, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct Stats {
    /// Flat added damage (for the weapon's own element).
    pub flat_damage: f64,
    /// +% increased damage (thousandths: 100 = +10%).
    pub inc_damage: f64,
    /// +% increased attack/cast speed (thousandths).
    pub inc_speed: f64,
    /// +% critical strike chance (thousandths of 100% base).
    pub crit_chance: f64,
    /// +% critical strike multiplier (thousandths).
    pub crit_mult: f64,
    /// +% life.
    pub inc_life: f64,
    /// Flat life.
    pub flat_life: f64,
    /// +% increased defences (armor + evade).
    pub inc_defence: f64,
    /// Flat armour.
    pub flat_armour: f64,
    /// Fire resistance (0..0.75).
    pub fire_res: f64,
    /// Cold resistance (0..0.75).
    pub cold_res: f64,
    /// Lightning resistance (0..0.75).
    pub lightning_res: f64,
    /// Chaos resistance (0..0.60).
    pub chaos_res: f64,
    /// +% increased item rarity (thousandths).
    pub inc_rarity: f64,
    /// +% increased item quantity (thousandths).
    pub inc_quantity: f64,
    /// +% increased experience gained.
    pub inc_xp: f64,
    /// +% increased movement speed (thousandths).
    pub inc_move_speed: f64,
    /// +% increased damage taken converted to life leech.
    pub life_leech: f64,
    /// Flat life regeneration per second.
    pub life_regen: f64,
    /// +% more damage when below half life (keystone effect).
    pub low_life_more: f64,
}

impl Stats {
    /// All-zero stats, used as the base in `..Stats::ZERO` literals.
    pub const ZERO: Stats = Stats {
        flat_damage: 0.0,
        inc_damage: 0.0,
        inc_speed: 0.0,
        crit_chance: 0.0,
        crit_mult: 0.0,
        inc_life: 0.0,
        flat_life: 0.0,
        inc_defence: 0.0,
        flat_armour: 0.0,
        fire_res: 0.0,
        cold_res: 0.0,
        lightning_res: 0.0,
        chaos_res: 0.0,
        inc_rarity: 0.0,
        inc_quantity: 0.0,
        inc_xp: 0.0,
        inc_move_speed: 0.0,
        life_leech: 0.0,
        life_regen: 0.0,
        low_life_more: 0.0,
    };

    /// One text line per non-zero stat, for item cards and drop previews.
    pub fn lines(&self) -> Vec<String> {
        let v = |x: f64| x.round() as i64;
        let mut out = Vec::new();
        let mut push_i = |ok: bool, text: String| {
            if ok {
                out.push(text);
            }
        };
        push_i(self.flat_damage != 0.0, format!("+{} to base damage", v(self.flat_damage)));
        push_i(self.inc_damage != 0.0, format!("+{}% increased damage", v(self.inc_damage)));
        push_i(self.inc_speed != 0.0, format!("+{}% increased attack speed", v(self.inc_speed)));
        push_i(self.crit_chance != 0.0, format!("+{}% critical strike chance", v(self.crit_chance)));
        push_i(self.crit_mult != 0.0, format!("+{}% critical strike multiplier", v(self.crit_mult)));
        push_i(self.inc_life != 0.0, format!("+{}% increased maximum life", v(self.inc_life)));
        push_i(self.flat_life != 0.0, format!("+{} to maximum life", v(self.flat_life)));
        push_i(self.inc_defence != 0.0, format!("+{}% increased defences", v(self.inc_defence)));
        push_i(self.flat_armour != 0.0, format!("+{} to armour", v(self.flat_armour)));
        push_i(self.fire_res != 0.0, format!("+{}% fire resistance", v(self.fire_res)));
        push_i(self.cold_res != 0.0, format!("+{}% cold resistance", v(self.cold_res)));
        push_i(self.lightning_res != 0.0, format!("+{}% lightning resistance", v(self.lightning_res)));
        push_i(self.chaos_res != 0.0, format!("+{}% chaos resistance", v(self.chaos_res)));
        push_i(self.inc_rarity != 0.0, format!("+{}% item rarity", v(self.inc_rarity)));
        push_i(self.inc_quantity != 0.0, format!("+{}% item quantity", v(self.inc_quantity)));
        push_i(self.inc_xp != 0.0, format!("+{}% experience gained", v(self.inc_xp)));
        push_i(self.life_leech != 0.0, format!("+{}% life leech", v(self.life_leech)));
        push_i(self.life_regen != 0.0, format!("+{} life per second", v(self.life_regen)));
        push_i(self.inc_move_speed != 0.0, format!("+{}% movement speed", v(self.inc_move_speed)));
        push_i(self.low_life_more != 0.0, format!("+{}% more damage at low life", v(self.low_life_more)));
        out
    }

    pub fn add(&mut self, other: &Stats) {
        self.flat_damage += other.flat_damage;
        self.inc_damage += other.inc_damage;
        self.inc_speed += other.inc_speed;
        self.crit_chance += other.crit_chance;
        self.crit_mult += other.crit_mult;
        self.inc_life += other.inc_life;
        self.flat_life += other.flat_life;
        self.inc_defence += other.inc_defence;
        self.flat_armour += other.flat_armour;
        self.fire_res += other.fire_res;
        self.cold_res += other.cold_res;
        self.lightning_res += other.lightning_res;
        self.chaos_res += other.chaos_res;
        self.inc_rarity += other.inc_rarity;
        self.inc_quantity += other.inc_quantity;
        self.inc_xp += other.inc_xp;
        self.inc_move_speed += other.inc_move_speed;
        self.life_leech += other.life_leech;
        self.life_regen += other.life_regen;
        self.inc_move_speed += other.inc_move_speed;
        self.low_life_more += other.low_life_more;
    }

    /// Sum from an iterator of stats.
    pub fn sum<'a>(iter: impl IntoIterator<Item = &'a Stats>) -> Stats {
        let mut s = Stats::default();
        for item in iter {
            s.add(item);
        }
        s
    }
}

/// The three classes. Each shares the one passive tree.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Class {
    Ironbound,  // strength
    Shade,      // dexterity
    Emberwright, // intelligence
}

impl Class {
    pub const ALL: [Class; 3] = [Class::Ironbound, Class::Shade, Class::Emberwright];

    pub fn label(&self) -> &'static str {
        self.as_str()
    }

    pub fn as_str(&self) -> &'static str {
        match self {
            Class::Ironbound => "Ironbound",
            Class::Shade => "Shade",
            Class::Emberwright => "Emberwright",
        }
    }

    pub fn primary_attr(&self) -> &'static str {
        match self {
            Class::Ironbound => "strength",
            Class::Shade => "dexterity",
            Class::Emberwright => "intelligence",
        }
    }

    /// Index into the class data table.
    pub fn index(&self) -> usize {
        match self {
            Class::Ironbound => 0,
            Class::Shade => 1,
            Class::Emberwright => 2,
        }
    }
}

/// Subclass ids are per class: two per class, unlocked by a boss.
pub const SUBCLASSES: [(&str, &str); 6] = [
    ("warden_of_ash", "Ironbound"),
    ("cinder_knight", "Ironbound"),
    ("nightglass", "Shade"),
    ("ruinwalker", "Shade"),
    ("ember_sage", "Emberwright"),
    ("void_binder", "Emberwright"),
];

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct SubclassDef {
    pub id: String,
    pub name: String,
    pub class: String,
    pub boss: String,
    pub points: u32,
    pub text: String,
    pub stats: Stats,
}

/// Experience needed to go from level `n` to `n + 1`.
/// Documented curve: xp(n) = 100 * n^1.6, rounded, for levels 1..60.
pub fn xp_to_next(level: u32) -> u64 {
    if level >= 60 {
        return 0;
    }
    (100.0 * (level as f64).powf(1.6)).round() as u64
}

pub const MAX_LEVEL: u32 = 60;

/// Passive points granted per level.
pub fn points_per_level() -> u32 {
    1
}

/// Ascendancy points per subclass.
pub const SUBCLASS_POINTS: u32 = 8;

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn xp_curve_is_monotonic_and_ends_at_60() {
        let mut prev = 0;
        for l in 1..60 {
            let xp = xp_to_next(l);
            assert!(xp > prev, "level {l}");
            prev = xp;
        }
        assert_eq!(xp_to_next(60), 0);
    }

    #[test]
    fn stats_add() {
        let a = Stats { flat_life: 10.0, ..Default::default() };
        let b = Stats { flat_life: 5.0, inc_life: 100.0, ..Default::default() };
        let c = Stats::sum([&a, &b]);
        assert_eq!(c.flat_life, 15.0);
        assert_eq!(c.inc_life, 100.0);
    }
}
