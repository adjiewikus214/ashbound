//! The bridge session: the save state, the RNG and the item factory that the
//! core rules need. All game logic lives in `ashbound-core`.

use ashbound_core::combat::HeroBuild;
use ashbound_core::crafting::{craft, CraftError};
use ashbound_core::data::{self, DungeonDef, Material};
use ashbound_core::dungeons::{self, DungeonRun};
use ashbound_core::items::ItemFactory;
use ashbound_core::math::Rng;
use ashbound_core::model::*;
use ashbound_core::offline::compute_offline;
use ashbound_core::saves::{now_unix, GameState, SaveError, SaveFile};
use ashbound_core::skills::SkillSetup;
use ashbound_core::tree::TreeBuild;

pub struct Session {
    pub state: GameState,
    pub rng: Rng,
    pub factory: ItemFactory,
}

impl Session {
    pub fn new(seed: u64) -> Self {
        let mut state = GameState::default();
        let rng = Rng::new(seed);
        state.rng_state = rng.state();
        let factory = ItemFactory::new(state.next_uid);
        Self { state, rng, factory }
    }

    /// Start a new game for a class. Level 1, a starter weapon, and the
    /// class's first skill with no supports.
    pub fn new_game(&mut self, class: Class) {
        let mut state = GameState::default();
        state.class = class;
        state.last_played_unix = now_unix();
        state.rng_state = self.rng.state();
        state.tree = TreeBuild::new(class, Vec::new());
        let skill = data::ACTIVE_SKILLS
            .iter()
            .find(|s| s.class == class)
            .map(|s| s.id)
            .unwrap_or("skill_cleave");
        state.skill = SkillSetup::new(skill, Vec::new());
        let mut factory = ItemFactory::new(state.next_uid);
        let weapon = factory.roll(1, Rarity::Normal, &mut self.rng, None);
        state.inventory.equip(weapon);
        state.next_uid = factory.next_uid;
        self.state = state;
        self.factory = factory;
    }

    /// Build the hero from the save state and the equipped items.
    pub fn hero(&self) -> HeroBuild {
        let mut gear = Stats::ZERO;
        let mut weapon_damage = 0u64;
        let mut weapon_type = DamageType::Physical;
        for item in self.state.inventory.equipped_items() {
            let st = item.stats();
            gear.add(&st);
            if item.slot == Slot::Weapon {
                weapon_damage = item.base_damage();
                if let Some(base) = item.base_def() {
                    weapon_type = base.damage_type;
                }
            }
        }
        HeroBuild {
            name: format!("{} level {}", self.state.class.as_str(), self.state.level),
            class: self.state.class,
            level: self.state.level,
            skill: self.state.skill.clone(),
            gear,
            tree: self.state.tree.stats(),
            weapon_damage,
            weapon_type,
        }
    }

    /// Run one dungeon: a fight against its boss. The rules live in
    /// `ashbound_core::dungeons`. Returns `None` when the dungeon is locked.
    pub fn run_dungeon(&mut self, id: &str) -> Option<DungeonRun> {
        let d: &'static DungeonDef = data::dungeon_by_id(id)?;
        if !dungeons::is_unlocked(&self.state, d) {
            return None;
        }
        let hero = self.hero();
        Some(dungeons::run(
            &mut self.state,
            &hero,
            d,
            &mut self.factory,
            &mut self.rng,
        ))
    }

    /// Add experience and level up while the level is under the cap.
    pub fn gain_xp(&mut self, amount: u64) {
        self.state.xp += amount;
        while self.state.level < MAX_LEVEL {
            let need = xp_to_next(self.state.level);
            if need == 0 || self.state.xp < need {
                break;
            }
            self.state.xp -= need;
            self.state.level += 1;
            // Passive points are not spent here. The tree panel allocates
            // them one node at a time through `allocate`.
        }
    }

    pub fn craft_item(&mut self, uid: u64, material: Material) -> Result<(), CraftError> {
        let Some(item) = self.state.inventory.bag.iter_mut().find(|i| i.uid == uid) else {
            return Err(CraftError::NotFound);
        };
        craft(
            item,
            material,
            &mut self.state.wallet,
            &mut self.rng,
            &mut self.factory,
        )
    }

    /// Serialize the state with the save time set to now and the current
    /// RNG state, so a load continues the same roll sequence.
    pub fn save_json(&self) -> String {
        let mut state = self.state.clone();
        state.last_played_unix = now_unix();
        state.rng_state = self.rng.state();
        SaveFile::new(state).to_json()
    }

    pub fn load_json(&mut self, main: &str, backup: &str) -> Result<bool, SaveError> {
        let (save, used_backup) = SaveFile::load_with_backup(main, backup)?;
        self.state = save.state;
        self.factory = self.state.factory();
        self.rng = Rng::new(self.state.rng_state);
        Ok(used_backup)
    }

    pub fn offline(&self, elapsed_seconds: u64) -> ashbound_core::offline::OfflineReward {
        let xp_per_minute = 60 + self.state.level as u64 * 10;
        let kills_per_minute = 6;
        compute_offline(elapsed_seconds, xp_per_minute, kills_per_minute)
    }

    /// Give the offline reward for the time away: XP and Shards go to the
    /// hero. Returns the reward that was given.
    pub fn claim_offline(&mut self, elapsed_seconds: u64) -> ashbound_core::offline::OfflineReward {
        let reward = self.offline(elapsed_seconds);
        if reward.xp > 0 {
            self.gain_xp(reward.xp);
        }
        if reward.shards > 0 {
            self.state.wallet.add(Material::Shard, reward.shards);
        }
        reward
    }

    pub fn set_skill(&mut self, skill: &str, supports: Vec<String>) -> bool {
        let setup = SkillSetup {
            skill: skill.to_string(),
            supports,
        };
        if setup.is_valid() && data::skill_by_id(skill).map(|d| d.class) == Some(self.state.class) {
            self.state.skill = setup;
            true
        } else {
            false
        }
    }

    /// Move a bag item to its slot. The old item in that slot goes back to the bag.
    pub fn equip(&mut self, uid: u64) -> bool {
        let Some(pos) = self.state.inventory.bag.iter().position(|i| i.uid == uid) else {
            return false;
        };
        let item = self.state.inventory.bag.remove(pos);
        let old = self.state.inventory.equip(item);
        if let Some(old) = old {
            self.state.inventory.add_to_bag(old);
        }
        true
    }

    /// Move a bag item into the stash. Fails when the stash is full.
    pub fn deposit(&mut self, uid: u64) -> bool {
        let Some(pos) = self.state.inventory.bag.iter().position(|i| i.uid == uid) else {
            return false;
        };
        if self.state.inventory.stash.len() >= self.state.inventory.stash_size {
            return false;
        }
        let item = self.state.inventory.bag.remove(pos);
        self.state.inventory.add_to_stash(item)
    }

    /// Move a stash item back into the bag. Fails when the bag is full.
    pub fn withdraw(&mut self, uid: u64) -> bool {
        if self.state.inventory.bag.len() >= self.state.inventory.bag_size {
            return false;
        }
        let Some(item) = self.state.inventory.take_from_stash(uid) else {
            return false;
        };
        self.state.inventory.bag.push(item);
        true
    }

    /// Salvage a bag item for Shards. Equipped items and the last item cannot go.
    pub fn salvage(&mut self, uid: u64) -> bool {
        let Some(pos) = self.state.inventory.bag.iter().position(|i| i.uid == uid) else {
            return false;
        };
        let item = self.state.inventory.bag.remove(pos);
        let shards = ashbound_core::lootfilter::LootFilter::salvage_value(&item);
        self.state.wallet.add(Material::Shard, shards);
        true
    }

    /// Allocate one passive node if the core rule allows it.
    pub fn allocate(&mut self, node: &str) -> bool {
        let points = self.state.tree.allocated() as u32;
        let allowed = (self.state.level - 1).max(0);
        if points >= allowed {
            return false;
        }
        self.state.tree.try_allocate(node)
    }
}
