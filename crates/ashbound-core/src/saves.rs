//! Versioned local save with backup and migration.
//!
//! - `SAVE_VERSION` is the current schema version.
//! - `SaveFile::load` accepts a JSON string, migrates older versions, and
//!   rejects a save that is newer than the game knows.
//! - `GameState::inventory` is a separate struct behind a small API so a
//!   server can replace it later (trading is post-release).

use crate::items::{Item, ItemFactory};
use crate::lootfilter::{LootFilter, Wallet};
use crate::model::*;
use crate::skills::SkillSetup;
use crate::tree::TreeBuild;
use serde::{Deserialize, Serialize};
use std::collections::BTreeMap;

pub const SAVE_VERSION: u32 = 5;

/// Seconds since the Unix epoch. Used for the save time and offline time.
pub fn now_unix() -> u64 {
    std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map(|d| d.as_secs())
        .unwrap_or(0)
}

/// Everything the player owns. Behind an interface so a server can replace
/// it; local items stay untradeable.
fn default_stash_size() -> usize {
    40
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct Inventory {
    /// Items by slot. `None` means the slot is empty.
    pub equipped: BTreeMap<String, Option<Item>>,
    /// Bag items, capped by slot count.
    pub bag: Vec<Item>,
    pub bag_size: usize,
    /// Long-term storage, capped by slot count.
    #[serde(default)]
    pub stash: Vec<Item>,
    #[serde(default = "default_stash_size")]
    pub stash_size: usize,
}

impl Default for Inventory {
    fn default() -> Self {
        Self::new()
    }
}

impl Inventory {
    pub fn new() -> Self {
        Self {
            equipped: BTreeMap::new(),
            bag: Vec::new(),
            bag_size: 40,
            stash: Vec::new(),
            stash_size: default_stash_size(),
        }
    }

    pub fn equip(&mut self, item: Item) -> Option<Item> {
        let key = item.slot.as_str().to_string();
        let old = self.equipped.insert(key, Some(item));
        old.flatten()
    }

    pub fn add_to_bag(&mut self, item: Item) -> bool {
        if self.bag.len() >= self.bag_size {
            return false;
        }
        self.bag.push(item);
        true
    }

    pub fn add_to_stash(&mut self, item: Item) -> bool {
        if self.stash.len() >= self.stash_size {
            return false;
        }
        self.stash.push(item);
        true
    }

    pub fn take_from_stash(&mut self, uid: u64) -> Option<Item> {
        let pos = self.stash.iter().position(|i| i.uid == uid)?;
        Some(self.stash.remove(pos))
    }

    pub fn total_items(&self) -> usize {
        self.bag.len()
            + self.stash.len()
            + self.equipped.values().filter(|v| v.is_some()).count()
    }

    /// Equipped items, one optional per slot.
    pub fn equipped_items(&self) -> Vec<&Item> {
        self.equipped.values().filter_map(|v| v.as_ref()).collect()
    }
}

/// Save file wrapper: version + state.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct SaveFile {
    pub version: u32,
    pub state: GameState,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct GameState {
    pub class: Class,
    pub level: u32,
    pub xp: u64,
    pub life: u64,
    pub tree: TreeBuild,
    pub skill: SkillSetup,
    pub inventory: Inventory,
    pub wallet: Wallet,
    pub filter: LootFilter,
    pub next_uid: u64,
    pub highest_map_tier: u32,
    pub bosses_defeated: Vec<String>,
    /// Dungeons cleared at least once. A clear opens what it unlocks.
    #[serde(default)]
    pub dungeons_cleared: Vec<String>,
    pub last_played_unix: u64,
    /// xorshift state of the fight RNG. It seeds the RNG on load, so rolls
    /// continue the sequence instead of starting again.
    pub rng_state: u64,
}

impl Default for GameState {
    fn default() -> Self {
        Self {
            class: Class::Ironbound,
            level: 1,
            xp: 0,
            life: 100,
            tree: TreeBuild::new(Class::Ironbound, Vec::new()),
            skill: SkillSetup::new("skill_cleave", Vec::new()),
            inventory: Inventory::new(),
            wallet: Wallet::default(),
            filter: LootFilter::default(),
            next_uid: 1,
            highest_map_tier: 1,
            bosses_defeated: Vec::new(),
            dungeons_cleared: Vec::new(),
            last_played_unix: 0,
            rng_state: 0,
        }
    }
}

#[derive(Debug, PartialEq, Eq)]
pub enum SaveError {
    Corrupt(String),
    TooNew(u32),
}

impl SaveFile {
    pub fn new(state: GameState) -> Self {
        Self { version: SAVE_VERSION, state }
    }

    pub fn to_json(&self) -> String {
        serde_json::to_string(self).expect("save serializes")
    }

    pub fn from_json(s: &str) -> Result<Self, SaveError> {
        let mut raw: serde_json::Value =
            serde_json::from_str(s).map_err(|e| SaveError::Corrupt(e.to_string()))?;
        let version = raw
            .get("version")
            .and_then(|v| v.as_u64())
            .ok_or_else(|| SaveError::Corrupt("missing version".into()))? as u32;
        if version > SAVE_VERSION {
            return Err(SaveError::TooNew(version));
        }
        // Migration: v1 -> v2 adds `origin` + `next_uid`. v1 items have no
        // origin, so they are marked local (untradeable). A v1 wallet lacked
        // `core`, which defaults to 0 through serde. v2 -> v3 adds `rng_state`.
        migrate(&mut raw, version)?;
        let save: SaveFile = serde_json::from_value(raw).map_err(|e| SaveError::Corrupt(e.to_string()))?;
        Ok(save)
    }

    /// Load with a backup copy: if the main text is corrupt, try the backup.
    pub fn load_with_backup(main: &str, backup: &str) -> Result<(Self, bool), SaveError> {
        match SaveFile::from_json(main) {
            Ok(s) => Ok((s, false)),
            Err(_) => {
                let s = SaveFile::from_json(backup)?;
                Ok((s, true))
            }
        }
    }
}

fn migrate(raw: &mut serde_json::Value, from: u32) -> Result<(), SaveError> {
    if from < 2 {
        // Add `next_uid` if missing: one past the highest uid found.
        let state = raw
            .get_mut("state")
            .ok_or_else(|| SaveError::Corrupt("missing state".into()))?;
        if state.get("next_uid").is_none() {
            let mut max_uid = 0u64;
            if let Some(bag) = state.get("inventory").and_then(|i| i.get("bag")).and_then(|b| b.as_array()) {
                for it in bag {
                    if let Some(u) = it.get("uid").and_then(|u| u.as_u64()) {
                        max_uid = max_uid.max(u);
                    }
                }
            }
            state["next_uid"] = serde_json::json!(max_uid + 1);
        }
        // Mark all v1 items local.
        if let Some(inv) = state.get_mut("inventory") {
            for arr in ["bag"] {
                if let Some(items) = inv.get_mut(arr).and_then(|a| a.as_array_mut()) {
                    for it in items {
                        if it.get("origin").is_none() {
                            it["origin"] = serde_json::json!("local");
                        }
                    }
                }
            }
            if let Some(eq) = inv.get_mut("equipped").and_then(|e| e.as_object_mut()) {
                for (_, v) in eq.iter_mut() {
                    if let Some(it) = v.as_object_mut() {
                        if it.get("origin").is_none() {
                            it["origin"] = serde_json::json!("local");
                        }
                    }
                }
            }
        }
    }
    if from < 3 {
        // v2 -> v3 adds the RNG state. Old saves start from a fixed state.
        let state = raw
            .get_mut("state")
            .ok_or_else(|| SaveError::Corrupt("missing state".into()))?;
        if state.get("rng_state").is_none() {
            state["rng_state"] = serde_json::json!(0);
        }
    }
    if from < 4 {
        // v3 -> v4 adds the list of cleared dungeons. Old saves start with
        // no clears, so only the first region is open.
        let state = raw
            .get_mut("state")
            .ok_or_else(|| SaveError::Corrupt("missing state".into()))?;
        if state.get("dungeons_cleared").is_none() {
            state["dungeons_cleared"] = serde_json::json!([]);
        }
    }
    if from < 5 {
        // v4 -> v5 adds the stash, a second storage grid with its own size.
        let state = raw
            .get_mut("state")
            .ok_or_else(|| SaveError::Corrupt("missing state".into()))?;
        if let Some(inv) = state.get_mut("inventory") {
            if inv.get("stash").is_none() {
                inv["stash"] = serde_json::json!([]);
            }
            if inv.get("stash_size").is_none() {
                inv["stash_size"] = serde_json::json!(40);
            }
        }
    }
    raw["version"] = serde_json::json!(SAVE_VERSION);
    Ok(())
}

/// Guard against item duplication: every uid in the save must be unique.
pub fn has_duplicate_uids(state: &GameState) -> bool {
    let mut seen = std::collections::BTreeSet::new();
    let mut check = |u: u64| seen.insert(u);
    for it in &state.inventory.bag {
        if !check(it.uid) {
            return true;
        }
    }
    for it in &state.inventory.stash {
        if !check(it.uid) {
            return true;
        }
    }
    for it in state.inventory.equipped.values().flatten() {
        if !check(it.uid) {
            return true;
        }
    }
    false
}

impl GameState {
    /// A factory that continues after the save's highest uid.
    pub fn factory(&self) -> ItemFactory {
        let mut max_uid = self.next_uid.saturating_sub(1);
        for it in &self.inventory.bag {
            max_uid = max_uid.max(it.uid);
        }
        for it in &self.inventory.stash {
            max_uid = max_uid.max(it.uid);
        }
        for it in self.inventory.equipped.values().flatten() {
            max_uid = max_uid.max(it.uid);
        }
        ItemFactory::new(max_uid + 1)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::items::Origin;
    use crate::math::Rng;
    use crate::model::Rarity;

    fn state_with_items() -> GameState {
        let mut st = GameState::default();
        let mut f = st.factory();
        let mut rng = Rng::new(5);
        let a = f.roll(10, Rarity::Magic, &mut rng, Some("helm_ash_hood"));
        let b = f.roll(12, Rarity::Rare, &mut rng, Some("weapon_ember_blade"));
        st.inventory.equip(a);
        st.inventory.add_to_bag(b);
        st.next_uid = f.next_uid;
        st
    }

    #[test]
    fn save_round_trip() {
        let st = state_with_items();
        let save = SaveFile::new(st.clone());
        let json = save.to_json();
        let back = SaveFile::from_json(&json).unwrap();
        assert_eq!(back.state, st);
        assert_eq!(back.version, SAVE_VERSION);
    }

    #[test]
    fn no_duplicate_uids_after_round_trip() {
        let st = state_with_items();
        let back = SaveFile::from_json(&SaveFile::new(st).to_json()).unwrap();
        assert!(!has_duplicate_uids(&back.state));
    }

    #[test]
    fn corrupt_main_uses_backup() {
        let st = state_with_items();
        let good = SaveFile::new(st.clone()).to_json();
        let (loaded, from_backup) = SaveFile::load_with_backup("{not json", &good).unwrap();
        assert!(from_backup);
        assert_eq!(loaded.state, st);
    }

    #[test]
    fn newer_version_is_rejected() {
        let mut save = SaveFile::new(GameState::default());
        save.version = SAVE_VERSION + 1;
        let e = SaveFile::from_json(&save.to_json()).unwrap_err();
        assert_eq!(e, SaveError::TooNew(SAVE_VERSION + 1));
    }

    #[test]
    fn v1_save_is_migrated_and_items_marked_local() {
        // Minimal v1 payload: no next_uid, no origin fields.
        let v1 = r#"{
            "version": 1,
            "state": {
                "class": "ironbound",
                "level": 3,
                "xp": 10,
                "life": 120,
                "tree": {"class": "ironbound", "points": []},
                "skill": {"skill": "skill_cleave", "supports": []},
                "inventory": {
                    "equipped": {},
                    "bag": [{
                        "uid": 9, "base": "helm_ash_hood", "name": "Ash Hood",
                        "slot": "helm", "rarity": "normal", "item_level": 2,
                        "affixes": [], "unique": null
                    }],
                    "bag_size": 40
                },
                "wallet": {"shard": 1, "ember": 0, "rune": 0, "sigil": 0, "essence": 0},
                "filter": {"min_rarity": "magic", "salvage_below_ilvl": 5, "keep_at_least_ilvl": 50, "keep_bases": []},
                "highest_map_tier": 1,
                "bosses_defeated": [],
                "last_played_unix": 0
            }
        }"#;
        let save = SaveFile::from_json(v1).unwrap();
        assert_eq!(save.version, SAVE_VERSION);
        assert_eq!(save.state.next_uid, 10);
        assert_eq!(save.state.inventory.bag[0].origin, Origin::Local);
        assert_eq!(save.state.rng_state, 0);
    }

    #[test]
    fn v3_save_without_dungeons_cleared_migrates() {
        let mut raw = serde_json::to_value(SaveFile::new(state_with_items())).unwrap();
        raw["version"] = serde_json::json!(3);
        raw["state"].as_object_mut().unwrap().remove("dungeons_cleared");
        let save = SaveFile::from_json(&raw.to_string()).unwrap();
        assert_eq!(save.version, SAVE_VERSION);
        assert!(save.state.dungeons_cleared.is_empty());
        assert_eq!(save.state.inventory.bag.len(), 1);
    }

    #[test]
    fn rng_state_survives_round_trip() {
        let mut st = state_with_items();
        st.rng_state = 0x1234_5678_9ABC_DEF1;
        let back = SaveFile::from_json(&SaveFile::new(st.clone()).to_json()).unwrap();
        assert_eq!(back.version, SAVE_VERSION);
        assert_eq!(back.state.rng_state, st.rng_state);
    }

    #[test]
    fn v2_save_without_rng_state_migrates() {
        let mut raw = serde_json::to_value(SaveFile::new(state_with_items())).unwrap();
        raw["version"] = serde_json::json!(2);
        raw["state"].as_object_mut().unwrap().remove("rng_state");
        let save = SaveFile::from_json(&raw.to_string()).unwrap();
        assert_eq!(save.version, SAVE_VERSION);
        assert_eq!(save.state.rng_state, 0);
        assert_eq!(save.state.inventory.bag.len(), 1);
    }
}
